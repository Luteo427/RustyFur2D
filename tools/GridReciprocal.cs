// Rebuild the packed grid scale corrections in an isolated Unity 6000.5.11f1
// Windows Editor project. Put this script under Assets/Editor, invoke
// -executeMethod GridReciprocal.Run, and compare the SHA-256 before replacing
// crates/rustyfur/src/tiles/grid_reciprocal.bin with the file in the temp folder.
using System;
using System.IO;
using UnityEngine;

public static class GridReciprocal
{
    public static void Run()
    {
        var t = new GameObject("Grid scale calibration").transform;
        try
        {
            var bytes = new byte[1 << 21];
            int Error(float x)
            {
                t.localScale = new Vector3(x, .75f, 1);
                var actual = t.InverseTransformPoint(Vector3.right).x;
                return BitConverter.SingleToInt32Bits(actual) - BitConverter.SingleToInt32Bits(1f / x);
            }

            for (int i = 0; i < (1 << 23); i++)
            {
                float x = BitConverter.Int32BitsToSingle(0x3f800000 + i);
                int delta = Error(x);
                if (delta < -1 || delta > 1 ||
                    (i % 37 == 0 && (Error(-x * 16f) != delta || Error(x / 16f) != delta)))
                    throw new InvalidOperationException($"Unexpected rounding at {x:R}");
                bytes[i >> 2] |= (byte)((delta & 3) << (2 * (i & 3)));
            }
            File.WriteAllBytes(Path.Combine(Path.GetTempPath(), "grid_reciprocal.bin"), bytes);
        }
        finally
        {
            UnityEngine.Object.DestroyImmediate(t.gameObject);
        }
    }
}
