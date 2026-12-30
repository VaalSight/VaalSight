# VaalSight v4.1+ Brand Emblem & Multi-Size ICO Generator
# Concept A: "The Stepped-Diamond Oculus"
# Dual-theme engineered (Windows 11 Dark #202020 & Light #F3F3F3 >= 3:1 contrast)
# Outputs:
#   - assets\vaalsight.png (1024x1024 transparent master)
#   - assets\vaalsight.ico (16, 20, 24, 32, 48, 64 uncompressed 32-bit BGRA DIB + 256 PNG)
#   - assets\vaalsight_brand_sheet.png (showcase on dark & light Win11 taskbars + size ladder)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$csharp = @"
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;

public static class VaalSightBrandRenderer
{
    // Exact VaalSight Dual-Theme Palette
    private static readonly Color ObsidianPlate   = Color.FromArgb(255, 18, 16, 18);   // #121012
    private static readonly Color BasaltBevel     = Color.FromArgb(255, 36, 30, 34);   // #241E22
    private static readonly Color DarkStone       = Color.FromArgb(255, 28, 22, 26);   // #1C161A
    private static readonly Color BurnishedGold   = Color.FromArgb(255, 227, 180, 90); // #E3B45A
    private static readonly Color PaleGoldSpec    = Color.FromArgb(255, 255, 232, 168);// #FFE8A8
    private static readonly Color TarnishedBronze = Color.FromArgb(255, 140, 98, 38);  // #8C6226
    private static readonly Color DeepBronze      = Color.FromArgb(255, 78, 52, 20);   // #4E3414
    private static readonly Color BloodRuby       = Color.FromArgb(255, 200, 30, 43);  // #C81E2B
    private static readonly Color DeepCrimson     = Color.FromArgb(255, 92, 8, 18);    // #5C0812
    private static readonly Color EmberCore       = Color.FromArgb(255, 255, 77, 77);  // #FF4D4D
    private static readonly Color BoneSpark       = Color.FromArgb(255, 255, 242, 220);// #FFF2DC

    private static PointF[] BuildSteppedDiamond(float cx, float cy, float r, float stepDepth, float stepWidth)
    {
        // Mesoamerican Vaal stepped-diamond silhouette (20 vertices, symmetric 4 quadrants)
        // Outer apexes at N, E, S, W with carved stepped shoulders along each diagonal edge
        float s1 = 0.24f;
        float s2 = 0.50f;
        float s3 = 0.74f;
        float d  = stepDepth; // radial inset for notch

        var pts = new List<PointF>();
        // Helper to map (u, v) in first quadrant (top -> right) where u + v = 1 on pure diamond
        Func<float, float, PointF> Q = (u, v) => new PointF(cx + u * r, cy + v * r);

        // Top apex (0, -1) -> Right apex (1, 0)
        pts.Add(Q(0.00f, -1.00f));
        pts.Add(Q(s1, -(1.00f - s1)));
        pts.Add(Q(s1 + d * 0.45f, -(1.00f - s1) + d * 0.95f));
        pts.Add(Q(s2 - stepWidth, -(1.00f - s2) + d * 0.40f));
        pts.Add(Q(s2 + stepWidth * 0.35f, -(1.00f - s2) - stepWidth * 0.35f));
        pts.Add(Q(s3 - d * 0.95f, -(1.00f - s3) - d * 0.45f));
        pts.Add(Q(s3, -(1.00f - s3)));

        // Right apex (1, 0) -> Bottom apex (0, 1)
        pts.Add(Q(1.00f, 0.00f));
        pts.Add(Q(1.00f - s1, s1));
        pts.Add(Q(1.00f - s1 - d * 0.95f, s1 + d * 0.45f));
        pts.Add(Q(1.00f - s2 - d * 0.40f, s2 - stepWidth));
        pts.Add(Q(1.00f - s2 + stepWidth * 0.35f, s2 + stepWidth * 0.35f));
        pts.Add(Q(1.00f - s3 + d * 0.45f, s3 - d * 0.95f));
        pts.Add(Q(1.00f - s3, s3));

        // Bottom apex (0, 1) -> Left apex (-1, 0)
        pts.Add(Q(0.00f, 1.00f));
        pts.Add(Q(-s1, 1.00f - s1));
        pts.Add(Q(-s1 - d * 0.45f, 1.00f - s1 - d * 0.95f));
        pts.Add(Q(-s2 + stepWidth, 1.00f - s2 - d * 0.40f));
        pts.Add(Q(-s2 - stepWidth * 0.35f, 1.00f - s2 + stepWidth * 0.35f));
        pts.Add(Q(-s3 + d * 0.95f, 1.00f - s3 + d * 0.45f));
        pts.Add(Q(-s3, 1.00f - s3));

        // Left apex (-1, 0) -> Top apex (0, -1)
        pts.Add(Q(-1.00f, 0.00f));
        pts.Add(Q(-(1.00f - s1), -s1));
        pts.Add(Q(-(1.00f - s1) + d * 0.95f, -s1 - d * 0.45f));
        pts.Add(Q(-(1.00f - s2) + d * 0.40f, -s2 + stepWidth));
        pts.Add(Q(-(1.00f - s2) - stepWidth * 0.35f, -s2 - stepWidth * 0.35f));
        pts.Add(Q(-(1.00f - s3) - d * 0.45f, -s3 + d * 0.95f));
        pts.Add(Q(-(1.00f - s3), -s3));

        return pts.ToArray();
    }

    private static PointF[] BuildDiamond(float cx, float cy, float rx, float ry)
    {
        return new[] {
            new PointF(cx, cy - ry),
            new PointF(cx + rx, cy),
            new PointF(cx, cy + ry),
            new PointF(cx - rx, cy)
        };
    }

    public static Bitmap RenderMasterEmblem(int size, bool simplifiedForSmall)
    {
        var bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb);
        using (var g = Graphics.FromImage(bmp))
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.CompositingQuality = CompositingQuality.HighQuality;
            g.Clear(Color.Transparent);

            float cx = size * 0.5f;
            float cy = size * 0.5f;
            float rOuter = size * (simplifiedForSmall ? 0.47f : 0.46f);

            // 1. Subtle ambient shadow halo (gives crisp lift on Light Win11 taskbar)
            if (!simplifiedForSmall)
            {
                using (var shadowPath = new GraphicsPath())
                {
                    shadowPath.AddPolygon(BuildSteppedDiamond(cx, cy + size * 0.014f, rOuter * 1.015f, 0.075f, 0.045f));
                    using (var pgb = new PathGradientBrush(shadowPath))
                    {
                        pgb.CenterColor = Color.FromArgb(145, 0, 0, 0);
                        pgb.SurroundColors = new[] { Color.FromArgb(0, 0, 0, 0) };
                        g.FillPath(pgb, shadowPath);
                    }
                }
            }

            // 2. Outer Obsidian Shield Silhouette (guarantees >= 3:1 contrast on BOTH light and dark taskbars)
            PointF[] outerPoly = simplifiedForSmall
                ? BuildDiamond(cx, cy, rOuter, rOuter)
                : BuildSteppedDiamond(cx, cy, rOuter, 0.072f, 0.042f);

            using (var outerBrush = new LinearGradientBrush(
                new PointF(cx, cy - rOuter), new PointF(cx, cy + rOuter),
                BasaltBevel, ObsidianPlate))
            {
                g.FillPolygon(outerBrush, outerPoly);
            }

            // 3. Burnished Vaal Gold Outer Bevel Frame
            float goldInset = simplifiedForSmall ? rOuter * 0.90f : rOuter * 0.935f;
            PointF[] goldOuter = simplifiedForSmall
                ? BuildDiamond(cx, cy, goldInset, goldInset)
                : BuildSteppedDiamond(cx, cy, goldInset, 0.070f, 0.040f);

            using (var goldGrad = new LinearGradientBrush(
                new PointF(cx - rOuter * 0.6f, cy - rOuter),
                new PointF(cx + rOuter * 0.6f, cy + rOuter),
                PaleGoldSpec, DeepBronze))
            {
                var blend = new ColorBlend(4);
                blend.Colors = new[] { PaleGoldSpec, BurnishedGold, TarnishedBronze, DeepBronze };
                blend.Positions = new[] { 0.0f, 0.32f, 0.72f, 1.0f };
                goldGrad.InterpolationColors = blend;
                g.FillPolygon(goldGrad, goldOuter);
            }

            // 4. Inner Obsidian Plate (recessed altar bed)
            float innerPlateR = simplifiedForSmall ? rOuter * 0.72f : rOuter * 0.80f;
            PointF[] innerPoly = simplifiedForSmall
                ? BuildDiamond(cx, cy, innerPlateR, innerPlateR)
                : BuildSteppedDiamond(cx, cy, innerPlateR, 0.062f, 0.036f);

            using (var platePath = new GraphicsPath())
            {
                platePath.AddPolygon(innerPoly);
                using (var plateGrad = new PathGradientBrush(platePath))
                {
                    plateGrad.CenterPoint = new PointF(cx, cy - size * 0.04f);
                    plateGrad.CenterColor = Color.FromArgb(255, 42, 24, 30);
                    plateGrad.SurroundColors = new[] { ObsidianPlate };
                    g.FillPath(plateGrad, platePath);
                }
            }

            // 5. Recessed Engraved Inner Gold Hairline + Cardinal Chevrons (full detail only)
            if (!simplifiedForSmall)
            {
                float hairlineR = rOuter * 0.70f;
                using (var hairlinePen = new Pen(Color.FromArgb(145, TarnishedBronze), Math.Max(1.5f, size * 0.0045f)))
                {
                    g.DrawPolygon(hairlinePen, BuildDiamond(cx, cy, hairlineR, hairlineR));
                }

                // 4 Cardinal Gold Spikes / Sighting Reticles pointing inward toward the Oculus
                float spikeOuter = rOuter * 0.86f;
                float spikeInner = rOuter * 0.56f;
                float spikeHalfW = size * 0.022f;
                using (var spikeBrush = new LinearGradientBrush(
                    new PointF(cx, cy - spikeOuter), new PointF(cx, cy + spikeOuter),
                    PaleGoldSpec, TarnishedBronze))
                {
                    // Top spike
                    g.FillPolygon(spikeBrush, new[] {
                        new PointF(cx, cy - spikeOuter),
                        new PointF(cx + spikeHalfW, cy - spikeInner - size * 0.055f),
                        new PointF(cx, cy - spikeInner),
                        new PointF(cx - spikeHalfW, cy - spikeInner - size * 0.055f)
                    });
                    // Bottom spike
                    g.FillPolygon(spikeBrush, new[] {
                        new PointF(cx, cy + spikeOuter),
                        new PointF(cx + spikeHalfW, cy + spikeInner + size * 0.055f),
                        new PointF(cx, cy + spikeInner),
                        new PointF(cx - spikeHalfW, cy + spikeInner + size * 0.055f)
                    });
                    // Left spike
                    g.FillPolygon(spikeBrush, new[] {
                        new PointF(cx - spikeOuter, cy),
                        new PointF(cx - spikeInner - size * 0.055f, cy - spikeHalfW),
                        new PointF(cx - spikeInner, cy),
                        new PointF(cx - spikeInner - size * 0.055f, cy + spikeHalfW)
                    });
                    // Right spike
                    g.FillPolygon(spikeBrush, new[] {
                        new PointF(cx + spikeOuter, cy),
                        new PointF(cx + spikeInner + size * 0.055f, cy - spikeHalfW),
                        new PointF(cx + spikeInner, cy),
                        new PointF(cx + spikeInner + size * 0.055f, cy + spikeHalfW)
                    });
                }
            }

            // 6. Crimson Ambient Backglow behind the Oculus
            float glowR = size * (simplifiedForSmall ? 0.30f : 0.32f);
            using (var glowPath = new GraphicsPath())
            {
                glowPath.AddEllipse(cx - glowR, cy - glowR, glowR * 2, glowR * 2);
                using (var glowBrush = new PathGradientBrush(glowPath))
                {
                    glowBrush.CenterColor = Color.FromArgb(simplifiedForSmall ? 180 : 150, 210, 22, 36);
                    glowBrush.SurroundColors = new[] { Color.FromArgb(0, 120, 10, 20) };
                    g.FillPath(glowBrush, glowPath);
                }
            }

            // 7. Vaal Oculus Almond Eye Socket (Gold Eyelid Bezel)
            float eyeW = size * (simplifiedForSmall ? 0.48f : 0.44f);
            float eyeH = size * (simplifiedForSmall ? 0.30f : 0.255f);

            using (var eyeOuterPath = new GraphicsPath())
            {
                eyeOuterPath.AddBezier(
                    cx - eyeW * 0.56f, cy,
                    cx - eyeW * 0.26f, cy - eyeH * 0.72f,
                    cx + eyeW * 0.26f, cy - eyeH * 0.72f,
                    cx + eyeW * 0.56f, cy);
                eyeOuterPath.AddBezier(
                    cx + eyeW * 0.56f, cy,
                    cx + eyeW * 0.26f, cy + eyeH * 0.72f,
                    cx - eyeW * 0.26f, cy + eyeH * 0.72f,
                    cx - eyeW * 0.56f, cy);
                eyeOuterPath.CloseFigure();

                using (var lidBrush = new LinearGradientBrush(
                    new PointF(cx, cy - eyeH), new PointF(cx, cy + eyeH),
                    PaleGoldSpec, DeepBronze))
                {
                    g.FillPath(lidBrush, eyeOuterPath);
                }
            }

            // 8. Inner Blood-Ruby Eye Sclera / Glowing Gem Cavity
            using (var eyeInnerPath = new GraphicsPath())
            {
                float iw = eyeW * 0.87f;
                float ih = eyeH * 0.82f;
                eyeInnerPath.AddBezier(
                    cx - iw * 0.54f, cy,
                    cx - iw * 0.25f, cy - ih * 0.68f,
                    cx + iw * 0.25f, cy - ih * 0.68f,
                    cx + iw * 0.54f, cy);
                eyeInnerPath.AddBezier(
                    cx + iw * 0.54f, cy,
                    cx + iw * 0.25f, cy + ih * 0.68f,
                    cx - iw * 0.25f, cy + ih * 0.68f,
                    cx - iw * 0.54f, cy);
                eyeInnerPath.CloseFigure();

                using (var rubyBrush = new PathGradientBrush(eyeInnerPath))
                {
                    rubyBrush.CenterPoint = new PointF(cx, cy);
                    rubyBrush.CenterColor = EmberCore;
                    rubyBrush.SurroundColors = new[] { DeepCrimson };
                    var cb = new ColorBlend(3);
                    cb.Colors = new[] { DeepCrimson, BloodRuby, EmberCore };
                    cb.Positions = new[] { 0.0f, 0.55f, 1.0f };
                    rubyBrush.InterpolationColors = cb;
                    g.FillPath(rubyBrush, eyeInnerPath);
                }

                // Clip interior iris & pupil to the eye cavity
                var prevClip = g.Clip;
                g.SetClip(eyeInnerPath);

                // Faceted Blood-Ruby Iris Ring
                float irisR = size * (simplifiedForSmall ? 0.135f : 0.118f);
                using (var irisPath = new GraphicsPath())
                {
                    irisPath.AddEllipse(cx - irisR, cy - irisR, irisR * 2, irisR * 2);
                    using (var irisBrush = new PathGradientBrush(irisPath))
                    {
                        irisBrush.CenterPoint = new PointF(cx, cy - irisR * 0.12f);
                        irisBrush.CenterColor = Color.FromArgb(255, 255, 132, 92);
                        irisBrush.SurroundColors = new[] { BloodRuby };
                        g.FillPath(irisBrush, irisPath);
                    }
                    if (!simplifiedForSmall)
                    {
                        using (var irisPen = new Pen(Color.FromArgb(180, BurnishedGold), Math.Max(1.2f, size * 0.005f)))
                        {
                            g.DrawEllipse(irisPen, cx - irisR, cy - irisR, irisR * 2, irisR * 2);
                        }
                    }
                }

                // Vertical Obsidian Slit Pupil (Vaal / Sauron-like razor precision)
                float slitW = size * (simplifiedForSmall ? 0.052f : 0.044f);
                float slitH = size * (simplifiedForSmall ? 0.22f : 0.205f);
                using (var slitPath = new GraphicsPath())
                {
                    slitPath.AddBezier(
                        cx, cy - slitH * 0.52f,
                        cx + slitW * 0.72f, cy - slitH * 0.18f,
                        cx + slitW * 0.72f, cy + slitH * 0.18f,
                        cx, cy + slitH * 0.52f);
                    slitPath.AddBezier(
                        cx, cy + slitH * 0.52f,
                        cx - slitW * 0.72f, cy + slitH * 0.18f,
                        cx - slitW * 0.72f, cy - slitH * 0.18f,
                        cx, cy - slitH * 0.52f);
                    slitPath.CloseFigure();

                    using (var slitBrush = new SolidBrush(ObsidianPlate))
                        g.FillPath(slitBrush, slitPath);

                    // Razor inner ember reflection along slit edge
                    if (!simplifiedForSmall)
                    {
                        using (var slitRim = new Pen(Color.FromArgb(180, EmberCore), Math.Max(1.0f, size * 0.0032f)))
                            g.DrawPath(slitRim, slitPath);
                    }
                }

                // Bone-White Specular Gem Spark (top-left of iris, makes the eye look alive at 16px & 256px)
                float sparkR = size * (simplifiedForSmall ? 0.030f : 0.024f);
                float sx = cx - irisR * 0.42f;
                float sy = cy - irisR * 0.40f;
                using (var sparkBrush = new SolidBrush(BoneSpark))
                    g.FillEllipse(sparkBrush, sx - sparkR, sy - sparkR, sparkR * 2, sparkR * 2);

                if (!simplifiedForSmall)
                {
                    float spark2R = size * 0.011f;
                    using (var spark2Brush = new SolidBrush(Color.FromArgb(200, BoneSpark)))
                        g.FillEllipse(spark2Brush, cx + irisR * 0.36f - spark2R, cy + irisR * 0.36f - spark2R, spark2R * 2, spark2R * 2);
                }

                g.Clip = prevClip;
            }

            // 9. Crisp Outer Obsidian Rim Stroke so silhouette never blurs on Light taskbar
            using (var rimPen = new Pen(Color.FromArgb(235, ObsidianPlate), Math.Max(1.2f, size * (simplifiedForSmall ? 0.035f : 0.012f))))
            {
                rimPen.LineJoin = LineJoin.Miter;
                g.DrawPolygon(rimPen, outerPoly);
            }
        }
        return bmp;
    }

    public static Bitmap Downsample4x(int targetSize, bool simplified)
    {
        int superSize = targetSize * 4;
        using (var hi = RenderMasterEmblem(superSize, simplified))
        {
            var lo = new Bitmap(targetSize, targetSize, PixelFormat.Format32bppArgb);
            using (var g = Graphics.FromImage(lo))
            {
                g.SmoothingMode = SmoothingMode.HighQuality;
                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                g.CompositingQuality = CompositingQuality.HighQuality;
                g.DrawImage(hi, new Rectangle(0, 0, targetSize, targetSize),
                                new Rectangle(0, 0, superSize, superSize), GraphicsUnit.Pixel);
            }
            return lo;
        }
    }

    private static byte[] EncodeBmpDibFrame(Bitmap bmp)
    {
        int w = bmp.Width;
        int h = bmp.Height;
        int xorStride = w * 4;
        int andStride = ((w + 31) / 32) * 4;
        int xorSize = xorStride * h;
        int andSize = andStride * h;

        using (var ms = new MemoryStream())
        using (var bw = new BinaryWriter(ms))
        {
            // BITMAPINFOHEADER (40 bytes)
            bw.Write((uint)40);
            bw.Write((int)w);
            bw.Write((int)(h * 2)); // XOR + AND mask height
            bw.Write((ushort)1);
            bw.Write((ushort)32);
            bw.Write((uint)0); // BI_RGB uncompressed
            bw.Write((uint)(xorSize + andSize));
            bw.Write((int)0);
            bw.Write((int)0);
            bw.Write((uint)0);
            bw.Write((uint)0);

            var rect = new Rectangle(0, 0, w, h);
            var data = bmp.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            try
            {
                byte[] pixels = new byte[Math.Abs(data.Stride) * h];
                Marshal.Copy(data.Scan0, pixels, 0, pixels.Length);

                // Write bottom-up BGRA rows
                for (int y = h - 1; y >= 0; y--)
                {
                    int rowStart = y * data.Stride;
                    bw.Write(pixels, rowStart, w * 4);
                }
                // Write bottom-up 1-bit AND mask (0 = visible, 1 = transparent)
                byte[] andRow = new byte[andStride];
                for (int y = h - 1; y >= 0; y--)
                {
                    Array.Clear(andRow, 0, andStride);
                    int rowStart = y * data.Stride;
                    for (int x = 0; x < w; x++)
                    {
                        byte alpha = pixels[rowStart + x * 4 + 3];
                        if (alpha == 0)
                        {
                            andRow[x >> 3] |= (byte)(0x80 >> (x & 7));
                        }
                    }
                    bw.Write(andRow);
                }
            }
            finally
            {
                bmp.UnlockBits(data);
            }
            return ms.ToArray();
        }
    }

    private static byte[] EncodePngFrame(Bitmap bmp)
    {
        using (var ms = new MemoryStream())
        {
            bmp.Save(ms, ImageFormat.Png);
            return ms.ToArray();
        }
    }

    public static void BuildAllAssets(string assetsDir)
    {
        // 1. 1024x1024 Master PNG
        using (var master = Downsample4x(1024, false))
        {
            master.Save(Path.Combine(assetsDir, "vaalsight.png"), ImageFormat.Png);
        }

        // 2. Multi-Size Windows 11 ICO:
        //    16, 20, 24 -> simplified high-contrast mipmaps (uncompressed 32-bit BGRA DIB)
        //    32, 48, 64 -> full detail (uncompressed 32-bit BGRA DIB)
        //    256        -> full detail (PNG-compressed)
        int[] sizes = new[] { 16, 20, 24, 32, 48, 64, 256 };
        var frames = new List<Tuple<int, byte[]>>();
        foreach (int s in sizes)
        {
            bool simplified = (s <= 24);
            using (var bmp = Downsample4x(s, simplified))
            {
                byte[] payload = (s == 256) ? EncodePngFrame(bmp) : EncodeBmpDibFrame(bmp);
                frames.Add(Tuple.Create(s, payload));
            }
        }

        string icoPath = Path.Combine(assetsDir, "vaalsight.ico");
        using (var fs = new FileStream(icoPath, FileMode.Create, FileAccess.Write))
        using (var bw = new BinaryWriter(fs))
        {
            bw.Write((ushort)0); // Reserved
            bw.Write((ushort)1); // Type 1 = ICO
            bw.Write((ushort)frames.Count);

            int offset = 6 + 16 * frames.Count;
            foreach (var f in frames)
            {
                int s = f.Item1;
                byte[] data = f.Item2;
                bw.Write((byte)(s >= 256 ? 0 : s));
                bw.Write((byte)(s >= 256 ? 0 : s));
                bw.Write((byte)0);  // Palette
                bw.Write((byte)0);  // Reserved
                bw.Write((ushort)1); // Planes
                bw.Write((ushort)32); // BPP
                bw.Write((uint)data.Length);
                bw.Write((uint)offset);
                offset += data.Length;
            }
            foreach (var f in frames)
            {
                bw.Write(f.Item2);
            }
        }

        // 3. Brand Audit Sheet (1200x640): Master Showcase + Dark & Light Win11 Taskbar Ladder
        using (var sheet = new Bitmap(1200, 640, PixelFormat.Format32bppArgb))
        using (var g = Graphics.FromImage(sheet))
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.TextRenderingHint = System.Drawing.Text.TextRenderingHint.ClearTypeGridFit;
            g.Clear(Color.FromArgb(255, 16, 14, 16));

            // Left panel: Dark obsidian hero showcase
            using (var heroBrush = new LinearGradientBrush(new Rectangle(0, 0, 520, 640),
                Color.FromArgb(255, 24, 18, 22), Color.FromArgb(255, 12, 10, 12), 45f))
                g.FillRectangle(heroBrush, 0, 0, 520, 640);

            using (var heroIcon = Downsample4x(360, false))
                g.DrawImage(heroIcon, 80, 95, 360, 360);

            using (var titleFont = new Font("Georgia", 26f, FontStyle.Bold))
            using (var subFont = new Font("Segoe UI", 11f, FontStyle.Regular))
            using (var goldBrush = new SolidBrush(BurnishedGold))
            using (var mutedBrush = new SolidBrush(Color.FromArgb(255, 180, 168, 152)))
            {
                g.DrawString("VAALSIGHT", titleFont, goldBrush, 145, 480);
                g.DrawString("Stepped-Diamond Oculus  ·  Win11 Dual-Theme ICO", subFont, mutedBrush, 88, 526);
            }

            // Right top panel: Windows 11 Dark Taskbar (#202020)
            g.FillRectangle(new SolidBrush(Color.FromArgb(255, 32, 32, 32)), 548, 36, 616, 260);
            using (var lblFont = new Font("Segoe UI", 11f, FontStyle.Bold))
            using (var smallFont = new Font("Segoe UI", 9f, FontStyle.Regular))
            using (var whiteBrush = new SolidBrush(Color.FromArgb(255, 232, 232, 232)))
            using (var darkBrush = new SolidBrush(Color.FromArgb(255, 30, 30, 30)))
            {
                g.DrawString("Windows 11 Dark Taskbar (#202020)", lblFont, whiteBrush, 572, 54);
                int[] ladder = new[] { 128, 64, 48, 32, 24, 20, 16 };
                int x = 576;
                foreach (int sz in ladder)
                {
                    using (var ic = Downsample4x(sz, sz <= 24))
                    {
                        int y = 225 - sz;
                        g.DrawImage(ic, x, y, sz, sz);
                        g.DrawString(sz + "px", smallFont, whiteBrush, x + Math.Max(0, (sz - 26) / 2), 240);
                        x += Math.Max(sz, 36) + 22;
                    }
                }

                // Right bottom panel: Windows 11 Light Taskbar (#F3F3F3)
                g.FillRectangle(new SolidBrush(Color.FromArgb(255, 243, 243, 243)), 548, 336, 616, 260);
                g.DrawString("Windows 11 Light Taskbar (#F3F3F3)", lblFont, darkBrush, 572, 354);
                x = 576;
                foreach (int sz in ladder)
                {
                    using (var ic = Downsample4x(sz, sz <= 24))
                    {
                        int y = 525 - sz;
                        g.DrawImage(ic, x, y, sz, sz);
                        g.DrawString(sz + "px", smallFont, darkBrush, x + Math.Max(0, (sz - 26) / 2), 540);
                        x += Math.Max(sz, 36) + 22;
                    }
                }
            }

            sheet.Save(Path.Combine(assetsDir, "vaalsight_brand_sheet.png"), ImageFormat.Png);
        }
    }
}
"@

Add-Type -TypeDefinition $csharp -ReferencedAssemblies System.Drawing
$assetsDir = "C:\Users\Administrador\OneDrive\Documentos\My Games\Path of Exile 2\poe2-companion\assets"
[VaalSightBrandRenderer]::BuildAllAssets($assetsDir)
Get-Item "$assetsDir\vaalsight.png", "$assetsDir\vaalsight.ico", "$assetsDir\vaalsight_brand_sheet.png" | Select-Object Name, Length, LastWriteTime | Format-Table -AutoSize
