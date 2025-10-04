```console
=== HashMap Benchmark Suite ===

Benchmarking Traditional HashMap...
Benchmarking Linear Split HashMap...

=== COMPARISON: Insert ===

Metric                   Traditional    Linear Split    Speedup
-----------------------------------------------------------------
Average time               354.68 ns       290.56 ns      1.22x
Median time                140.00 ns       220.00 ns      0.64x
P95 time                   270.00 ns       590.00 ns      0.46x
P99 time                  1230.00 ns      1410.00 ns      0.87x
Max time              96892363.00 ns   4472538.00 ns     21.66x

                         Traditional    Linear Split      Ratio
-----------------------------------------------------------------
Peak memory             168110.12 KB    142793.12 KB      1.18x
Final memory            168110.12 KB    142793.12 KB      1.18x

=== COMPARISON: Lookup ===

Metric                   Traditional    Linear Split    Speedup
-----------------------------------------------------------------
Average time                19.23 ns        21.39 ns      0.90x
Median time                 20.00 ns        20.00 ns      1.00x
P95 time                    20.00 ns        30.00 ns      0.67x
P99 time                    20.00 ns        30.00 ns      0.67x
Max time                  8331.00 ns      7860.00 ns      1.06x

                         Traditional    Linear Split      Ratio
-----------------------------------------------------------------
Peak memory             199360.13 KB    174043.13 KB      1.15x
Final memory            199360.13 KB    174043.13 KB      1.15x

=== COMPARISON: Delete ===

Metric                   Traditional    Linear Split    Speedup
-----------------------------------------------------------------
Average time               143.85 ns       145.92 ns      0.99x
Median time                110.00 ns       120.00 ns      0.92x
P95 time                   290.00 ns       290.00 ns      1.00x
P99 time                   490.00 ns       480.00 ns      1.02x
Max time                 11970.00 ns     11901.00 ns      1.01x

                         Traditional    Linear Split      Ratio
-----------------------------------------------------------------
Peak memory             167326.27 KB    142009.27 KB      1.18x
Final memory            165821.77 KB    140504.77 KB      1.18x
```