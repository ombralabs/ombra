// Keep Chromium's UI image canvases while reusing the supplied Ombra C at its original pixel size.
import Foundation
import CoreGraphics
import ImageIO

let assets = URL(fileURLWithPath: CommandLine.arguments[1])
for (prefix, width, height) in [("version-logo", 171, 32), ("payment-logo", 97, 22)] {
  for white in [false, true] {
    for scale in [1, 2] {
      let suffix = white ? "-white" : ""
      let input = assets.appendingPathComponent("\(height * scale)\(suffix).png")
      let source = CGImageSourceCreateWithURL(input as CFURL, nil)!
      let image = CGImageSourceCreateImageAtIndex(source, 0, nil)!
      let canvas = CGContext(data: nil, width: width * scale, height: height * scale,
          bitsPerComponent: 8, bytesPerRow: width * scale * 4,
          space: image.colorSpace ?? CGColorSpaceCreateDeviceRGB(),
          bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
      canvas.interpolationQuality = .none
      canvas.draw(image, in: CGRect(x: (width * scale - image.width) / 2, y: 0,
                                    width: image.width, height: image.height))
      let name = "\(prefix)\(suffix)\(scale == 2 ? "@2x" : "").png"
      let output = CGImageDestinationCreateWithURL(assets.appendingPathComponent(name) as CFURL,
                                                  "public.png" as CFString, 1, nil)!
      CGImageDestinationAddImage(output, canvas.makeImage()!, nil)
      precondition(CGImageDestinationFinalize(output))
    }
  }
}
