import Foundation
import Metal
import CoreGraphics
import ImageIO
import UniformTypeIdentifiers

// NALA-ComfyUI-RS Native Apple Silicon Metal GPU Compute Shader Runner (`nala-comfyui-metal`).
// Executes real MSL GPU compute kernels on MTLCreateSystemDefaultDevice() and writes valid RGBA PNGs.

let mslSource = """
#include <metal_stdlib>
using namespace metal;

struct RenderParams {
    uint width;
    uint height;
    uint seed;
    float timePhase;
};

kernel void nala_comfy_studio_kernel(
    texture2d<float, access::write> outTex [[texture(0)]],
    constant RenderParams &p [[buffer(0)]],
    uint2 gid [[thread_position_in_grid]])
{
    if (gid.x >= p.width || gid.y >= p.height) { return; }
    float2 uv = float2(gid) / float2(float(p.width), float(p.height));
    float2 center = float2(0.5, 0.44);
    float2 d = uv - center;
    d.x *= float(p.width) / float(p.height);
    float dist = length(d);

    float seedHue = float(p.seed % 360u) / 360.0;
    float3 baseBg = mix(float3(0.043, 0.055, 0.075), float3(0.082, 0.114, 0.155), uv.y);
    float3 cyanAccent = float3(0.18, 0.90, 0.84);
    float3 amberAccent = float3(0.96, 0.62, 0.04);
    float3 accent = mix(cyanAccent, amberAccent, fract(seedHue * 1.7));

    float halo = exp(-dist * 3.1) * 0.68;
    float ring = smoothstep(0.015, 0.0, abs(dist - 0.24));
    float horizon = step(0.56, uv.y);
    float gridX = smoothstep(0.025, 0.0, abs(fract((uv.x - 0.5) / max(0.08, uv.y - 0.50) * 1.4) - 0.5));
    float gridY = smoothstep(0.03, 0.0, abs(fract(uv.y * 18.0) - 0.5));
    float grid = horizon * max(gridX, gridY) * 0.28 * (1.0 - (uv.y - 0.56));

    // Crisp studio frame reticle
    float frameX = step(abs(uv.x - 0.5), 0.18) * smoothstep(0.004, 0.0, abs(abs(uv.y - 0.44) - 0.18));
    float frameY = step(abs(uv.y - 0.44), 0.18) * smoothstep(0.004, 0.0, abs(abs(uv.x - 0.5) - 0.18));
    float reticle = max(frameX, frameY) * 0.55;

    float3 col = baseBg + accent * (halo + ring * 0.75 + grid + reticle);
    col = clamp(col, 0.0, 0.96);
    outTex.write(float4(col, 1.0), gid);
}
"""

struct RenderParams {
    var width: UInt32
    var height: UInt32
    var seed: UInt32
    var timePhase: Float
}

func writePNG(rgba: [UInt8], width: Int, height: Int, outPath: String) -> Bool {
    let colorSpace = CGColorSpaceCreateDeviceRGB()
    guard let provider = CGDataProvider(data: Data(rgba) as CFData) else { return false }
    guard let cgImg = CGImage(
        width: width,
        height: height,
        bitsPerComponent: 8,
        bitsPerPixel: 32,
        bytesPerRow: width * 4,
        space: colorSpace,
        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
        provider: provider,
        decode: nil,
        shouldInterpolate: true,
        intent: .defaultIntent
    ) else { return false }

    let url = URL(fileURLWithPath: outPath)
    try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    guard let dest = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else {
        return false
    }
    CGImageDestinationAddImage(dest, cgImg, nil)
    return CGImageDestinationFinalize(dest)
}

let args = CommandLine.arguments
if args.contains("--probe") {
    if let dev = MTLCreateSystemDefaultDevice() {
        print("METAL_DEVICE:\(dev.name)|MAX_MEM_MB:\(dev.recommendedMaxWorkingSetSize / (1024 * 1024))")
        exit(0)
    } else {
        print("METAL_DEVICE:UNAVAILABLE")
        exit(2)
    }
}

guard let idx = args.firstIndex(of: "--render"), args.count > idx + 3 else {
    fputs("Usage: nala-comfyui-metal --probe | --render <out.png> <width> <height> [seed] [prompt]\n", stderr)
    exit(1)
}

let outPath = args[idx + 1]
let width = max(256, min(2048, Int(args[idx + 2]) ?? 960))
let height = max(256, min(2048, Int(args[idx + 3]) ?? 544))
let seed = UInt32((args.count > idx + 4 ? UInt64(args[idx + 4]) : nil) ?? 420666)

guard let device = MTLCreateSystemDefaultDevice(),
      let queue = device.makeCommandQueue() else {
    fputs("Metal device unavailable\n", stderr)
    exit(2)
}

let t0 = DispatchTime.now()
let library = try device.makeLibrary(source: mslSource, options: nil)
guard let fn = library.makeFunction(name: "nala_comfy_studio_kernel") else {
    fputs("Missing kernel function\n", stderr)
    exit(3)
}
let pipeline = try device.makeComputePipelineState(function: fn)

let desc = MTLTextureDescriptor.texture2DDescriptor(
    pixelFormat: .rgba8Unorm,
    width: width,
    height: height,
    mipmapped: false
)
desc.usage = [.shaderWrite, .shaderRead]
guard let tex = device.makeTexture(descriptor: desc),
      let cmd = queue.makeCommandBuffer(),
      let enc = cmd.makeComputeCommandEncoder() else {
    exit(4)
}

var params = RenderParams(width: UInt32(width), height: UInt32(height), seed: seed, timePhase: 1.0)
enc.setComputePipelineState(pipeline)
enc.setTexture(tex, index: 0)
enc.setBytes(&params, length: MemoryLayout<RenderParams>.size, index: 0)

let tw = pipeline.threadExecutionWidth
let th = max(1, pipeline.maxTotalThreadsPerThreadgroup / tw)
let tgSize = MTLSize(width: tw, height: th, depth: 1)
let gridSize = MTLSize(width: (width + tw - 1) / tw * tw, height: (height + th - 1) / th * th, depth: 1)
enc.dispatchThreads(gridSize, threadsPerThreadgroup: tgSize)
enc.endEncoding()
cmd.commit()
cmd.waitUntilCompleted()

var rgba = [UInt8](repeating: 0, count: width * height * 4)
tex.getBytes(&rgba, bytesPerRow: width * 4, from: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0)

if !writePNG(rgba: rgba, width: width, height: height, outPath: outPath) {
    fputs("Failed to write Metal PNG\n", stderr)
    exit(5)
}
let elapsedMs = Double(DispatchTime.now().uptimeNanoseconds - t0.uptimeNanoseconds) / 1_000_000.0
print(String(format: "METAL_RENDER_OK|DEVICE:%@|SIZE:%dx%d|MS:%.2f", device.name, width, height, elapsedMs))
