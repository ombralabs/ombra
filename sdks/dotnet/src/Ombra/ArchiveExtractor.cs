using System.Diagnostics;
using System.Globalization;
using System.IO.Compression;
using System.Text;

namespace OmbraLabs.Ombra;

/// <summary>
/// Zip-Slip / Tar-Slip safe extractors for .zip, .tar.gz, and .tar.xz engine archives.
/// </summary>
internal static class ArchiveExtractor
{
    private const int UnixFileTypeMask = 0xF000;
    private const int UnixSymlinkType = 0xA000;
    private const int UnixPermissionMask = 0x1FF;

    private static bool IsWithinRoot(string candidatePath, string resolvedRoot)
    {
        var fullCandidate = Path.GetFullPath(candidatePath);
        var rel = Path.GetRelativePath(resolvedRoot, fullCandidate);
        return rel == "." || (!rel.StartsWith("..", StringComparison.Ordinal) && !Path.IsPathRooted(rel));
    }

    private static string AssertSafeRelativeEntry(string entryName, string resolvedRoot)
    {
        var normalized = entryName.Replace('\\', '/');
        if (string.IsNullOrEmpty(normalized) || normalized.StartsWith('/'))
        {
            throw new ChecksumMismatchException($"Archive entry has unsafe absolute path: '{entryName}'.");
        }

        var parts = normalized.Split('/', StringSplitOptions.RemoveEmptyEntries)
            .Where(p => p != ".")
            .ToArray();
        if (parts.Any(p => p == ".."))
        {
            throw new ChecksumMismatchException($"Archive entry escapes destination directory: '{entryName}'.");
        }

        var candidate = parts.Length == 0
            ? resolvedRoot
            : Path.GetFullPath(Path.Combine([resolvedRoot, .. parts]));
        if (!IsWithinRoot(candidate, resolvedRoot))
        {
            throw new ChecksumMismatchException($"Archive entry escapes destination directory: '{entryName}'.");
        }

        return candidate;
    }

    public static Task SafeExtractZipAsync(string archivePath, string destDir, CancellationToken ct = default)
    {
        ct.ThrowIfCancellationRequested();
        Directory.CreateDirectory(destDir);
        var resolvedRoot = OmbraConfig.ResolveRealPath(destDir);

        try
        {
            using var archive = ZipFile.OpenRead(archivePath);
            foreach (var entry in archive.Entries)
            {
                ct.ThrowIfCancellationRequested();
                var unixMode = (entry.ExternalAttributes >> 16) & UnixFileTypeMask;
                if (unixMode == UnixSymlinkType)
                {
                    throw new ChecksumMismatchException(
                        $"Archive contains unsupported symlink entry: '{entry.FullName}'.");
                }

                var cleaned = entry.FullName.TrimEnd('/', '\\');
                if (string.IsNullOrEmpty(cleaned))
                {
                    continue;
                }

                var targetPath = AssertSafeRelativeEntry(cleaned, resolvedRoot);
                if (entry.FullName.EndsWith('/') || entry.FullName.EndsWith('\\'))
                {
                    Directory.CreateDirectory(targetPath);
                    continue;
                }

                var parent = Path.GetDirectoryName(targetPath);
                if (!string.IsNullOrEmpty(parent))
                {
                    Directory.CreateDirectory(parent);
                }

                entry.ExtractToFile(targetPath, overwrite: true);
                if (!OperatingSystem.IsWindows())
                {
                    var perms = (entry.ExternalAttributes >> 16) & UnixPermissionMask;
                    if (perms != 0)
                    {
                        File.SetUnixFileMode(targetPath, (UnixFileMode)perms);
                    }
                }
            }
        }
        catch (ChecksumMismatchException)
        {
            throw;
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            throw new DownloadFailedException($"Failed to extract zip archive: {ex.Message}", innerException: ex);
        }

        return Task.CompletedTask;
    }

    public static async Task SafeExtractTarGzAsync(string archivePath, string destDir, CancellationToken ct = default)
    {
        try
        {
            await using var fileStream = File.OpenRead(archivePath);
            await using var gzipStream = new GZipStream(fileStream, CompressionMode.Decompress);
            await ExtractTarStreamAsync(gzipStream, destDir, ct).ConfigureAwait(false);
        }
        catch (OmbraException)
        {
            throw;
        }
        catch (Exception ex) when (ex is not OperationCanceledException)
        {
            throw new DownloadFailedException($"Failed to extract tar.gz archive: {ex.Message}", innerException: ex);
        }
    }

    public static async Task SafeExtractTarXzAsync(string archivePath, string destDir, CancellationToken ct = default)
    {
        using var proc = new Process();
        proc.StartInfo = new ProcessStartInfo("xz")
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            UseShellExecute = false,
            CreateNoWindow = true,
        };
        proc.StartInfo.ArgumentList.Add("-dc");
        proc.StartInfo.ArgumentList.Add("--");
        proc.StartInfo.ArgumentList.Add(archivePath);

        try
        {
            proc.Start();
        }
        catch (Exception ex)
        {
            throw new DownloadFailedException(
                "XZ extraction requires xz on PATH (install XZ Utils / xz-utils).",
                innerException: ex);
        }

        var stderrTask = ReadCappedAsync(proc.StandardError, 8192, ct);
        try
        {
            await ExtractTarStreamAsync(proc.StandardOutput.BaseStream, destDir, ct).ConfigureAwait(false);
            await proc.WaitForExitAsync(ct).ConfigureAwait(false);
            var stderr = await stderrTask.ConfigureAwait(false);
            if (proc.ExitCode != 0)
            {
                throw new DownloadFailedException(
                    $"xz failed to decode tar.xz archive (exit {proc.ExitCode}): {stderr.Trim()}");
            }
        }
        catch
        {
            try
            {
                if (!proc.HasExited)
                {
                    proc.Kill(entireProcessTree: true);
                }
            }
            catch (Exception)
            {
            }

            throw;
        }
    }

    private static async Task<string> ReadCappedAsync(StreamReader reader, int maxChars, CancellationToken ct)
    {
        var sb = new StringBuilder();
        var buf = new char[1024];
        int read;
        while ((read = await reader.ReadAsync(buf.AsMemory(0, buf.Length), ct).ConfigureAwait(false)) > 0)
        {
            if (sb.Length < maxChars)
            {
                var take = Math.Min(read, maxChars - sb.Length);
                sb.Append(buf, 0, take);
            }
        }

        return sb.ToString();
    }

    private static string ReadNullTerminatedUtf8(ReadOnlySpan<byte> span)
    {
        var nul = span.IndexOf((byte)0);
        if (nul >= 0)
        {
            span = span[..nul];
        }

        return Encoding.UTF8.GetString(span);
    }

    private static long ParseTarNumber(ReadOnlySpan<byte> field)
    {
        if (field.Length == 0)
        {
            return 0;
        }

        // GNU / bsdtar base-256 binary encoding (used for large sizes and UID/GID > 2097151).
        if ((field[0] & 0x80) != 0)
        {
            var negative = (field[0] & 0x40) != 0;
            long val = negative ? -1L : 0L;
            val = (val << 7) | (byte)(field[0] & 0x7F);
            for (var i = 1; i < field.Length; i++)
            {
                val = (val << 8) | field[i];
            }

            return val;
        }

        var text = ReadNullTerminatedUtf8(field).Trim();
        return string.IsNullOrEmpty(text) ? 0 : Convert.ToInt64(text, 8);
    }

    private static Dictionary<string, string> ParsePaxRecords(ReadOnlySpan<byte> data)
    {
        var result = new Dictionary<string, string>(StringComparer.Ordinal);
        var idx = 0;
        while (idx < data.Length)
        {
            var spaceRel = data[idx..].IndexOf((byte)' ');
            if (spaceRel <= 0)
            {
                break;
            }

            var lenText = Encoding.ASCII.GetString(data.Slice(idx, spaceRel));
            if (!int.TryParse(lenText, NumberStyles.None, CultureInfo.InvariantCulture, out var recordLen) ||
                recordLen <= spaceRel + 1 ||
                idx + recordLen > data.Length)
            {
                break;
            }

            // Record spans [idx, idx + recordLen) in raw bytes (values may contain non-UTF-8 xattr bytes).
            var body = data.Slice(idx + spaceRel + 1, recordLen - spaceRel - 1);
            if (body.Length > 0 && body[^1] == (byte)'\n')
            {
                body = body[..^1];
            }

            var eq = body.IndexOf((byte)'=');
            if (eq > 0)
            {
                var key = Encoding.UTF8.GetString(body[..eq]);
                if (key is "path" or "linkpath" or "size")
                {
                    result[key] = Encoding.UTF8.GetString(body[(eq + 1)..]);
                }
            }

            idx += recordLen;
        }

        return result;
    }

    private static async Task<byte[]> ReadExactBytesAsync(Stream stream, int count, CancellationToken ct)
    {
        var buf = new byte[count];
        var read = await stream.ReadAtLeastAsync(buf, count, throwOnEndOfStream: false, ct).ConfigureAwait(false);
        if (read < count)
        {
            throw new DownloadFailedException("Unexpected end of tar archive stream.");
        }

        return buf;
    }

    private static async Task SkipExactBytesAsync(Stream stream, long count, CancellationToken ct)
    {
        var scratch = new byte[(int)Math.Min(count, 64 * 1024)];
        var remaining = count;
        while (remaining > 0)
        {
            var want = (int)Math.Min(remaining, scratch.Length);
            var n = await stream.ReadAsync(scratch.AsMemory(0, want), ct).ConfigureAwait(false);
            if (n == 0)
            {
                throw new DownloadFailedException("Unexpected end of tar archive stream.");
            }

            remaining -= n;
        }
    }

    private static async Task CopyExactToFileAsync(Stream stream, string targetPath, long size, CancellationToken ct)
    {
        await using var outStream = new FileStream(targetPath, FileMode.Create, FileAccess.Write, FileShare.None);
        var buf = new byte[64 * 1024];
        var remaining = size;
        while (remaining > 0)
        {
            var want = (int)Math.Min(remaining, buf.Length);
            var n = await stream.ReadAsync(buf.AsMemory(0, want), ct).ConfigureAwait(false);
            if (n == 0)
            {
                throw new DownloadFailedException("Unexpected end of tar archive stream.");
            }

            await outStream.WriteAsync(buf.AsMemory(0, n), ct).ConfigureAwait(false);
            remaining -= n;
        }
    }

    internal static async Task ExtractTarStreamAsync(Stream tarStream, string destDir, CancellationToken ct = default)
    {
        Directory.CreateDirectory(destDir);
        var resolvedRoot = OmbraConfig.ResolveRealPath(destDir);
        var deferredSymlinks = new List<(string TargetPath, string LinkTarget)>();
        var header = new byte[512];
        Dictionary<string, string>? globalPax = null;
        Dictionary<string, string>? pendingPax = null;
        string? gnuLongName = null;
        string? gnuLongLink = null;

        while (true)
        {
            var read = await tarStream.ReadAtLeastAsync(header, 512, throwOnEndOfStream: false, ct).ConfigureAwait(false);
            if (read == 0)
            {
                break;
            }

            if (read < 512)
            {
                throw new DownloadFailedException("Truncated tar header.");
            }

            var allZero = true;
            for (var i = 0; i < 512; i++)
            {
                if (header[i] != 0)
                {
                    allZero = false;
                    break;
                }
            }

            if (allZero)
            {
                continue;
            }

            var namePart = ReadNullTerminatedUtf8(header.AsSpan(0, 100));
            var mode = (int)ParseTarNumber(header.AsSpan(100, 8));
            var size = ParseTarNumber(header.AsSpan(124, 12));
            var typeByte = header[156];
            var typeFlag = typeByte == 0 ? '0' : (char)typeByte;
            var linkPart = ReadNullTerminatedUtf8(header.AsSpan(157, 100));
            var magic = ReadNullTerminatedUtf8(header.AsSpan(257, 6));
            var prefix = magic.StartsWith("ustar", StringComparison.Ordinal)
                ? ReadNullTerminatedUtf8(header.AsSpan(345, 155))
                : string.Empty;

            var entryName = string.IsNullOrEmpty(prefix) ? namePart : $"{prefix}/{namePart}";
            var linkName = linkPart;

            if (typeFlag is 'x' or 'g' or 'L' or 'K')
            {
                if (size < 0 || size > 4 * 1024 * 1024)
                {
                    throw new ChecksumMismatchException($"Tar metadata header has invalid size: {size}.");
                }

                var metaBytes = size > 0
                    ? await ReadExactBytesAsync(tarStream, (int)size, ct).ConfigureAwait(false)
                    : [];
                var metaPad = (512 - (size % 512)) % 512;
                if (metaPad > 0)
                {
                    await SkipExactBytesAsync(tarStream, metaPad, ct).ConfigureAwait(false);
                }

                if (typeFlag == 'x')
                {
                    var parsed = ParsePaxRecords(metaBytes);
                    pendingPax ??= new Dictionary<string, string>(StringComparer.Ordinal);
                    foreach (var (k, v) in parsed)
                    {
                        pendingPax[k] = v;
                    }
                }
                else if (typeFlag == 'g')
                {
                    var parsed = ParsePaxRecords(metaBytes);
                    globalPax ??= new Dictionary<string, string>(StringComparer.Ordinal);
                    foreach (var (k, v) in parsed)
                    {
                        globalPax[k] = v;
                    }
                }
                else if (typeFlag == 'L')
                {
                    gnuLongName = ReadNullTerminatedUtf8(metaBytes);
                }
                else if (typeFlag == 'K')
                {
                    gnuLongLink = ReadNullTerminatedUtf8(metaBytes);
                }

                continue;
            }

            if (gnuLongName is not null)
            {
                entryName = gnuLongName;
                gnuLongName = null;
            }

            if (gnuLongLink is not null)
            {
                linkName = gnuLongLink;
                gnuLongLink = null;
            }

            if (globalPax is not null)
            {
                if (globalPax.TryGetValue("path", out var gPath))
                {
                    entryName = gPath;
                }

                if (globalPax.TryGetValue("linkpath", out var gLink))
                {
                    linkName = gLink;
                }

                if (globalPax.TryGetValue("size", out var gSize) &&
                    long.TryParse(gSize, NumberStyles.None, CultureInfo.InvariantCulture, out var parsedGSize))
                {
                    size = parsedGSize;
                }
            }

            if (pendingPax is not null)
            {
                if (pendingPax.TryGetValue("path", out var pPath))
                {
                    entryName = pPath;
                }

                if (pendingPax.TryGetValue("linkpath", out var pLink))
                {
                    linkName = pLink;
                }

                if (pendingPax.TryGetValue("size", out var pSize) &&
                    long.TryParse(pSize, NumberStyles.None, CultureInfo.InvariantCulture, out var parsedPSize))
                {
                    size = parsedPSize;
                }

                pendingPax = null;
            }

            if (size < 0)
            {
                throw new ChecksumMismatchException($"Tar entry '{entryName}' has negative size.");
            }

            var pad = (512 - (size % 512)) % 512;

            if (typeFlag is '3' or '4' or '6')
            {
                throw new ChecksumMismatchException($"Archive contains unsupported device node: '{entryName}'.");
            }

            var cleaned = entryName.TrimEnd('/');
            if (string.IsNullOrEmpty(cleaned) || cleaned == ".")
            {
                if (size + pad > 0)
                {
                    await SkipExactBytesAsync(tarStream, size + pad, ct).ConfigureAwait(false);
                }

                continue;
            }

            var targetPath = AssertSafeRelativeEntry(cleaned, resolvedRoot);

            if (typeFlag == '5' || entryName.EndsWith('/'))
            {
                Directory.CreateDirectory(targetPath);
                if (size + pad > 0)
                {
                    await SkipExactBytesAsync(tarStream, size + pad, ct).ConfigureAwait(false);
                }

                continue;
            }

            if (typeFlag is '2' or '1')
            {
                if (string.IsNullOrEmpty(linkName) || Path.IsPathRooted(linkName) || linkName.StartsWith('/'))
                {
                    throw new ChecksumMismatchException(
                        $"Archive contains unsafe absolute link target: '{entryName}' -> '{linkName}'.");
                }

                var baseForLink = typeFlag == '2'
                    ? Path.GetDirectoryName(targetPath)!
                    : resolvedRoot;
                var resolvedLink = Path.GetFullPath(Path.Combine(baseForLink, linkName));
                if (!IsWithinRoot(resolvedLink, resolvedRoot))
                {
                    throw new ChecksumMismatchException(
                        $"Archive link escapes destination directory: '{entryName}' -> '{linkName}'.");
                }

                if (size + pad > 0)
                {
                    await SkipExactBytesAsync(tarStream, size + pad, ct).ConfigureAwait(false);
                }

                if (typeFlag == '2')
                {
                    deferredSymlinks.Add((targetPath, linkName));
                }
                else
                {
                    Directory.CreateDirectory(Path.GetDirectoryName(targetPath)!);
                    if (File.Exists(targetPath))
                    {
                        File.Delete(targetPath);
                    }

                    File.Copy(resolvedLink, targetPath, overwrite: true);
                }

                continue;
            }

            if (typeFlag == '0')
            {
                Directory.CreateDirectory(Path.GetDirectoryName(targetPath)!);
                await CopyExactToFileAsync(tarStream, targetPath, size, ct).ConfigureAwait(false);
                if (pad > 0)
                {
                    await SkipExactBytesAsync(tarStream, pad, ct).ConfigureAwait(false);
                }

                if (!OperatingSystem.IsWindows())
                {
                    var perms = mode & UnixPermissionMask;
                    if (perms != 0)
                    {
                        File.SetUnixFileMode(targetPath, (UnixFileMode)perms);
                    }
                }
            }
            else if (size + pad > 0)
            {
                await SkipExactBytesAsync(tarStream, size + pad, ct).ConfigureAwait(false);
            }
        }

        foreach (var (targetPath, linkTarget) in deferredSymlinks)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(targetPath)!);
            if (File.Exists(targetPath))
            {
                File.Delete(targetPath);
            }

            File.CreateSymbolicLink(targetPath, linkTarget);
        }
    }
}
