Collection of benchmarks for `wgpu`. All of them measure CPU time, except `Mesh Shader`, which measures GPU time.

These benchmarks are designed as a first line of defence against performance regressions and generally approximate the performance for users.

## Usage

```sh
# Run all benchmarks
cargo bench -p wgpu-benchmark
# Run a specific benchmarks that contains "filter" in its name
cargo bench -p wgpu-benchmark -- "filter"
```

Use `WGPU_BACKEND` and `WGPU_ADAPTER_NAME` to adjust which device the benchmarks use. [More info on env vars](../README.md#environment-variables).

## Comparing Against a Baseline

To compare the current benchmarks against a baseline, you can use the `--save-baseline` and `--baseline` flags.

For example, to compare v28 against trunk, you could run the following:

```sh
git checkout v28
# Run the baseline benchmarks
cargo bench -p wgpu-benchmark -- --save-baseline "v28"

git checkout trunk
# Run the current benchmarks
cargo bench -p wgpu-benchmark -- --baseline "v28"
```

The current benchmarking framework was added before v28, so comparisons only work after it was added. Before that the same commands will work, but comparison will be done using `criterion`.

## Integration with Profilers

The benchmarks can be run with a profiler to get more detailed information about where time is being spent.
Integrations are available for `tracy` and `superluminal`.

#### Tracy

Tracy is available prebuilt for Windows on [github](https://github.com/wolfpld/tracy/releases/latest/).

```sh
# Once this is running, you can connect to it with the Tracy Profiler
cargo bench -p wgpu-benchmark --features tracy,profiling/profile-with-tracy
```

#### Superluminal

Superluminal is a paid product for windows available [here](https://superluminal.eu/).

```sh
# This command will build the benchmarks, and display the path to the executable
cargo bench -p wgpu-benchmark --features profiling/profile-with-superluminal -- -h

# Have Superluminal run the following command (replacing with the path to the executable)
<path_to_exe> --bench "filter"
```

#### `perf` and others

You can follow the same pattern as above to run the benchmarks with other profilers.
For example, the command line tool `perf` can be used to profile the benchmarks.

```sh
# This command will build the benchmarks, and display the path to the executable
cargo bench -p wgpu-benchmark -- -h

# Run the benchmarks with perf
perf record <path_to_exe> --bench "filter"
```

## Benchmarks

#### `Renderpass Encoding`

This benchmark measures the performance of recording and submitting a render pass with a large
number of draw calls and resources, emulating an intense, more traditional graphics application.
By default it measures 10k draw calls, with 90k total resources.

Within this benchmark, both single threaded and multi-threaded recording are tested, as well as splitting
the render pass into multiple passes over multiple command buffers.
If available, it also tests a bindless approach, binding all textures at once instead of switching
the bind group for every draw call.

#### `Computepass Encoding`

This benchmark measures the performance of recording and submitting a compute pass with a large
number of dispatches and resources.
By default it measures 10k dispatch calls, with 60k total resources, emulating an unusually complex and sequential compute workload.

Within this benchmark, both single threaded and multi-threaded recording are tested, as well as splitting
the compute pass into multiple passes over multiple command buffers.
If available, it also tests a bindless approach, binding all resources at once instead of switching
the bind group for every draw call.
TODO(https://github.com/gfx-rs/wgpu/issues/5766): The bindless version uses only 1k dispatches with 6k resources since it would be too slow for a reasonable benchmarking time otherwise.

#### `Device::create_buffer`

This benchmark measures the performance of creating large buffers.

#### `Device::create_bind_group`

This benchmark measures the performance of creating large bind groups of 5 to 50,000 resources.

#### `Mesh Shader`

This benchmark measures the GPU time of mesh shaders with and without their runtime checks and zero-initialization, from timestamp queries.
The times are for draws of 8192 meshlets.

The first three scenes have meshlets of 64 vertices and 124 triangles, about 1 million triangles in all, and also a vertex shader for comparison.
On an M3, the number of triangles limits their speed, so they show what a typical user pays, and not what the checks cost in the shader:

- `culled`: all triangles are outside of the clip volume, and all meshlets read the same data.
- `culled, own data`: each meshlet reads its own data.
- `visible, own data`: the triangles are also drawn.

The others are culled too, and compute their output instead of reading it:

- `typical`: 64 vertices with 2 user-defined locations, and 124 triangles with 1.
- `many vertices`: 256 vertices with 5 user-defined locations, and 16 triangles with 1.
- `many primitives`: 64 vertices, and 256 triangles with 5 user-defined locations.

They repeat a small calculation for each vertex or primitive. If the shader is the slowest part of the draw, each step takes as long as the one before, and the differences show the full cost of the checks in time.
On an M3, that is so for `typical` and `many primitives` from 64 steps on, but not clearly for `many vertices`.

It first checks that all variants draw the same image except for rounding, unless `WGPU_MESH_BENCH_SKIP_CHECK` is set. The results are averages. To get every sample, set
`WGPU_MESH_BENCH_DIR` to an existing directory, where it writes `samples.csv` and the images.

To save time, `WGPU_MESH_BENCH_SKIP_VARIANTS` skips the variants whose names start with one of its values, which are separated by `;`.

Each process measures the variants in a different random order. It prints the seed as `WGPU_MESH_BENCH_SEED`, and setting that variable repeats the order.

#### `naga::back`, `naga::compact`, `naga::front`, and `naga::valid`

These benchmark measures the performance of naga parsing, validating, and generating shaders.
