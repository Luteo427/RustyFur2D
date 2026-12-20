# Записи 281001–282000

[По модулям](README.md) · [Предыдущий том](symbols-0281.md) · [Следующий том](symbols-0283.md)

<a id="sym-281001"></a>

## iree_hsa_signal_store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/support/signal.h, строка 288 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE void iree_hsa_signal_store(iree_hsa_signal_t signal,int64_t value,iree_amdgpu_memory_order_t memory_order)
```

AST · строки 288–307

```
291 Объявляет — iree_amd_signal_t* s = (iree_amd_signal_t*)signal.handle;
292 Если (s->kind == IREE_AMD_SIGNAL_KIND_USER)
294   Вызывает iree_amdgpu_scoped_atomic_store( (iree_amdgpu_scoped_atomic_int64_t*)&s->value, value, memory_order, iree_amdgpu_memory_scope_system)
297   Вызывает iree_hsa_signal_update_mailbox(s)
298 Иначе
302   Вызывает iree_amdgpu_scoped_atomic_store( (iree_amdgpu_scoped_atomic_uint64_t*)s->hardware_doorbell_ptr, (uint64_t)value, iree_amdgpu_memory_order_release, iree_amdgpu_memory_scope_system)
```

<a id="sym-281002"></a>

## iree_hal_amdgpu_device_query_ringbuffer_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 508 · prototype

```
iree_hal_amdgpu_trace_execution_query_id_t iree_hal_amdgpu_device_query_ringbuffer_acquire(iree_hal_amdgpu_device_query_ringbuffer_t * IREE_AMDGPU_RESTRICT ringbuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281003"></a>

## iree_hal_amdgpu_device_query_ringbuffer_acquire_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 515 · prototype

```
uint64_t iree_hal_amdgpu_device_query_ringbuffer_acquire_range(iree_hal_amdgpu_device_query_ringbuffer_t * IREE_AMDGPU_RESTRICT ringbuffer,uint16_t count)
```

Комментарий исходника

```
Acquires |count| signals from the ringbuffer and returns the base index in
the absolute ringbuffer domain. Callers must use
iree_hal_amdgpu_device_query_ringbuffer_signal to get the signal handle that
can be provided in packets.
```

<a id="sym-281004"></a>

## iree_hal_amdgpu_device_query_ringbuffer_release_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 522 · prototype

```
void iree_hal_amdgpu_device_query_ringbuffer_release_range(iree_hal_amdgpu_device_query_ringbuffer_t * IREE_AMDGPU_RESTRICT ringbuffer,uint16_t count)
```

Комментарий исходника

```
Releases the oldest acquired batch of |count| signals back to the ringbuffer.
The signals may immediately be overwritten/reused and must have no
outstanding references by either the caller or the hardware queues.
```

<a id="sym-281005"></a>

## iree_hal_amdgpu_device_query_ringbuffer_query_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 530 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE iree_hal_amdgpu_trace_execution_query_id_t iree_hal_amdgpu_device_query_ringbuffer_query_id(const iree_hal_amdgpu_device_query_ringbuffer_t * IREE_AMDGPU_RESTRICT ringbuffer,uint64_t index)
```

AST · строки 530–539

```
534 Возвращает ( iree_hal_amdgpu_trace_execution_query_id_t)(index & (IREE_AMDGPU_ARRAYSIZE( ringbuffer->signals) - 1))
```

<a id="sym-281006"></a>

## iree_hal_amdgpu_device_query_ringbuffer_signal_for_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 544 · function

```
IREE_AMDGPU_ATTRIBUTE_ALWAYS_INLINE iree_hsa_signal_t iree_hal_amdgpu_device_query_ringbuffer_signal_for_id(const iree_hal_amdgpu_device_query_ringbuffer_t * IREE_AMDGPU_RESTRICT ringbuffer,iree_hal_amdgpu_trace_execution_query_id_t query_id)
```

AST · строки 544–549

```
548 Возвращает (iree_hsa_signal_t){(uint64_t)&ringbuffer->signals[query_id]}
```

<a id="sym-281007"></a>

## iree_hal_amdgpu_device_trace_buffer_t::IREE_AMDGPU_ALIGNAS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 643 · prototype

```
iree_hal_amdgpu_device_trace_buffer_t::IREE_AMDGPU_ALIGNAS(iree_amdgpu_destructive_interference_size)
```

[Одноимённые определения макроса](macros.md#macro-695)

Комментарий исходника

```
Used by the host to indicate where it has completed reading to. The host
should atomically bump read_commit_offset when it has completed reading a
chunk from the ringbuffer. If the capacity is reached then the device may
spin until the host has caught up.
Absolute offset - must be masked with ringbuffer_mask.
```

<a id="sym-281008"></a>

## iree_hal_amdgpu_device_trace_buffer_t::IREE_AMDGPU_ALIGNAS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 649 · prototype

```
iree_hal_amdgpu_device_trace_buffer_t::IREE_AMDGPU_ALIGNAS(iree_amdgpu_destructive_interference_size)
```

[Одноимённые определения макроса](macros.md#macro-695)

Комментарий исходника

```
Exclusively used by the scheduler to mark the start of its current
reservation. This is assigned after each flush and only advanced with each
trace event recorded.
Absolute offset - must be masked with ringbuffer_mask.
```

<a id="sym-281009"></a>

## iree_hal_amdgpu_device_trace_buffer_t::IREE_AMDGPU_ALIGNAS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 655 · prototype

```
iree_hal_amdgpu_device_trace_buffer_t::IREE_AMDGPU_ALIGNAS(iree_amdgpu_destructive_interference_size)
```

[Одноимённые определения макроса](macros.md#macro-695)

Комментарий исходника

```
Used by both the host and scheduler to track the current committed write
range. Always <= the write_reserve_offset (with == indicating that there
are no pending events).
Absolute offset - must be masked with ringbuffer_mask.
```

<a id="sym-281010"></a>

## iree_hal_amdgpu_device_trace_commit_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 916 · prototype

```
bool iree_hal_amdgpu_device_trace_commit_range(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer)
```

Комментарий исходника

```
Commits the current write reservation to the ringbuffer so that the host can
begin reading it. Callers must notify the host that new data is available via
a host interrupt if this returns true.
```

<a id="sym-281011"></a>

## iree_hal_amdgpu_device_trace_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 922 · prototype

```
iree_hal_amdgpu_zone_id_t iree_hal_amdgpu_device_trace_zone_begin(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_src_loc_ptr_t src_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-281012"></a>

## iree_hal_amdgpu_device_trace_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 925 · prototype

```
void iree_hal_amdgpu_device_trace_zone_end(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281013"></a>

## iree_hal_amdgpu_device_trace_zone_append_value_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 928 · prototype

```
void iree_hal_amdgpu_device_trace_zone_append_value_i64(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281014"></a>

## iree_hal_amdgpu_device_trace_zone_append_text_literal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 931 · prototype

```
void iree_hal_amdgpu_device_trace_zone_append_text_literal(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_string_literal_ptr_t value_literal)
```

Реализация для этой записи пока не установлена.

<a id="sym-281015"></a>

## iree_hal_amdgpu_device_trace_zone_append_text_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 934 · prototype

```
void iree_hal_amdgpu_device_trace_zone_append_text_dynamic(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,const char * IREE_AMDGPU_RESTRICT value,size_t value_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-281016"></a>

## iree_hal_amdgpu_device_trace_plot_configure

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 938 · prototype

```
void iree_hal_amdgpu_device_trace_plot_configure(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_string_literal_ptr_t name_literal,iree_hal_amdgpu_trace_plot_type_t type,iree_hal_amdgpu_trace_plot_flags_t flags,iree_hal_amdgpu_trace_color_t color)
```

Реализация для этой записи пока не установлена.

<a id="sym-281017"></a>

## iree_hal_amdgpu_device_trace_plot_value_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 944 · prototype

```
void iree_hal_amdgpu_device_trace_plot_value_i64(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_string_literal_ptr_t name_literal,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281018"></a>

## iree_hal_amdgpu_device_trace_execution_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 953 · prototype

```
iree_hsa_signal_t iree_hal_amdgpu_device_trace_execution_zone_begin(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_execution_query_id_t execution_query_id,iree_hal_amdgpu_trace_src_loc_ptr_t src_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-281019"></a>

## iree_hal_amdgpu_device_trace_execution_zone_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 957 · prototype

```
iree_hsa_signal_t iree_hal_amdgpu_device_trace_execution_zone_end(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_execution_query_id_t execution_query_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-281020"></a>

## iree_hal_amdgpu_device_trace_execution_zone_notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 960 · prototype

```
void iree_hal_amdgpu_device_trace_execution_zone_notify(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_execution_query_id_t execution_query_id,iree_hal_amdgpu_trace_agent_time_range_t time_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-281021"></a>

## iree_hal_amdgpu_device_trace_execution_zone_notify_batch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 965 · prototype

```
iree_hal_amdgpu_trace_agent_time_range_t * IREE_AMDGPU_RESTRICT iree_hal_amdgpu_device_trace_execution_zone_notify_batch(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_execution_query_id_t execution_query_id_base,uint16_t execution_query_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-281022"></a>

## iree_hal_amdgpu_device_trace_execution_zone_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 975 · prototype

```
iree_hsa_signal_t iree_hal_amdgpu_device_trace_execution_zone_dispatch(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_execution_zone_type_t zone_type,uint64_t export_loc,iree_hal_amdgpu_trace_execution_query_id_t execution_query_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-281023"></a>

## iree_hal_amdgpu_device_trace_memory_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 985 · prototype

```
void iree_hal_amdgpu_device_trace_memory_alloc(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_string_literal_ptr_t name_literal,uint64_t ptr,uint64_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-281024"></a>

## iree_hal_amdgpu_device_trace_memory_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 989 · prototype

```
void iree_hal_amdgpu_device_trace_memory_free(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_string_literal_ptr_t name_literal,uint64_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-281025"></a>

## iree_hal_amdgpu_device_trace_message_literal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 998 · prototype

```
void iree_hal_amdgpu_device_trace_message_literal(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_color_t color,iree_hal_amdgpu_trace_string_literal_ptr_t value_literal)
```

Реализация для этой записи пока не установлена.

<a id="sym-281026"></a>

## iree_hal_amdgpu_device_trace_message_dynamic

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 1002 · prototype

```
void iree_hal_amdgpu_device_trace_message_dynamic(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,iree_hal_amdgpu_trace_color_t color,const char * IREE_AMDGPU_RESTRICT value,size_t value_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-281027"></a>

## iree_hal_amdgpu_device_trace_debug

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device/tracing.h, строка 1012 · prototype

```
void iree_hal_amdgpu_device_trace_debug(iree_hal_amdgpu_device_trace_buffer_t * IREE_AMDGPU_RESTRICT trace_buffer,const char * IREE_AMDGPU_RESTRICT format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-281028"></a>

## iree_hal_amdgpu_device_queue_calculate_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device_queue.h, строка 26 · prototype

```
iree_host_size_t iree_hal_amdgpu_device_queue_calculate_size(const iree_hal_amdgpu_queue_options_t * options)
```

Комментарий исходника

```
Calculates the size in bytes of the storage required for a queue
implementation based on the provided |options|.
```

<a id="sym-281029"></a>

## iree_hal_amdgpu_device_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/device_queue.h, строка 30 · prototype

```
iree_status_t iree_hal_amdgpu_device_queue_initialize(iree_hal_amdgpu_system_t * system,iree_hal_amdgpu_queue_options_t options,hsa_agent_t device_agent,iree_host_size_t device_ordinal,iree_hal_amdgpu_host_service_t * host_service,iree_arena_block_pool_t * host_block_pool,iree_hal_amdgpu_block_allocators_t * block_allocators,iree_hal_amdgpu_buffer_pool_t * buffer_pool,iree_hal_amdgpu_error_callback_t error_callback,hsa_signal_t initialization_signal,iree_allocator_t host_allocator,iree_hal_amdgpu_virtual_queue_t * out_queue)
```

Комментарий исходника

```
Initializes |out_queue| in-place based on |options|.
```

<a id="sym-281030"></a>

## iree_hal_amdgpu_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/event.h, строка 18 · prototype

```
iree_status_t iree_hal_amdgpu_event_create(iree_hal_queue_affinity_t queue_affinity,iree_hal_event_flags_t flags,iree_allocator_t host_allocator,iree_hal_event_t ** out_event)
```

Комментарий исходника

```
WIP API and may change. Mostly ignored for now.
```

<a id="sym-281031"></a>

## iree_hal_amdgpu_verify_device_isa_commonality

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable.h, строка 26 · prototype

```
iree_status_t iree_hal_amdgpu_verify_device_isa_commonality(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology)
```

Комментарий исходника

```
Returns success if all GPU agents in the topology support the same ISA.
Several places in the code assume homogeneous devices and will need to change
in heterogeneous cases where some executables can only be used on a subset of
GPUs. This wouldn't be terrible to support but devices with different
attributes are expected to be their own unique HAL devices.
```

<a id="sym-281032"></a>

## iree_hal_amdgpu_executable_format_supported

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable.h, строка 41 · prototype

```
iree_status_t iree_hal_amdgpu_executable_format_supported(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t device_agent,iree_string_view_t format,bool * out_supported,hsa_isa_t * out_isa)
```

Комментарий исходника

```
Returns whether the canonical IREE HAL executable |format| is supported by
all GPU devices in |topology|. Some devices may support multiple ISAs.

To avoid creating yet another naming scheme we directly use the ISA names
reported by HSA, e.g. `amdgcn-amd-amdhsa--gfx1100`. It's not pretty, but it
is precise for this particular HAL and lets us avoid any potential runtime
changes if LLVM<->HSA naming changes with new code object versions.

Optionally |out_isa| can be used to get the agent ISA for the given format.
Note that this will be from the first device but should match all other
devices in the topology.
```

<a id="sym-281033"></a>

## iree_hal_amdgpu_executable_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable.h, строка 61 · prototype

```
iree_status_t iree_hal_amdgpu_executable_infer_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format of the executable and calculates its total size.
If executable_data.data_length is 0 attempts to infer size from the data.
Returns the canonical format string and total size of the executable data.
The format will be the ISA name like "amdgcn-amd-amdhsa--gfx1100".
```

<a id="sym-281034"></a>

## iree_hal_amdgpu_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable.h, строка 73 · prototype

```
iree_status_t iree_hal_amdgpu_executable_create(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,const iree_hal_executable_params_t * executable_params,iree_allocator_t host_allocator,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Creates a AMDGPU executable from a binary in memory. Each executable may
contain multiple entry points and be composed of several modules presented to
the HAL as a single instance. See iree_hal_executable_params_t for more
information about the lifetime of the resources referenced within.

|libhsa| and |topology| are captured by-reference and must remain valid for
the lifetime of the cache.
```

<a id="sym-281035"></a>

## iree_hal_amdgpu_executable_lookup_kernel_args_for_host

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable.h, строка 84 · prototype

```
iree_status_t iree_hal_amdgpu_executable_lookup_kernel_args_for_host(iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_amdgpu_device_kernel_args_t ** out_kernel_args)
```

Комментарий исходника

```
Returns metadata about an exported kernel function in host memory.
The returned pointers will remain valid for the lifetime of the executable.
The returned kernel_object field is undefined in the returned args as there
is no host representation and objects are per agent. To get an agent-specific
kernel_object use iree_hal_amdgpu_executable_lookup_kernel_args_for_device.
```

<a id="sym-281036"></a>

## iree_hal_amdgpu_executable_lookup_kernel_args_for_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable.h, строка 93 · prototype

```
iree_status_t iree_hal_amdgpu_executable_lookup_kernel_args_for_device(iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,iree_host_size_t device_ordinal,const iree_hal_amdgpu_device_kernel_args_t ** out_kernel_args)
```

Комментарий исходника

```
Returns metadata about an exported kernel function in device memory.
Kernel arguments are specific to the physical device specified by
|device_ordinal| in the topology and cannot be used on any other device. The
returned pointers will remain valid for the lifetime of the executable.
```

<a id="sym-281037"></a>

## iree_hal_amdgpu_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/executable_cache.h, строка 27 · prototype

```
iree_status_t iree_hal_amdgpu_executable_cache_create(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_string_view_t identifier,iree_allocator_t host_allocator,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates a no-op executable cache that does not cache at all.
Modern HSA usage on AMD hardware is all via fully baked out ELFs and does not
perform any on-device JITing/optimization. If in the future there's something
more PTX/HSAIL-like we'd want to manage that here.

|libhsa| and |topology| are captured by-reference and must remain valid for
the lifetime of the cache.
```

<a id="sym-281038"></a>

## iree_hal_amdgpu_host_queue_calculate_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/host_queue.h, строка 26 · prototype

```
iree_host_size_t iree_hal_amdgpu_host_queue_calculate_size(const iree_hal_amdgpu_queue_options_t * options)
```

Комментарий исходника

```
Calculates the size in bytes of the storage required for a queue
implementation based on the provided |options|.
```

<a id="sym-281039"></a>

## iree_hal_amdgpu_host_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/host_queue.h, строка 30 · prototype

```
iree_status_t iree_hal_amdgpu_host_queue_initialize(iree_hal_amdgpu_system_t * system,iree_hal_amdgpu_queue_options_t options,hsa_agent_t device_agent,iree_host_size_t device_ordinal,iree_hal_amdgpu_host_service_t * host_service,iree_arena_block_pool_t * host_block_pool,iree_hal_amdgpu_block_allocators_t * block_allocators,iree_hal_amdgpu_buffer_pool_t * buffer_pool,iree_hal_amdgpu_error_callback_t error_callback,hsa_signal_t initialization_signal,iree_allocator_t host_allocator,iree_hal_amdgpu_virtual_queue_t * out_queue)
```

Комментарий исходника

```
Initializes |out_queue| in-place based on |options|.
```

<a id="sym-281040"></a>

## iree_hal_amdgpu_host_service_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/host_service.h, строка 80 · prototype

```
iree_status_t iree_hal_amdgpu_host_service_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,iree_host_size_t host_ordinal,hsa_agent_t host_agent,hsa_region_t host_fine_region,iree_host_size_t device_ordinal,iree_hal_amdgpu_error_callback_t error_callback,iree_allocator_t host_allocator,iree_hal_amdgpu_host_service_t * out_service)
```

Комментарий исходника

```
Initializes the service state and launches the worker thread.
|libhsa| must remain valid for the lifetime of the service.

The |host_ordinal| and |device_ordinal| are used for naming the service
worker thread. The worker thread will be pinned to the CPU |host_agent|
affinity and have its underlying HSA queue allocated from |host_fine_region|.

An optional |error_callback| can be provided to receive notification of the
service entering the failure state. The callback may be issued from driver
threads and must not re-enter the host service API or make any stateful HSA
calls.

TODO(benvanik): change device_ordinal to some other disambiguator if we
decide to share host workers across devices. Today it is only used for
thread/trace naming.
```

<a id="sym-281041"></a>

## iree_hal_amdgpu_host_service_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/host_service.h, строка 89 · prototype

```
void iree_hal_amdgpu_host_service_deinitialize(iree_hal_amdgpu_host_service_t * service)
```

Комментарий исходника

```
Deinitializes the service and terminates the worker thread.
```

<a id="sym-281042"></a>

## iree_hal_amdgpu_host_service_notify_completion

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/host_service.h, строка 102 · prototype

```
void iree_hal_amdgpu_host_service_notify_completion(iree_hal_amdgpu_host_async_token_t async_token,iree_status_t status)
```

Комментарий исходника

```
Notifies the service that |async_token| originated from that an asynchronous
operation has completed. May be called from any thread. Must only be called
once per asynchronous operation. The worker may be immediately deallocated
after exiting and this should almost always be a tail call. If the operation
failed a |status| can be provided and will be consumed by the call.
```

<a id="sym-281043"></a>

## iree_hal_amdgpu_logical_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/logical_device.h, строка 92 · prototype

```
iree_status_t iree_hal_amdgpu_logical_device_create(iree_string_view_t identifier,const iree_hal_amdgpu_logical_device_options_t * options,const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a AMDGPU logical HAL device with the given |options| and |topology|.

The provided |identifier| will be used by programs to distinguish the device
type from other HAL implementations. If compiling programs with the IREE
compiler this must match the value used by `IREE::HAL::TargetDevice`.

|options|, |libhsa|, and |topology| will be cloned into the device and need
not live beyond the call.

|out_logical_device| must be released by the caller (see
iree_hal_device_release).
```

<a id="sym-281044"></a>

## iree_hal_amdgpu_physical_device_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/physical_device.h, строка 98 · prototype

```
void iree_hal_amdgpu_physical_device_options_initialize(iree_hal_amdgpu_physical_device_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to its default values.
```

<a id="sym-281045"></a>

## iree_hal_amdgpu_physical_device_options_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/physical_device.h, строка 102 · prototype

```
iree_status_t iree_hal_amdgpu_physical_device_options_verify(const iree_hal_amdgpu_physical_device_options_t * options,const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t cpu_agent,hsa_agent_t gpu_agent)
```

Комментарий исходника

```
Verifies device options to ensure they meet the agent requirements.
```

<a id="sym-281046"></a>

## iree_hal_amdgpu_physical_device_calculate_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/physical_device.h, строка 149 · prototype

```
iree_host_size_t iree_hal_amdgpu_physical_device_calculate_size(const iree_hal_amdgpu_physical_device_options_t * options)
```

Комментарий исходника

```
Returns the aligned heap size in bytes required to store the physical device
data structure. Requires that the options have been verified.
```

<a id="sym-281047"></a>

## iree_hal_amdgpu_physical_device_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/physical_device.h, строка 166 · prototype

```
iree_status_t iree_hal_amdgpu_physical_device_initialize(iree_hal_amdgpu_system_t * system,const iree_hal_amdgpu_physical_device_options_t * options,iree_host_size_t host_ordinal,const iree_hal_amdgpu_host_memory_pools_t * host_memory_pools,iree_host_size_t device_ordinal,iree_hal_amdgpu_buffer_pool_t * buffer_pool,iree_hal_amdgpu_error_callback_t error_callback,hsa_signal_t initialization_signal,iree_allocator_t host_allocator,iree_hal_amdgpu_physical_device_t * out_physical_device)
```

Комментарий исходника

```
Initializes a physical device with one or more HAL queues.
Requires that the |options| have been verified.

|initialization_signal| will be incremented as asynchronous initialization
operations are enqueued and decremented as they complete. Callers must wait
for the completion signal to reach 0 prior to deinitializing the device even
if initialization fails.

NOTE: if initialization fails callers must call
iree_hal_amdgpu_physical_device_deinitialize after |initialization_signal| is
reached.

|out_physical_device| must reference at least
iree_hal_amdgpu_physical_device_calculate_size of valid host memory.
```

<a id="sym-281048"></a>

## iree_hal_amdgpu_physical_device_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/physical_device.h, строка 178 · prototype

```
void iree_hal_amdgpu_physical_device_deinitialize(iree_hal_amdgpu_physical_device_t * physical_device)
```

Комментарий исходника

```
Deinitializes a physical device and deallocates all device-specific
resources.
```

<a id="sym-281049"></a>

## iree_hal_amdgpu_physical_device_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/physical_device.h, строка 182 · prototype

```
void iree_hal_amdgpu_physical_device_trim(iree_hal_amdgpu_physical_device_t * physical_device)
```

Комментарий исходника

```
Releases any unused pooled resources.
```

<a id="sym-281050"></a>

## iree_hal_amdgpu_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/registration/driver_module.h, строка 18 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281051"></a>

## iree_hal_amdgpu_internal_semaphore_release_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 52 · function

```
iree_hal_amdgpu_internal_semaphore_release_callback_t iree_hal_amdgpu_internal_semaphore_release_callback_null(void)
```

AST · строки 52–55

```
53 Объявляет — iree_hal_amdgpu_internal_semaphore_release_callback_t callback = {NULL, NULL};
54 Возвращает callback
```

<a id="sym-281052"></a>

## iree_hal_amdgpu_internal_semaphore_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 90 · prototype

```
iree_status_t iree_hal_amdgpu_internal_semaphore_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_semaphore_options_t options,iree_hal_semaphore_flags_t flags,IREE_AMDGPU_DEVICE_PTR iree_hal_amdgpu_device_semaphore_t * device_semaphore,iree_hal_amdgpu_internal_semaphore_release_callback_t release_callback,iree_hal_amdgpu_internal_semaphore_t * out_semaphore)
```

Комментарий исходника

```
Initializes an internal semaphore in-place with a 0 ref count.
The owning pool must increment the ref count to 1 before returning the
semaphore to users.
```

<a id="sym-281053"></a>

## iree_hal_amdgpu_internal_semaphore_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 99 · prototype

```
void iree_hal_amdgpu_internal_semaphore_deinitialize(iree_hal_amdgpu_internal_semaphore_t * semaphore)
```

Комментарий исходника

```
Deinitializes an internal semaphore in-place assuming it has a 0 ref count.
```

<a id="sym-281054"></a>

## iree_hal_amdgpu_internal_semaphore_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 103 · prototype

```
bool iree_hal_amdgpu_internal_semaphore_isa(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Returns true if |semaphore| is an iree_hal_amdgpu_internal_semaphore_t.
```

<a id="sym-281055"></a>

## iree_hal_amdgpu_internal_semaphore_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 106 · prototype

```
void iree_hal_amdgpu_internal_semaphore_reset(iree_hal_amdgpu_internal_semaphore_t * semaphore,uint64_t initial_value)
```

Комментарий исходника

```
Resets |semaphore| to |initial_value| as if it had just been allocated.
```

<a id="sym-281056"></a>

## iree_hal_amdgpu_semaphore_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 124 · prototype

```
iree_status_t iree_hal_amdgpu_semaphore_handle(iree_hal_semaphore_t * semaphore,IREE_AMDGPU_DEVICE_PTR iree_hal_amdgpu_device_semaphore_t ** out_handle)
```

Комментарий исходника

```
Returns a device-side semaphore handle for the provided HAL semaphore.
Fails if there is no corresponding device-side handle (such as with a
semaphore from another HAL device). Such semaphores must be imported using
iree_hal_device_import_semaphore.
```

<a id="sym-281057"></a>

## iree_hal_amdgpu_semaphore_hsa_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 129 · prototype

```
iree_status_t iree_hal_amdgpu_semaphore_hsa_signal(iree_hal_semaphore_t * base_semaphore,hsa_signal_t * out_signal)
```

Комментарий исходника

```
Returns the HSA signal for the provided HAL semaphore.
```

<a id="sym-281058"></a>

## iree_hal_amdgpu_poll_semaphore

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 134 · prototype

```
iree_status_t iree_hal_amdgpu_poll_semaphore(iree_hal_semaphore_t * base_semaphore,uint64_t * out_current_value)
```

Комментарий исходника

```
Polls |base_semaphore| and returns its current value in |out_current_value|.
Returns ABORTED if the semaphore is in a failure state.
```

<a id="sym-281059"></a>

## iree_hal_amdgpu_poll_semaphores

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 140 · prototype

```
iree_status_t iree_hal_amdgpu_poll_semaphores(iree_hal_wait_mode_t wait_mode,const iree_hal_semaphore_list_t semaphore_list)
```

Комментарий исходника

```
Polls |semaphore_list| and returns either OK or DEADLINE_EXCEEDED if
satisfied or unsatisfied at the time the method is called.
Returns ABORTED if any semaphore is in a failure state.
```

<a id="sym-281060"></a>

## iree_hal_amdgpu_wait_semaphores

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore.h, строка 145 · prototype

```
iree_status_t iree_hal_amdgpu_wait_semaphores(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_semaphore_options_t options,iree_hal_wait_mode_t wait_mode,const iree_hal_semaphore_list_t semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Комментарий исходника

```
iree_hal_device_wait_semaphores implementation.
```

<a id="sym-281061"></a>

## iree_hal_amdgpu_semaphore_pool_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 67 · prototype

```
iree_hal_amdgpu_semaphore_pool_block_t * list_head iree_hal_amdgpu_semaphore_pool_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
A doubly-linked list of all allocated blocks.
```

<a id="sym-281062"></a>

## iree_hal_amdgpu_semaphore_pool_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 69 · prototype

```
iree_hal_amdgpu_semaphore_pool_block_t * free_head iree_hal_amdgpu_semaphore_pool_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
A singly-linked list of blocks that have one or more free semaphore.
```

<a id="sym-281063"></a>

## iree_hal_amdgpu_semaphore_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 75 · prototype

```
iree_status_t iree_hal_amdgpu_semaphore_pool_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_host_size_t block_capacity,iree_hal_amdgpu_semaphore_options_t options,iree_hal_semaphore_flags_t flags,iree_allocator_t host_allocator,hsa_amd_memory_pool_t memory_pool,iree_hal_amdgpu_semaphore_pool_t * out_semaphore_pool)
```

Комментарий исходника

```
Initializes |out_semaphore_pool| for use. Performs no allocation.
Semaphores will be usable on all CPU and GPU devices in |topology|.
The device |memory_pool| will be used for device-visible allocations.
```

<a id="sym-281064"></a>

## iree_hal_amdgpu_semaphore_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 85 · prototype

```
void iree_hal_amdgpu_semaphore_pool_deinitialize(iree_hal_amdgpu_semaphore_pool_t * semaphore_pool)
```

Комментарий исходника

```
Deinitializes |semaphore_pool| and releases underlying memory.
All semaphores created from the pool must have been released back to it.
```

<a id="sym-281065"></a>

## iree_hal_amdgpu_semaphore_pool_preallocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 89 · prototype

```
iree_status_t iree_hal_amdgpu_semaphore_pool_preallocate(iree_hal_amdgpu_semaphore_pool_t * semaphore_pool,iree_host_size_t count)
```

Комментарий исходника

```
Preallocates |count| semaphores and adds them to the pool free list.
```

<a id="sym-281066"></a>

## iree_hal_amdgpu_semaphore_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 94 · prototype

```
iree_status_t iree_hal_amdgpu_semaphore_pool_acquire(iree_hal_amdgpu_semaphore_pool_t * semaphore_pool,uint64_t initial_value,iree_hal_semaphore_flags_t flags,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Acquires a semaphore from the pool with the given |initial_value|.
|flags| must be compatible with the flags used for pool initialization.
```

<a id="sym-281067"></a>

## iree_hal_amdgpu_semaphore_pool_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/semaphore_pool.h, строка 99 · prototype

```
void iree_hal_amdgpu_semaphore_pool_trim(iree_hal_amdgpu_semaphore_pool_t * semaphore_pool)
```

Комментарий исходника

```
Trims all blocks that have no allocated semaphores.
```

<a id="sym-281068"></a>

## iree_hal_amdgpu_system_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/system.h, строка 91 · prototype

```
iree_status_t iree_hal_amdgpu_system_allocate(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_hal_amdgpu_system_options_t options,iree_allocator_t host_allocator,iree_hal_amdgpu_system_t ** out_system)
```

Комментарий исходника

```
Allocates a system in |out_system| with the given |topology|.
The provided |libhsa| and |topology| will be copied and a reference to the
HSA library will be retained for the lifetime of the system. Assumes that
|topology| has been verified as valid.
```

<a id="sym-281069"></a>

## iree_hal_amdgpu_system_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/system.h, строка 98 · prototype

```
void iree_hal_amdgpu_system_free(iree_hal_amdgpu_system_t * system)
```

Комментарий исходника

```
Frees |system| and releases any held resources.
```

<a id="sym-281070"></a>

## iree_hal_amdgpu_block_pool_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 128 · prototype

```
iree_hal_amdgpu_block_allocation_t * allocations_head iree_hal_amdgpu_block_pool_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
Linked list of allocations managed by the pool.
Newly allocated blocks are inserted at the head of the list.
```

<a id="sym-281071"></a>

## iree_hal_amdgpu_block_pool_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 131 · prototype

```
iree_hal_amdgpu_block_t * free_blocks_head iree_hal_amdgpu_block_pool_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
Linked list of free blocks in the pool.
The first block in the list is usually the last block released.
```

<a id="sym-281072"></a>

## iree_hal_amdgpu_block_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 144 · prototype

```
iree_status_t iree_hal_amdgpu_block_pool_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_block_pool_options_t options,hsa_agent_t agent,hsa_amd_memory_pool_t memory_pool,iree_allocator_t host_allocator,iree_hal_amdgpu_block_pool_t * out_block_pool)
```

Комментарий исходника

```
Initializes the block pool to allocate from the given |agent| |memory_pool|.
Each block will have the same block size and multiple blocks may be allocated
at the same time to hit the pool allocation granularity.

If an initial block capacity is provided the block pool will make its initial
growth allocation to have the given number of blocks available for use prior
to returning.

A reference to |libhsa| will be kept by the block pool in order to allocate
and free memory and must remain live.
```

<a id="sym-281073"></a>

## iree_hal_amdgpu_block_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 152 · prototype

```
void iree_hal_amdgpu_block_pool_deinitialize(iree_hal_amdgpu_block_pool_t * block_pool)
```

Комментарий исходника

```
Deinitializes the block pool and releases all resources back to the device.
Any outstanding block pointers will become invalid.
```

<a id="sym-281074"></a>

## iree_hal_amdgpu_block_pool_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 157 · prototype

```
void iree_hal_amdgpu_block_pool_trim(iree_hal_amdgpu_block_pool_t * block_pool)
```

Комментарий исходника

```
Trims the block pool by releasing all allocations that have no outstanding
blocks allocated. Does not compact allocations to reduce fragmentation.
```

<a id="sym-281075"></a>

## iree_hal_amdgpu_block_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 160 · prototype

```
iree_status_t iree_hal_amdgpu_block_pool_acquire(iree_hal_amdgpu_block_pool_t * block_pool,iree_hal_amdgpu_block_t ** out_block)
```

Комментарий исходника

```
Acquires a block from the |block_pool|, growing the pool if needed.
```

<a id="sym-281076"></a>

## iree_hal_amdgpu_block_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 166 · prototype

```
void iree_hal_amdgpu_block_pool_release(iree_hal_amdgpu_block_pool_t * block_pool,iree_hal_amdgpu_block_t * block)
```

Комментарий исходника

```
Releases a block back to the pool.
The block must have been acquired from |block_pool|.
```

<a id="sym-281077"></a>

## iree_hal_amdgpu_block_pool_release_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 171 · prototype

```
void iree_hal_amdgpu_block_pool_release_list(iree_hal_amdgpu_block_pool_t * block_pool,iree_hal_amdgpu_block_t * block_head)
```

Комментарий исходника

```
Releases a singly-linked list of blocks back to the pool.
All blocks must have been acquired from |block_pool|.
```

<a id="sym-281078"></a>

## iree_hal_amdgpu_block_arena_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 225 · prototype

```
void iree_hal_amdgpu_block_arena_initialize(iree_hal_amdgpu_block_pool_t * block_pool,iree_hal_amdgpu_block_arena_t * out_arena)
```

Комментарий исходника

```
Initializes an arena that will use |block_pool| for allocating blocks as
needed from device memory.
```

<a id="sym-281079"></a>

## iree_hal_amdgpu_block_arena_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 230 · prototype

```
void iree_hal_amdgpu_block_arena_deinitialize(iree_hal_amdgpu_block_arena_t * arena)
```

Комментарий исходника

```
Deinitializes the arena and returns allocated blocks to the parent pool.
```

<a id="sym-281080"></a>

## iree_hal_amdgpu_block_arena_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 234 · prototype

```
void iree_hal_amdgpu_block_arena_reset(iree_hal_amdgpu_block_arena_t * arena)
```

Комментарий исходника

```
Resets the entire arena and returns allocated blocks to the parent pool.
```

<a id="sym-281081"></a>

## iree_hal_amdgpu_block_arena_release_blocks

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 238 · prototype

```
iree_hal_amdgpu_block_t * iree_hal_amdgpu_block_arena_release_blocks(iree_hal_amdgpu_block_arena_t * arena)
```

Комментарий исходника

```
Releases ownership of the allocated blocks and returns them as a FIFO
doubly-linked list. The arena will be reset and ready to allocate new blocks.
```

<a id="sym-281082"></a>

## iree_hal_amdgpu_block_arena_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 244 · prototype

```
iree_status_t iree_hal_amdgpu_block_arena_allocate(iree_hal_amdgpu_block_arena_t * arena,iree_device_size_t byte_length,IREE_AMDGPU_DEVICE_PTR void ** out_ptr)
```

Комментарий исходника

```
Allocates |byte_length| contiguous bytes from the arena.
The returned bytes will have undefined contents and must be initialized by
the caller.
```

<a id="sym-281083"></a>

## iree_hal_amdgpu_block_allocator_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 312 · prototype

```
iree_hal_amdgpu_block_t * block_head iree_hal_amdgpu_block_allocator_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
Doubly linked list of blocks. Roughly sorted with blocks that have free
space near the front.
```

<a id="sym-281084"></a>

## iree_hal_amdgpu_block_allocator_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 313 · prototype

```
iree_hal_amdgpu_block_t * block_tail iree_hal_amdgpu_block_allocator_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

<a id="sym-281085"></a>

## iree_hal_amdgpu_block_allocator_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 319 · prototype

```
iree_status_t iree_hal_amdgpu_block_allocator_initialize(iree_hal_amdgpu_block_pool_t * block_pool,iree_host_size_t min_page_size,iree_hal_amdgpu_block_allocator_t * out_allocator)
```

Комментарий исходника

```
Initializes a new allocator that acquires its memory from the given
|block_pool| and with a fixed power-of-two allocation |min_page_size|.
Allocations will be padded to the granularity.
```

<a id="sym-281086"></a>

## iree_hal_amdgpu_block_allocator_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 325 · prototype

```
void iree_hal_amdgpu_block_allocator_deinitialize(iree_hal_amdgpu_block_allocator_t * allocator)
```

Комментарий исходника

```
Deinitializes the allocator and frees all blocks back to the block pool.
Requires that all outstanding allocations have been freed.
```

<a id="sym-281087"></a>

## iree_hal_amdgpu_block_allocator_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 332 · prototype

```
iree_status_t iree_hal_amdgpu_block_allocator_allocate(iree_hal_amdgpu_block_allocator_t * allocator,iree_host_size_t size,IREE_AMDGPU_DEVICE_PTR void ** out_ptr,iree_hal_amdgpu_block_token_t * out_token)
```

Комментарий исходника

```
Allocates a range of memory with iree_hal_amdgpu_max_align_t alignment.
|out_ptr| will point to the device address of the allocation (which may not
be host accessible) and |out_token| is opaque allocation-specific metadata
that must be passed to iree_hal_amdgpu_block_allocator_free.
```

<a id="sym-281088"></a>

## iree_hal_amdgpu_block_allocator_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/block_pool.h, строка 340 · prototype

```
void iree_hal_amdgpu_block_allocator_free(iree_hal_amdgpu_block_allocator_t * allocator,IREE_AMDGPU_DEVICE_PTR void * ptr,iree_hal_amdgpu_block_token_t token)
```

Комментарий исходника

```
Frees an allocated |ptr| with associated metadata |token|.
The corresponding pages will be marked as free within the parent block and
if the block has no more used pages it will be returned to the pool.
```

<a id="sym-281089"></a>

## iree_hal_amdgpu_device_library_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/device_library.h, строка 39 · prototype

```
iree_status_t iree_hal_amdgpu_device_library_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,const iree_hal_amdgpu_topology_t * topology,iree_allocator_t host_allocator,iree_hal_amdgpu_device_library_t * out_library)
```

Комментарий исходника

```
Initializes |out_library| by loading the builtin device library for all of
the GPU devices in the provided topology.

|libhsa| is captured by-reference and must remain valid for the lifetime of
the cache.
```

<a id="sym-281090"></a>

## iree_hal_amdgpu_device_library_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/device_library.h, строка 45 · prototype

```
void iree_hal_amdgpu_device_library_deinitialize(iree_hal_amdgpu_device_library_t * library)
```

Комментарий исходника

```
Deinitializes |library| and releases underlying executable resources.
```

<a id="sym-281091"></a>

## iree_hal_amdgpu_device_library_populate_agent_code_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/device_library.h, строка 64 · prototype

```
iree_status_t iree_hal_amdgpu_device_library_populate_agent_code_range(const iree_hal_amdgpu_device_library_t * library,hsa_agent_t device_agent,iree_hal_amdgpu_code_range_t * out_range)
```

Комментарий исходника

```
Populates the host and device code |out_base| and |out_size| with the
information based on |device_agent|. Each device agent will have its own copy
of the code object and different virtual address ranges but _should_ share
the same host ranges.
```

<a id="sym-281092"></a>

## iree_hal_amdgpu_device_library_populate_agent_kernels

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/device_library.h, строка 72 · prototype

```
iree_status_t iree_hal_amdgpu_device_library_populate_agent_kernels(const iree_hal_amdgpu_device_library_t * library,hsa_agent_t device_agent,iree_hal_amdgpu_device_kernels_t * out_kernels)
```

Комментарий исходника

```
Populates |out_kernels| with the information based on |device_agent|.
Each device agent will have its own unique kernel object pointers. Most other
information should be consistent across all other devices as they must be
homogeneous within the same HAL device context.
```

<a id="sym-281093"></a>

## iree_hal_amdgpu_error_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/error_callback.h, строка 41 · function

```
iree_hal_amdgpu_error_callback_t iree_hal_amdgpu_error_callback_null(void)
```

AST · строки 41–47

```
42 Объявляет — iree_hal_amdgpu_error_callback_t callback = { /*.fn=*/NULL, /*.user_data=*/NULL, };
46 Возвращает callback
```

<a id="sym-281094"></a>

## iree_hal_amdgpu_system_info_query

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/info.h, строка 38 · prototype

```
iree_status_t iree_hal_amdgpu_system_info_query(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_system_info_t * out_info)
```

Комментарий исходника

```
Queries system information and verifies that the minimum required
capabilities and versions are available. If this fails it's unlikely that the
HAL will work and it should be called early on startup.
```

<a id="sym-281095"></a>

## iree_hal_amdgpu_kfd_open

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/kfd.h, строка 28 · prototype

```
iree_status_t iree_hal_amdgpu_kfd_open(int * out_fd)
```

Комментарий исходника

```
Tries to open /dev/kfd for read/write access.
It should be exceptionally rare that this fails: if HSA has already been
initialized successfully the only expected failure condition would be file
handle exhaustion.
```

<a id="sym-281096"></a>

## iree_hal_amdgpu_kfd_close

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/kfd.h, строка 31 · prototype

```
void iree_hal_amdgpu_kfd_close(int fd)
```

Комментарий исходника

```
Closes an open /dev/kfd handle.
```

<a id="sym-281097"></a>

## iree_hal_amdgpu_ioctl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/kfd.h, строка 34 · prototype

```
int iree_hal_amdgpu_ioctl(int fd,unsigned long request,void * arg)
```

Комментарий исходника

```
Interrupt-tolerant ioctl.
```

<a id="sym-281098"></a>

## iree_hal_amdgpu_kfd_get_clock_counters

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/kfd.h, строка 52 · prototype

```
iree_status_t iree_hal_amdgpu_kfd_get_clock_counters(int fd,uint32_t gpu_uid,iree_hal_amdgpu_clock_counters_t * out_counters)
```

Комментарий исходника

```
Equivalent to `hsaKmtGetClockCounters` in the ROCR KMT.
|fd| must be an open /dev/kfd file handle.
|gpu_uid| must be the HSA_AMD_AGENT_INFO_DRIVER_UID of the node to query.
```

<a id="sym-281099"></a>

## iree_hal_amdgpu_libhsa_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/libhsa.h, строка 143 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_libhsa_initialize(iree_hal_amdgpu_libhsa_flags_t flags,iree_string_view_list_t search_paths,iree_allocator_t host_allocator,iree_hal_amdgpu_libhsa_t * out_libhsa)
```

Комментарий исходника

```
Initializes |out_libhsa| in-place with dynamically loaded HSA symbols.
iree_hal_amdgpu_libhsa_deinitialize must be used to release the library
resources. The populated structure is immutable once initialized but if
copied the iree_hal_amdgpu_libhsa_copy API must be used (no memcpy!).

|search_paths| will override the default library search paths and look for
the canonical library file under each before falling back to the defaults.
The `IREE_HAL_AMDGPU_LIBHSA_PATH` environment variable can also be set and
will be checked after the explicitly provided search paths.
```

<a id="sym-281100"></a>

## iree_hal_amdgpu_libhsa_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/libhsa.h, строка 150 · prototype

```
IREE_API_EXPORT void iree_hal_amdgpu_libhsa_deinitialize(iree_hal_amdgpu_libhsa_t * libhsa)
```

Комментарий исходника

```
Deinitializes |libhsa| by unloading the backing library. All function
pointers will be invalidated, though be warned they may still be loaded and
may appear to work (we can't reach out to clear cached pointers).
```

<a id="sym-281101"></a>

## iree_hal_amdgpu_libhsa_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/libhsa.h, строка 156 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_libhsa_copy(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_libhsa_t * out_libhsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-281102"></a>

## iree_hal_amdgpu_libhsa_append_path_to_builder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/libhsa.h, строка 161 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_libhsa_append_path_to_builder(const iree_hal_amdgpu_libhsa_t * libhsa,iree_string_builder_t * builder)
```

Комментарий исходника

```
Appends the absolute path of the shared library or DLL providing the dynamic
symbols.
```

<a id="sym-281103"></a>

## iree_status_from_hsa_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/libhsa.h, строка 166 · prototype

```
IREE_API_EXPORT iree_status_t iree_status_from_hsa_status(const char * file,const uint32_t line,hsa_status_t hsa_status,const char * symbol,const char * message)
```

Комментарий исходника

```
Returns an IREE status with the given |hsa_status| message formatted with
textual information. |message| is optional.
```

<a id="sym-281104"></a>

## iree_hal_amdgpu_topology_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 62 · prototype

```
IREE_API_EXPORT void iree_hal_amdgpu_topology_initialize(iree_hal_amdgpu_topology_t * out_topology)
```

Комментарий исходника

```
Initializes an empty topology in |out_topology|.
iree_hal_amdgpu_topology_deinitialize must be called to clean up.
```

<a id="sym-281105"></a>

## iree_hal_amdgpu_topology_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 66 · prototype

```
IREE_API_EXPORT void iree_hal_amdgpu_topology_deinitialize(iree_hal_amdgpu_topology_t * topology)
```

Комментарий исходника

```
Deinitializes |topology|.
```

<a id="sym-281106"></a>

## iree_hal_amdgpu_topology_insert_cpu_agent

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 72 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_insert_cpu_agent(iree_hal_amdgpu_topology_t * topology,const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t cpu_agent,iree_host_size_t * out_index)
```

Комментарий исходника

```
Adds a CPU agent to the topology.
Ignored if the agent has already been added.
Returns the index of the newly inserted or existing agent in |out_index|.
```

<a id="sym-281107"></a>

## iree_hal_amdgpu_topology_insert_gpu_agent

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 80 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_insert_gpu_agent(iree_hal_amdgpu_topology_t * topology,const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t gpu_agent,hsa_agent_t cpu_agent)
```

Комментарий исходника

```
Adds a GPU agent to the topology using the given CPU agent as its host.
Ignored if the GPU agent has already been added. Adds the given CPU agent
only if the GPU agent was added.
```

<a id="sym-281108"></a>

## iree_hal_amdgpu_topology_insert_gpu_agent_with_nearest_cpu_agent

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 90 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_insert_gpu_agent_with_nearest_cpu_agent(iree_hal_amdgpu_topology_t * topology,const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t gpu_agent)
```

Реализация для этой записи пока не установлена.

<a id="sym-281109"></a>

## iree_hal_amdgpu_topology_query_agent_compatibility

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 100 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_query_agent_compatibility(iree_hal_amdgpu_topology_t * topology,const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t agent,bool * out_is_compatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-281110"></a>

## iree_hal_amdgpu_topology_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 114 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_verify(const iree_hal_amdgpu_topology_t * topology,const iree_hal_amdgpu_libhsa_t * libhsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-281111"></a>

## iree_hal_amdgpu_topology_initialize_with_defaults

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 131 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_initialize_with_defaults(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_topology_t * out_topology)
```

Комментарий исходника

```
Initializes |out_topology| with the defaults as specified by either the HSA
API or environment variables (`ROCR_VISIBLE_DEVICES`).

`ROCR_VISIBLE_DEVICES` is documented here:
https://rocm.docs.amd.com/en/latest/conceptual/gpu-isolation.html

Example:
$ export ROCR_VISIBLE_DEVICES="0,GPU-DEADBEEFDEADBEEF"

iree_hal_amdgpu_topology_deinitialize must be called to clean up.
```

<a id="sym-281112"></a>

## iree_hal_amdgpu_topology_initialize_from_path

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 149 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_initialize_from_path(const iree_hal_amdgpu_libhsa_t * libhsa,iree_string_view_t path,iree_hal_amdgpu_topology_t * out_topology)
```

Комментарий исходника

```
Initializes |out_topology| with a set of devices as specified in the provided
|path|.

The path may contain one or more comma separated device identifiers in
various forms. An empty or wildcard (`*`) path will initialize with defaults.
Supported identifiers are `GPU-0e12865a3bf5b7ab`-style IDs (matching
`HSA_AMD_AGENT_INFO_UUID`) or GPU ordinals (`1` being the second GPU found in
the agent list) as with `ROCR_VISIBLE_DEVICES`.

Note that system-level variables like `ROCR_VISIBLE_DEVICES` will still
have an effect and the list of available devices and their ordinals is
derived from that.

iree_hal_amdgpu_topology_deinitialize must be called to clean up.
```

<a id="sym-281113"></a>

## iree_hal_amdgpu_topology_initialize_from_gpu_agent_mask

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/topology.h, строка 168 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_amdgpu_topology_initialize_from_gpu_agent_mask(const iree_hal_amdgpu_libhsa_t * libhsa,uint64_t gpu_agent_mask,iree_hal_amdgpu_topology_t * out_topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-281114"></a>

## iree_hal_amdgpu_find_global_memory_pool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/vmem.h, строка 42 · prototype

```
iree_status_t iree_hal_amdgpu_find_global_memory_pool(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t agent,hsa_amd_memory_pool_global_flag_t match_flags,hsa_amd_memory_pool_t * out_pool)
```

Комментарий исходника

```
Finds a global memory pool on the |agent| matching any of the specified
global flags.
```

<a id="sym-281115"></a>

## iree_hal_amdgpu_find_coarse_global_memory_pool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/vmem.h, строка 50 · prototype

```
iree_status_t iree_hal_amdgpu_find_coarse_global_memory_pool(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t agent,hsa_amd_memory_pool_t * out_pool)
```

Комментарий исходника

```
Finds a coarse-grained memory pool on the |agent|.
The returned pool will support allocations and be
HSA_AMD_MEMORY_POOL_GLOBAL_FLAG_COARSE_GRAINED.
```

<a id="sym-281116"></a>

## iree_hal_amdgpu_find_fine_global_memory_pool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/vmem.h, строка 58 · prototype

```
iree_status_t iree_hal_amdgpu_find_fine_global_memory_pool(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t agent,hsa_amd_memory_pool_t * out_pool)
```

Комментарий исходника

```
Finds a fine-grained memory pool on the |agent|.
The returned pool will support allocations and be either
HSA_AMD_MEMORY_POOL_GLOBAL_FLAG_FINE_GRAINED or
HSA_AMD_MEMORY_POOL_GLOBAL_FLAG_EXTENDED_SCOPE_FINE_GRAINED.
```

<a id="sym-281117"></a>

## iree_hal_amdgpu_vmem_ringbuffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/vmem.h, строка 106 · prototype

```
iree_status_t iree_hal_amdgpu_vmem_ringbuffer_initialize(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t local_agent,hsa_amd_memory_pool_t memory_pool,iree_device_size_t min_capacity,iree_host_size_t access_desc_count,const hsa_amd_memory_access_desc_t * access_descs,iree_hal_amdgpu_vmem_ringbuffer_t * out_ringbuffer)
```

Комментарий исходника

```
Initializes a ringbuffer by allocating the physical and virtual memory of at
least the requested |min_capacity| with at least 64 byte alignment.
|access_descs| will be used to setup accessibility.
```

<a id="sym-281118"></a>

## iree_hal_amdgpu_vmem_ringbuffer_initialize_with_topology

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/vmem.h, строка 117 · prototype

```
iree_status_t iree_hal_amdgpu_vmem_ringbuffer_initialize_with_topology(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t local_agent,hsa_amd_memory_pool_t memory_pool,iree_device_size_t min_capacity,const iree_hal_amdgpu_topology_t * topology,iree_hal_amdgpu_vmem_access_mode_t access_mode,iree_hal_amdgpu_vmem_ringbuffer_t * out_ringbuffer)
```

Комментарий исходника

```
Initializes a ringbuffer by allocating the physical and virtual memory of at
least the requested power-of-two |min_capacity| with at least
least 64 byte alignment. |topology| and |access_mode| will be used to setup
accessibility.
```

<a id="sym-281119"></a>

## iree_hal_amdgpu_vmem_ringbuffer_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/util/vmem.h, строка 125 · prototype

```
void iree_hal_amdgpu_vmem_ringbuffer_deinitialize(const iree_hal_amdgpu_libhsa_t * libhsa,iree_hal_amdgpu_vmem_ringbuffer_t * ringbuffer)
```

Комментарий исходника

```
Deinitializes a ringbuffer and frees all physical and virtual allocations.
```

<a id="sym-281120"></a>

## iree_hal_amdgpu_queue_infer_placement

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 48 · prototype

```
iree_status_t iree_hal_amdgpu_queue_infer_placement(const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t cpu_agent,hsa_agent_t gpu_agent,iree_hal_amdgpu_queue_placement_t * out_placement)
```

Комментарий исходника

```
Returns in |out_placement| the optimal location for queue execution based on
the agent capabilities.
```

<a id="sym-281121"></a>

## iree_hal_amdgpu_queue_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 104 · prototype

```
void iree_hal_amdgpu_queue_options_initialize(iree_hal_amdgpu_queue_options_t * out_options)
```

Комментарий исходника

```
Initializes default queue options.
```

<a id="sym-281122"></a>

## iree_hal_amdgpu_queue_options_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 108 · prototype

```
iree_status_t iree_hal_amdgpu_queue_options_verify(const iree_hal_amdgpu_queue_options_t * options,const iree_hal_amdgpu_libhsa_t * libhsa,hsa_agent_t cpu_agent,hsa_agent_t gpu_agent)
```

Комментарий исходника

```
Verifies queue options to ensure they meet the agent requirements.
```

<a id="sym-281123"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 139 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * alloca)
```

Реализация для этой записи пока не установлена.

<a id="sym-281124"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 147 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * dealloca)
```

Реализация для этой записи пока не установлена.

<a id="sym-281125"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 153 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * fill)
```

Реализация для этой записи пока не установлена.

<a id="sym-281126"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 161 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * update)
```

Реализация для этой записи пока не установлена.

<a id="sym-281127"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 169 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-281128"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 180 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * read)
```

Комментарий исходника

```
NULL if not implemented and emulation should be used.
TODO(benvanik): when all queue implementations support native I/O we should
drop the emulation (it's bad).
```

<a id="sym-281129"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 191 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * write)
```

Комментарий исходника

```
NULL if not implemented and emulation should be used.
TODO(benvanik): when all queue implementations support native I/O we should
drop the emulation (it's bad).
```

<a id="sym-281130"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 199 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * execute)
```

Реализация для этой записи пока не установлена.

<a id="sym-281131"></a>

## iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/amdgpu/virtual_queue.h, строка 207 · prototype

```
iree_hal_amdgpu_virtual_queue_vtable_t::iree_status_t(IREE_API_PTR * flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-281132"></a>

## iree_hal_cuda_device_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/api.h, строка 98 · prototype

```
IREE_API_EXPORT void iree_hal_cuda_device_params_initialize(iree_hal_cuda_device_params_t * out_params)
```

Комментарий исходника

```
Initializes |out_params| to default values.
```

<a id="sym-281133"></a>

## iree_hal_cuda_driver_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/api.h, строка 113 · prototype

```
IREE_API_EXPORT void iree_hal_cuda_driver_options_initialize(iree_hal_cuda_driver_options_t * out_options)
```

Комментарий исходника

```
Initializes the given |out_options| with default driver creation options.
```

<a id="sym-281134"></a>

## iree_hal_cuda_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/api.h, строка 120 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_cuda_driver_create(iree_string_view_t identifier,const iree_hal_cuda_driver_options_t * options,const iree_hal_cuda_device_params_t * default_params,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a CUDA HAL driver with the given |options|, from which CUDA devices
can be enumerated and created with specific parameters.

|out_driver| must be released by the caller (see iree_hal_driver_release).
```

<a id="sym-281135"></a>

## iree_hal_cuda_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_allocator.h, строка 24 · prototype

```
iree_status_t iree_hal_cuda_allocator_create(iree_hal_device_t * parent_device,const iree_hal_cuda_dynamic_symbols_t * cuda_symbols,CUdevice device,CUstream stream,iree_hal_cuda_memory_pools_t * pools,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a CUDA memory allocator.
|device| and |stream| will be used for management operations.
|pools| provides memory pools that may be shared across multiple allocators
and the pointer must remain valid for the lifetime of the allocator. Pools
may not be supported on all devices and can be NULL.
```

<a id="sym-281136"></a>

## iree_hal_cuda_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_buffer.h, строка 36 · prototype

```
iree_status_t iree_hal_cuda_buffer_wrap(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_cuda_buffer_type_t buffer_type,CUdeviceptr device_ptr,void * host_ptr,iree_hal_buffer_release_callback_t release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps a CUDA allocation in an iree_hal_buffer_t.
```

<a id="sym-281137"></a>

## iree_hal_cuda_buffer_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_buffer.h, строка 46 · prototype

```
iree_hal_cuda_buffer_type_t iree_hal_cuda_buffer_type(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the underlying CUDA buffer type of the given |buffer|.
```

<a id="sym-281138"></a>

## iree_hal_cuda_buffer_device_pointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_buffer.h, строка 53 · prototype

```
CUdeviceptr iree_hal_cuda_buffer_device_pointer(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the CUDA base device pointer for the given |buffer|.

Note that this is the entire allocated_buffer and must be offset by the
buffer byte_offset and byte_length when used.
```

<a id="sym-281139"></a>

## iree_hal_cuda_buffer_host_pointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_buffer.h, строка 57 · prototype

```
void * iree_hal_cuda_buffer_host_pointer(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the CUDA host pointer for the given |buffer|, if available.
```

<a id="sym-281140"></a>

## iree_hal_cuda_buffer_drop_release_callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_buffer.h, строка 63 · prototype

```
void iree_hal_cuda_buffer_drop_release_callback(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Drops the release callback so that when the buffer is destroyed no callback
will be made. This is not thread safe but all callers are expected to be
holding an allocation and the earliest the buffer could be destroyed is after
this call returns and the caller has released its reference.
```

<a id="sym-281141"></a>

## iree_hal_cuda_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_device.h, строка 21 · prototype

```
iree_status_t iree_hal_cuda_device_create(iree_hal_driver_t * driver,iree_string_view_t identifier,const iree_hal_cuda_device_params_t * params,const iree_hal_cuda_dynamic_symbols_t * symbols,const iree_hal_cuda_nccl_dynamic_symbols_t * nccl_symbols,CUdevice device,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device that owns and manages its own CUcontext.
```

<a id="sym-281142"></a>

## iree_hal_cuda_device_create_stream_command_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_device.h, строка 30 · prototype

```
iree_status_t iree_hal_cuda_device_create_stream_command_buffer(iree_hal_device_t * base_device,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_host_size_t binding_capacity,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a CUDA stream-backed command buffer using resources from the the
given |base_device|.
```

<a id="sym-281143"></a>

## iree_hal_cuda_device_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_device.h, строка 41 · prototype

```
CUcontext iree_hal_cuda_device_context(iree_hal_device_t * device)
```

Комментарий исходника

```
Returns the CUDA context bound to the given |device| if it is a CUDA device
and otherwise returns NULL.

WARNING: this API is unsafe and unstable. HAL devices may have any number of
contexts and the context may be in use on other threads.
```

<a id="sym-281144"></a>

## iree_hal_cuda_device_dynamic_symbols

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_device.h, строка 51 · prototype

```
const iree_hal_cuda_dynamic_symbols_t * iree_hal_cuda_device_dynamic_symbols(iree_hal_device_t * device)
```

Комментарий исходника

```
Returns the dynamic symbol table from the |device| if it is a CUDA device
and otherwise returns NULL.

WARNING: the symbols are only valid for as long as the device is. Hosting
libraries and applications should prefer to either link against CUDA
themselves or maintain their own dynamic linking support: the IREE runtime
only provides the symbols required by the HAL driver and not the entirety of
the API.
```

<a id="sym-281145"></a>

## iree_hal_cuda_dynamic_symbols_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_dynamic_symbols.h, строка 38 · prototype

```
iree_status_t iree_hal_cuda_dynamic_symbols_initialize(iree_allocator_t host_allocator,iree_hal_cuda_dynamic_symbols_t * out_syms)
```

Комментарий исходника

```
Initializes |out_syms| in-place with dynamically loaded CUDA symbols.
iree_hal_cuda_dynamic_symbols_deinitialize must be used to release the
library resources.
```

<a id="sym-281146"></a>

## iree_hal_cuda_dynamic_symbols_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_dynamic_symbols.h, строка 44 · prototype

```
void iree_hal_cuda_dynamic_symbols_deinitialize(iree_hal_cuda_dynamic_symbols_t * syms)
```

Комментарий исходника

```
Deinitializes |syms| by unloading the backing library. All function pointers
will be invalidated. They _may_ still work if there are other reasons the
library remains loaded so be careful.
```

<a id="sym-281147"></a>

## iree_hal_cuda_result_to_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/cuda_status_util.h, строка 60 · prototype

```
iree_status_t iree_hal_cuda_result_to_status(const iree_hal_cuda_dynamic_symbols_t * syms,CUresult result,const char * file,uint32_t line)
```

Комментарий исходника

```
Converts a CUresult to an iree_status_t object.
```

<a id="sym-281148"></a>

## iree_hal_cuda_event_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 31 · prototype

```
CUevent iree_hal_cuda_event_handle(const iree_hal_cuda_event_t * event)
```

Комментарий исходника

```
Returns the underlying CUevent handle behind |event|.
```

<a id="sym-281149"></a>

## iree_hal_cuda_event_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 34 · prototype

```
void iree_hal_cuda_event_retain(iree_hal_cuda_event_t * event)
```

Комментарий исходника

```
Retains the given |event| by increasing its reference count.
```

<a id="sym-281150"></a>

## iree_hal_cuda_event_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 39 · prototype

```
void iree_hal_cuda_event_release(iree_hal_cuda_event_t * event)
```

Комментарий исходника

```
Releases the given |event| by decreasing its reference count.

|event| will be returned to its owning pool when the reference count is 0.
```

<a id="sym-281151"></a>

## iree_hal_cuda_event_pool_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 54 · prototype

```
iree_status_t iree_hal_cuda_event_pool_allocate(const iree_hal_cuda_dynamic_symbols_t * symbols,iree_host_size_t available_capacity,iree_allocator_t host_allocator,iree_hal_cuda_event_pool_t ** out_event_pool)
```

Комментарий исходника

```
Allocates a new event pool with up to |available_capacity| events.

Extra events requested beyond the capability are directly created and
destroyed without pooling.
```

<a id="sym-281152"></a>

## iree_hal_cuda_event_pool_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 60 · prototype

```
void iree_hal_cuda_event_pool_retain(iree_hal_cuda_event_pool_t * event_pool)
```

Комментарий исходника

```
Retains the given |event_pool| by increasing its reference count.
```

<a id="sym-281153"></a>

## iree_hal_cuda_event_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 65 · prototype

```
void iree_hal_cuda_event_pool_release(iree_hal_cuda_event_pool_t * event_pool)
```

Комментарий исходника

```
Releases the given |event_pool| by decreasing its reference count.

Once the |event_pool|'s reference count becomes zero, it will be freed.
```

<a id="sym-281154"></a>

## iree_hal_cuda_event_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_pool.h, строка 72 · prototype

```
iree_status_t iree_hal_cuda_event_pool_acquire(iree_hal_cuda_event_pool_t * event_pool,iree_host_size_t event_count,iree_hal_cuda_event_t ** out_events)
```

Комментарий исходника

```
Acquires one or more events from the event pool.

Each returned event have an initial reference count of 1. The returned
CUevent objects may retain captured states of some queues from previous
uses; callers should record again to overwrite.
```

<a id="sym-281155"></a>

## iree_hal_cuda_event_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_semaphore.h, строка 32 · prototype

```
iree_status_t iree_hal_cuda_event_semaphore_create(uint64_t initial_value,const iree_hal_cuda_dynamic_symbols_t * symbols,iree_hal_cuda_timepoint_pool_t * timepoint_pool,iree_hal_deferred_work_queue_t * work_queue,iree_allocator_t host_allocator,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates an IREE HAL semaphore with the given |initial_value|.

The HAL semaphore are backed by iree_event_t or CUevent objects for different
timepoints along the timeline under the hood. Those timepoints will be
allocated from the |timepoint_pool|.

This semaphore is meant to be used together with a pending queue actions; it
may advance the given |work_queue| if new values are signaled.

Thread-safe; multiple threads may signal/wait values on the same semaphore.
```

<a id="sym-281156"></a>

## iree_hal_cuda_event_semaphore_acquire_timepoint_device_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_semaphore.h, строка 41 · prototype

```
iree_status_t iree_hal_cuda_event_semaphore_acquire_timepoint_device_signal(iree_hal_semaphore_t * base_semaphore,uint64_t to_value,CUevent * out_event)
```

Комментарий исходника

```
Acquires a timepoint to signal the timeline to the given |to_value| from the
device. The underlying CUDA event is written into |out_event| for interacting
with CUDA APIs.
```

<a id="sym-281157"></a>

## iree_hal_cuda_semaphore_acquire_event_host_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_semaphore.h, строка 50 · prototype

```
bool iree_hal_cuda_semaphore_acquire_event_host_wait(iree_hal_semaphore_t * base_semaphore,uint64_t min_value,iree_hal_cuda_event_t ** out_event)
```

Комментарий исходника

```
Acquires an iree_hal_cuda_event_t object to wait on the host for the
timeline to reach at least the given |min_value| on the device.
Returns true and writes to |out_event| if we can find such an event;
returns false otherwise.
The caller should release the |out_event| once done.
```

<a id="sym-281158"></a>

## iree_hal_cuda_semaphore_multi_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/event_semaphore.h, строка 56 · prototype

```
iree_status_t iree_hal_cuda_semaphore_multi_wait(const iree_hal_semaphore_list_t semaphore_list,iree_hal_wait_mode_t wait_mode,iree_timeout_t timeout,iree_hal_wait_flags_t flags,iree_arena_block_pool_t * block_pool)
```

Комментарий исходника

```
Performs a multi-wait on one or more semaphores. Returns
IREE_STATUS_DEADLINE_EXCEEDED if the wait does not complete before |timeout|.
```

<a id="sym-281159"></a>

## iree_hal_cuda_graph_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/graph_command_buffer.h, строка 28 · prototype

```
iree_status_t iree_hal_cuda_graph_command_buffer_create(iree_hal_allocator_t * device_allocator,const iree_hal_cuda_dynamic_symbols_t * cuda_symbols,iree_hal_stream_tracing_context_t * tracing_context,CUcontext context,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a command buffer that records into a CUDA graph.

|block_pool| will be used by the graph command buffer to retain copies of
input data until reset. It must remain live for the lifetime of the command
buffers that use it.
```

<a id="sym-281160"></a>

## iree_hal_cuda_graph_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/graph_command_buffer.h, строка 39 · prototype

```
bool iree_hal_cuda_graph_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a CUDA graph-based command buffer.
```

<a id="sym-281161"></a>

## iree_hal_cuda_graph_command_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/graph_command_buffer.h, строка 43 · prototype

```
CUgraphExec iree_hal_cuda_graph_command_buffer_handle(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns the native CUDA graph associated to the command buffer.
```

<a id="sym-281162"></a>

## iree_hal_cuda_graph_tracing_notify_submitted_commands

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/graph_command_buffer.h, строка 48 · prototype

```
void iree_hal_cuda_graph_tracing_notify_submitted_commands(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
This is to be called after the given |command_buffer| has been submitted
in order to notify the tracing system that there are events to collect.
```

<a id="sym-281163"></a>

## iree_hal_cuda_memory_pools_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/memory_pools.h, строка 41 · prototype

```
iree_status_t iree_hal_cuda_memory_pools_initialize(iree_hal_device_t * parent_device,const iree_hal_cuda_dynamic_symbols_t * cuda_symbols,CUdevice cu_device,const iree_hal_cuda_memory_pooling_params_t * pooling_params,iree_allocator_t host_allocator,iree_hal_cuda_memory_pools_t * IREE_RESTRICT out_pools)
```

Комментарий исходника

```
Initializes |out_pools| by configuring new CUDA memory pools.
```

<a id="sym-281164"></a>

## iree_hal_cuda_memory_pools_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/memory_pools.h, строка 49 · prototype

```
void iree_hal_cuda_memory_pools_deinitialize(iree_hal_cuda_memory_pools_t * pools)
```

Комментарий исходника

```
Deinitializes the |pools| and releases the underlying CUDA resources.
```

<a id="sym-281165"></a>

## iree_hal_cuda_memory_pools_merge_statistics

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/memory_pools.h, строка 53 · prototype

```
void iree_hal_cuda_memory_pools_merge_statistics(iree_hal_cuda_memory_pools_t * pools,iree_hal_allocator_statistics_t * statistics)
```

Комментарий исходника

```
Merges statistics information from |pools| into |statistics|.
```

<a id="sym-281166"></a>

## iree_hal_cuda_memory_pools_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/memory_pools.h, строка 58 · prototype

```
iree_status_t iree_hal_cuda_memory_pools_trim(iree_hal_cuda_memory_pools_t * pools,const iree_hal_cuda_memory_pooling_params_t * pooling_params)
```

Комментарий исходника

```
Trims all memory pools by releasing resources back to the system.
```

<a id="sym-281167"></a>

## iree_hal_cuda_memory_pools_alloca

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/memory_pools.h, строка 64 · prototype

```
iree_status_t iree_hal_cuda_memory_pools_alloca(iree_hal_cuda_memory_pools_t * pools,CUstream stream,iree_hal_allocator_pool_t pool,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_hal_alloca_flags_t flags,iree_hal_buffer_t ** IREE_RESTRICT out_buffer)
```

Комментарий исходника

```
Asynchronously allocates a buffer from an appropriate pool.
The allocation will be stream-ordered on |stream|.
```

<a id="sym-281168"></a>

## iree_hal_cuda_memory_pools_dealloca

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/memory_pools.h, строка 72 · prototype

```
iree_status_t iree_hal_cuda_memory_pools_dealloca(iree_hal_cuda_memory_pools_t * pools,CUstream stream,iree_hal_buffer_t * buffer,iree_hal_dealloca_flags_t flags)
```

Комментарий исходника

```
Asynchronously deallocates a buffer from its pool.
The deallocation will be stream-ordered on |stream|.
```

<a id="sym-281169"></a>

## iree_hal_cuda_native_executable_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/native_executable.h, строка 51 · prototype

```
iree_status_t iree_hal_cuda_native_executable_infer_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format of the executable and calculates its total size.
If executable_data.data_length is 0 attempts to infer size from the data.
Returns the canonical format string and total size of the executable data.
```

<a id="sym-281170"></a>

## iree_hal_cuda_native_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/native_executable.h, строка 58 · prototype

```
iree_status_t iree_hal_cuda_native_executable_create(const iree_hal_cuda_dynamic_symbols_t * symbols,CUdevice device,const iree_hal_executable_params_t * executable_params,iree_allocator_t host_allocator,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Creates an IREE executable from a CUDA PTX module. The module may contain
several kernels that can be extracted along with the associated block size.
```

<a id="sym-281171"></a>

## iree_hal_cuda_native_executable_lookup_kernel_params

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/native_executable.h, строка 65 · prototype

```
iree_status_t iree_hal_cuda_native_executable_lookup_kernel_params(iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_cuda_kernel_params_t ** out_params)
```

Комментарий исходника

```
Returns the kernel launch information for the given |entry_point| in the
|executable|.
```

<a id="sym-281172"></a>

## iree_hal_cuda_nccl_id_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_channel.h, строка 23 · function

```
bool iree_hal_cuda_nccl_id_is_empty(const iree_hal_cuda_nccl_id_t * id)
```

AST · строки 23–29

```
25 Цикл — for (iree_host_size_t i = 0; i < IREE_ARRAYSIZE(id->data); ++i)
26   Если (id->data[i] != 0)
26     Возвращает false
28 Возвращает true
```

<a id="sym-281173"></a>

## iree_hal_cuda_nccl_get_unique_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_channel.h, строка 33 · prototype

```
iree_status_t iree_hal_cuda_nccl_get_unique_id(const iree_hal_cuda_nccl_dynamic_symbols_t * symbols,iree_hal_cuda_nccl_id_t * out_id)
```

Комментарий исходника

```
Gets a unique ID to bootstrap a new communicator. It calls ncclGetUniqueId
under the hood.
```

<a id="sym-281174"></a>

## iree_hal_cuda_nccl_channel_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_channel.h, строка 39 · prototype

```
iree_status_t iree_hal_cuda_nccl_channel_create(const iree_hal_cuda_dynamic_symbols_t * cuda_symbols,const iree_hal_cuda_nccl_dynamic_symbols_t * nccl_symbols,const iree_hal_cuda_nccl_id_t * id,int rank,int count,iree_allocator_t host_allocator,iree_hal_channel_t ** out_channel)
```

Комментарий исходника

```
Creates a IREE HAL channel using the given NCCL |id|, |rank|, and |count|.
It calls ncclCommInitRankConfig under the hood.
```

<a id="sym-281175"></a>

## iree_hal_cuda_nccl_submit_batch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_channel.h, строка 49 · prototype

```
iree_status_t iree_hal_cuda_nccl_submit_batch(const iree_hal_cuda_nccl_dynamic_symbols_t * nccl_symbols,iree_hal_stream_tracing_context_t * tracing_context,iree_hal_stream_tracing_context_event_list_t * tracing_event_list,const iree_hal_collective_batch_t * batch,CUstream stream)
```

Комментарий исходника

```
Performs a non-blocking submission of |batch| to |stream|.
The backing storage of |batch| is dropped immediately but all resources
referenced will be retained by the parent command buffer for its lifetime.
Note that operations in the batch may apply to different channels.
```

<a id="sym-281176"></a>

## iree_hal_cuda_nccl_dynamic_symbols_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_dynamic_symbols.h, строка 42 · prototype

```
iree_status_t iree_hal_cuda_nccl_dynamic_symbols_initialize(iree_allocator_t host_allocator,const iree_hal_cuda_dynamic_symbols_t * cuda_library,iree_hal_cuda_nccl_dynamic_symbols_t * out_syms)
```

Комментарий исходника

```
Initializes |out_syms| in-place with dynamically loaded NCCL symbols.
iree_hal_cuda_dynamic_symbols_deinitialize must be used to release the
library resources.
```

<a id="sym-281177"></a>

## iree_hal_cuda_nccl_dynamic_symbols_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_dynamic_symbols.h, строка 50 · prototype

```
void iree_hal_cuda_nccl_dynamic_symbols_deinitialize(iree_hal_cuda_nccl_dynamic_symbols_t * syms)
```

Комментарий исходника

```
Deinitializes |syms| by unloading the backing library. All function pointers
will be invalidated. They _may_ still work if there are other reasons the
library remains loaded so be careful.
```

<a id="sym-281178"></a>

## iree_hal_cuda_nccl_result_to_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nccl_status_util.h, строка 61 · prototype

```
iree_status_t iree_hal_cuda_nccl_result_to_status(const iree_hal_cuda_nccl_dynamic_symbols_t * syms,ncclResult_t result,const char * file,uint32_t line)
```

Комментарий исходника

```
Converts a ncclResult_t to an iree_status_t object.
```

<a id="sym-281179"></a>

## iree_hal_cuda_nop_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/nop_executable_cache.h, строка 22 · prototype

```
iree_status_t iree_hal_cuda_nop_executable_cache_create(iree_string_view_t identifier,const iree_hal_cuda_dynamic_symbols_t * symbols,CUdevice device,iree_allocator_t host_allocator,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates a no-op executable cache that does not cache at all.
This is useful to isolate pipeline caching behavior and verify compilation
behavior.
```

<a id="sym-281180"></a>

## iree_hal_cuda_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/registration/driver_module.h, строка 19 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_cuda_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281181"></a>

## iree_hal_cuda_stream_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/stream_command_buffer.h, строка 32 · prototype

```
iree_status_t iree_hal_cuda_stream_command_buffer_create(iree_hal_allocator_t * device_allocator,const iree_hal_cuda_dynamic_symbols_t * cuda_symbols,const iree_hal_cuda_nccl_dynamic_symbols_t * nccl_symbols,iree_hal_stream_tracing_context_t * tracing_context,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_host_size_t binding_capacity,CUstream stream,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates command buffer that immediately issues commands against the given
CUDA |stream|. Access to |stream| must be synchronized by the user.

If |block_pool| is non-NULL then the stream command buffer will retain copies
of input data until reset. If NULL then the caller must ensure the lifetime
of input data outlives the command buffer.

This command buffer is used to replay deferred command buffers. When
replaying the scratch data required for things like buffer updates is
retained by the source deferred command buffer and as such the |block_pool|
and can be NULL to avoid a double copy.
```

<a id="sym-281182"></a>

## iree_hal_cuda_stream_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/stream_command_buffer.h, строка 44 · prototype

```
bool iree_hal_cuda_stream_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a CUDA stream-based command buffer.
```

<a id="sym-281183"></a>

## iree_hal_cuda_stream_notify_submitted_commands

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/stream_command_buffer.h, строка 50 · prototype

```
void iree_hal_cuda_stream_notify_submitted_commands(iree_hal_command_buffer_t * base_command_buffer)
```

Комментарий исходника

```
This is to be called after a command buffer has been submitted
in order to notify the tracing system that there are events
to collect.
```

<a id="sym-281184"></a>

## iree_hal_cuda_timepoint_pool_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/timepoint_pool.h, строка 80 · prototype

```
iree_status_t iree_hal_cuda_timepoint_pool_allocate(iree_event_pool_t * host_event_pool,iree_hal_cuda_event_pool_t * device_event_pool,iree_host_size_t available_capacity,iree_allocator_t host_allocator,iree_hal_cuda_timepoint_pool_t ** out_timepoint_pool)
```

Комментарий исходника

```
Allocates a new timepoint pool with up to |available_capacity| timepoints.

Extra timepoint requests beyond the capability are directly created and
destroyed without pooling.
```

<a id="sym-281185"></a>

## iree_hal_cuda_timepoint_pool_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/timepoint_pool.h, строка 90 · prototype

```
void iree_hal_cuda_timepoint_pool_free(iree_hal_cuda_timepoint_pool_t * timepoint_pool)
```

Комментарий исходника

```
Deallocates a timepoint pool and destroys all timepoints.

All timepoints that were acquired from the pool must have already been
released back to it prior to deallocation.
```

<a id="sym-281186"></a>

## iree_hal_cuda_timepoint_pool_acquire_host_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/timepoint_pool.h, строка 97 · prototype

```
iree_status_t iree_hal_cuda_timepoint_pool_acquire_host_wait(iree_hal_cuda_timepoint_pool_t * timepoint_pool,iree_host_size_t timepoint_count,iree_hal_cuda_timepoint_t ** out_timepoints)
```

Комментарий исходника

```
Acquires one or more timepoints from the timepoint pool.

|out_timepoints| are owned by the caller and must be kept live until the
timepoints have been reached, or cancelled by the caller.
```

<a id="sym-281187"></a>

## iree_hal_cuda_timepoint_pool_acquire_device_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/timepoint_pool.h, строка 101 · prototype

```
iree_status_t iree_hal_cuda_timepoint_pool_acquire_device_signal(iree_hal_cuda_timepoint_pool_t * timepoint_pool,iree_host_size_t timepoint_count,iree_hal_cuda_timepoint_t ** out_timepoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-281188"></a>

## iree_hal_cuda_timepoint_pool_acquire_device_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/timepoint_pool.h, строка 105 · prototype

```
iree_status_t iree_hal_cuda_timepoint_pool_acquire_device_wait(iree_hal_cuda_timepoint_pool_t * timepoint_pool,iree_host_size_t timepoint_count,iree_hal_cuda_timepoint_t ** out_timepoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-281189"></a>

## iree_hal_cuda_timepoint_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/cuda/timepoint_pool.h, строка 111 · prototype

```
void iree_hal_cuda_timepoint_pool_release(iree_hal_cuda_timepoint_pool_t * timepoint_pool,iree_host_size_t timepoint_count,iree_hal_cuda_timepoint_t ** timepoints)
```

Комментарий исходника

```
Releases one or more timepoints back to the timepoint pool.
```

<a id="sym-281190"></a>

## iree_hal_hip_device_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/api.h, строка 118 · prototype

```
IREE_API_EXPORT void iree_hal_hip_device_params_initialize(iree_hal_hip_device_params_t * out_params)
```

Комментарий исходника

```
Initializes |out_params| to default values.
```

<a id="sym-281191"></a>

## iree_hal_hip_driver_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/api.h, строка 147 · prototype

```
IREE_API_EXPORT void iree_hal_hip_driver_options_initialize(iree_hal_hip_driver_options_t * out_options)
```

Комментарий исходника

```
Initializes the given |out_options| with default driver creation options.
```

<a id="sym-281192"></a>

## iree_hal_hip_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/api.h, строка 154 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_hip_driver_create(iree_string_view_t identifier,const iree_hal_hip_driver_options_t * options,const iree_hal_hip_device_params_t * default_params,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a HIP HAL driver with the given |options|, from which HIP devices
can be enumerated and created with specific parameters.

|out_driver| must be released by the caller (see iree_hal_driver_release).
```

<a id="sym-281193"></a>

## iree_hal_hip_cleanup_thread_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/cleanup_thread.h, строка 21 · prototype

```
iree_status_t iree_hal_hip_cleanup_thread_initialize(const iree_hal_hip_dynamic_symbols_t * symbols,iree_allocator_t host_allocator,iree_hal_hip_cleanup_thread_t ** out_thread)
```

Комментарий исходника

```
Initializes the cleanup thread for HIP driver.
```

<a id="sym-281194"></a>

## iree_hal_hip_cleanup_thread_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/cleanup_thread.h, строка 27 · prototype

```
void iree_hal_hip_cleanup_thread_deinitialize(iree_hal_hip_cleanup_thread_t * thread)
```

Комментарий исходника

```
Deinitializes the cleanup thread for HIP driver.
```

<a id="sym-281195"></a>

## iree_hal_hip_cleanup_thread_add_cleanup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/cleanup_thread.h, строка 36 · prototype

```
iree_status_t iree_hal_hip_cleanup_thread_add_cleanup(iree_hal_hip_cleanup_thread_t * thread,iree_hal_hip_event_t * event,iree_hal_hip_cleanup_callback_t callback,void * user_data)
```

Комментарий исходника

```
Adds a pending cleanup to the thread.

The thread will wait on the event and fire the callback,
once the event has completed.
|user_data| must remain valid until the callback is called,
and it is up to the callee to clean up user_data if required.
```

<a id="sym-281196"></a>

## iree_hal_hip_set_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/context_util.h, строка 14 · function

```
iree_status_t iree_hal_hip_set_context(const iree_hal_hip_dynamic_symbols_t * syms,hipCtx_t hip_context)
```

AST · строки 14–32

```
16 Если (!hip_context)
17   Возвращает iree_ok_status()
19 Вызывает IREE_TRACE({ hipCtx_t current_context = NULL; IREE_HIP_RETURN_IF_ERROR(syms, hipCtxGetCurrent(&current_context), "hipCtxGetCurrent"); if (current_context != hip_context) { IREE_TRACE_ZONE_BEGIN_NAMED(z0, "iree_hal_hip_set_context_switch"); iree_status_t status = IREE_HIP_CALL_TO_STATUS(syms, hipCtxSetCurrent(hip_context)); IREE_TRACE_ZONE_END(z0); return status; } })
31 Возвращает IREE_HIP_CALL_TO_STATUS(syms, hipCtxSetCurrent(hip_context))
```

<a id="sym-281197"></a>

## iree_hal_drivers_hip_cts_default_multi_queue_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/cts/multi_queue_device_creation.h, строка 15 · function

```
iree_status_t iree_hal_drivers_hip_cts_default_multi_queue_create(iree_hal_driver_t * driver,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

AST · строки 15–70

```
18 Записывает в *out_device значение NULL
19 Объявляет — std::multimap<std::string, iree_host_size_t> grouped_devices;
21 Объявляет — iree_host_size_t device_info_count = 0;
22 Объявляет — iree_hal_device_info_t* device_infos = NULL;
23 Вызывает IREE_RETURN_IF_ERROR(iree_hal_driver_query_available_devices( driver, iree_allocator_system(), &device_info_count, &device_infos))
26 Цикл — for (iree_host_size_t i = 0; i < device_info_count; ++i)
27   Объявляет — const char* nm = device_infos[i].name.data;
28   Объявляет — iree_host_size_t size = device_infos[i].name.size;
30   Объявляет — std::string name(nm, size);
31   Вызывает grouped_devices.insert(std::make_pair(name, i))
34 Объявляет — std::string path;
35 Объявляет — iree_host_size_t max_valid_devices = 0;
36 Цикл — for (auto it = grouped_devices.begin(); it != grouped_devices.end(); /*empty on purpose*/)
38   Объявляет — iree_host_size_t device_count = grouped_devices.count(it->first);
39   Если (device_count == 1)
40     Операция — ++it
41     Переходит к следующей итерации — continue;
43   Если (device_count <= max_valid_devices)
44     Цикл — for (iree_host_size_t j = 0; j < device_count; ++j)
46       Операция — ++it
48     Переходит к следующей итерации — continue;
50   Записывает в path значение ""
51   Цикл — for (iree_host_size_t i = 0; i < device_count; ++i)
52     Если (i > 0)
53       Обновляет path операцией += с ","
55     Обновляет path операцией += с std::to_string(it->second)
56     Операция — ++it
58   Записывает в max_valid_devices значение device_count
61 Вызывает iree_allocator_free(iree_allocator_system(), device_infos)
63 Если (!max_valid_devices)
64   Возвращает iree_make_status(IREE_STATUS_NOT_FOUND, "No device group found on the system")
67 Возвращает iree_hal_driver_create_device_by_path( driver, IREE_SV("hip"), IREE_SV(path.c_str()), /*param_count=*/0, /*params=*/NULL, iree_allocator_system(), out_device)
```

<a id="sym-281198"></a>

## iree_hal_hip_dispatch_thread_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/dispatch_thread.h, строка 38 · prototype

```
iree_status_t iree_hal_hip_dispatch_thread_initialize(iree_allocator_t host_allocator,iree_hal_hip_dispatch_thread_t ** out_thread)
```

Комментарий исходника

```
Initializes the dispatch thread for HIP driver.
```

<a id="sym-281199"></a>

## iree_hal_hip_dispatch_thread_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/dispatch_thread.h, строка 43 · prototype

```
void iree_hal_hip_dispatch_thread_deinitialize(iree_hal_hip_dispatch_thread_t * thread)
```

Комментарий исходника

```
Deinitializes the dispatch thread for HIP driver.
```

<a id="sym-281200"></a>

## iree_hal_hip_dispatch_thread_add_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/dispatch_thread.h, строка 54 · prototype

```
iree_status_t iree_hal_hip_dispatch_thread_add_dispatch(iree_hal_hip_dispatch_thread_t * thread,iree_hal_hip_dispatch_callback_t callback,void * user_data)
```

Комментарий исходника

```
Adds a dispatch to the thread, which will be executed
in order.

|user_data| must remain valid until the callback is called,
and it is up to the callee to clean up user_data if required.
The callback will always be called regardless of whether
or not this function returns an error. An error indicates there
was an asynchronous failure on the thread, or a semaphore.
```

<a id="sym-281201"></a>

## iree_hal_hip_dynamic_symbols_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/dynamic_symbols.h, строка 61 · prototype

```
iree_status_t iree_hal_hip_dynamic_symbols_initialize(iree_allocator_t host_allocator,iree_host_size_t hip_lib_search_path_count,const iree_string_view_t * hip_lib_search_paths,iree_hal_hip_dynamic_symbols_t * out_syms)
```

Комментарий исходника

```
Initializes |out_syms| in-place with dynamically loaded HIP symbols.
iree_hal_hip_dynamic_symbols_deinitialize must be used to release the
library resources.

If |hip_lib_search_path_count| is non zero, then |hip_lib_search_paths|
is a list of paths to guide searching for the dynamic libamdhip64.so (or
amdhip64.dll), which contains the backing HIP runtime library. If this
is present, it overrides any other mechanism for finding the HIP runtime
library. Default search heuristics are used (i.e. ask the system to find an
appropriately named library) if there are zero entries.
Each entry can be:

* Directory in which to find a platform specific runtime library
name.
* Specific fully qualified path to a file that will be loaded with no
further interpretation if the entry starts with "file:".
```

<a id="sym-281202"></a>

## iree_hal_hip_dynamic_symbols_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/dynamic_symbols.h, строка 69 · prototype

```
void iree_hal_hip_dynamic_symbols_deinitialize(iree_hal_hip_dynamic_symbols_t * syms)
```

Комментарий исходника

```
Deinitializes |syms| by unloading the backing library. All function pointers
will be invalidated. They _may_ still work if there are other reasons the
library remains loaded so be careful.
```

<a id="sym-281203"></a>

## iree_hal_hip_dynamic_symbols_append_path_to_builder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/dynamic_symbols.h, строка 76 · prototype

```
iree_status_t iree_hal_hip_dynamic_symbols_append_path_to_builder(iree_hal_hip_dynamic_symbols_t * syms,iree_string_builder_t * out_path)
```

Комментарий исходника

```
Gets the absolute path of the shared library or DLL providing the dynamic
symbols. If not loaded from a shared library, the exact behavior is
implementation dependent (i.e. it may return a failure status or it may
return a path to an executable, etc).
```

<a id="sym-281204"></a>

## iree_hal_hip_event_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 27 · prototype

```
hipEvent_t iree_hal_hip_event_handle(const iree_hal_hip_event_t * event)
```

Комментарий исходника

```
Returns the underlying hipEvent_t handle behind |event|.
```

<a id="sym-281205"></a>

## iree_hal_hip_event_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 30 · prototype

```
void iree_hal_hip_event_retain(iree_hal_hip_event_t * event)
```

Комментарий исходника

```
Retains the given |event| by increasing its reference count.
```

<a id="sym-281206"></a>

## iree_hal_hip_event_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 35 · prototype

```
void iree_hal_hip_event_release(iree_hal_hip_event_t * event)
```

Комментарий исходника

```
Releases the given |event| by decreasing its reference count.

|event| will be returned to its owning pool when the reference count is 0.
```

<a id="sym-281207"></a>

## iree_hal_hip_event_export

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 39 · prototype

```
iree_status_t iree_hal_hip_event_export(iree_hal_hip_event_t * event)
```

Комментарий исходника

```
Marks the event as exported, meaning it will not be returned to the
pool when it goes out of scope.
```

<a id="sym-281208"></a>

## iree_hal_hip_event_pool_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 54 · prototype

```
iree_status_t iree_hal_hip_event_pool_allocate(const iree_hal_hip_dynamic_symbols_t * symbols,iree_host_size_t available_capacity,iree_allocator_t host_allocator,hipCtx_t device_context,iree_hal_hip_event_pool_t ** out_event_pool)
```

Комментарий исходника

```
Allocates a new event pool with up to |available_capacity| events.

Extra events requested beyond the capability are directly created and
destroyed without pooling.
```

<a id="sym-281209"></a>

## iree_hal_hip_event_pool_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 60 · prototype

```
void iree_hal_hip_event_pool_retain(iree_hal_hip_event_pool_t * event_pool)
```

Комментарий исходника

```
Retains the given |event_pool| by increasing its reference count.
```

<a id="sym-281210"></a>

## iree_hal_hip_event_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 65 · prototype

```
void iree_hal_hip_event_pool_release(iree_hal_hip_event_pool_t * event_pool)
```

Комментарий исходника

```
Releases the given |event_pool| by decreasing its reference count.

Once the |event_pool|'s reference count becomes zero, it will be freed.
```

<a id="sym-281211"></a>

## iree_hal_hip_event_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 72 · prototype

```
iree_status_t iree_hal_hip_event_pool_acquire(iree_hal_hip_event_pool_t * event_pool,iree_host_size_t event_count,iree_hal_hip_event_t ** out_events)
```

Комментарий исходника

```
Acquires one or more events from the event pool.

Each returned event have an initial reference count of 1. The returned
hipEvent_t objects may retain captured states of some queues from previous
uses; callers should record again to overwrite.
```

<a id="sym-281212"></a>

## iree_hal_hip_event_pool_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_pool.h, строка 77 · prototype

```
iree_status_t iree_hal_hip_event_pool_import(iree_hal_hip_event_pool_t * event_pool,hipEvent_t event,iree_hal_hip_event_t ** out_event)
```

Комментарий исходника

```
Imports an external hip_event_t to the pool.
```

<a id="sym-281213"></a>

## iree_hal_hip_event_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 30 · prototype

```
iree_status_t iree_hal_hip_event_semaphore_create(uint64_t initial_value,const iree_hal_hip_dynamic_symbols_t * symbols,iree_allocator_t host_allocator,iree_hal_hip_device_topology_t topology,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates an IREE HAL semaphore with the given |initial_value|.

The HAL semaphore are backed by iree_event_t or hipEvent_t objects for
different timepoints along the timeline under the hood. Those timepoints will
be allocated from the |timepoint_pool|.

Thread-safe; multiple threads may signal/wait values on the same semaphore.
```

<a id="sym-281214"></a>

## iree_hal_hip_semaphore_multi_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 37 · prototype

```
iree_status_t iree_hal_hip_semaphore_multi_wait(const iree_hal_semaphore_list_t semaphore_list,iree_hal_wait_mode_t wait_mode,iree_timeout_t timeout,iree_hal_wait_flags_t flags,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Performs a multi-wait on one or more semaphores. Returns
IREE_STATUS_DEADLINE_EXCEEDED if the wait does not complete before |timeout|.
```

<a id="sym-281215"></a>

## iree_hal_hip_semaphore_notify_work

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 46 · prototype

```
iree_status_t iree_hal_hip_semaphore_notify_work(iree_hal_semaphore_t * base_semaphore,uint64_t value,iree_hal_hip_event_pool_t * event_pool,iree_hal_hip_event_semaphore_scheduled_callback_t callback,void * user_data)
```

Комментарий исходника

```
Adds a work item to be executed once we have a forward progress
guarantee on this semaphore to reach a particular value.
The event pool must be an event pool specifically
for the queue that will be doing the work.
```

<a id="sym-281216"></a>

## iree_hal_hip_semaphore_notify_forward_progress_to

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 54 · prototype

```
iree_status_t iree_hal_hip_semaphore_notify_forward_progress_to(iree_hal_semaphore_t * base_semaphore,uint64_t value)
```

Комментарий исходника

```
Notifies this semaphore that we have guaranteed
forward progress until the particular value is reached.
```

<a id="sym-281217"></a>

## iree_hal_hip_semaphore_wait_hip_events

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 66 · prototype

```
iree_status_t iree_hal_hip_semaphore_wait_hip_events(iree_hal_semaphore_t * base_semaphore,uint64_t value,hipStream_t stream)
```

Комментарий исходника

```
Returns the hip event that needs to be signaled in order
for the semaphore to reach a given value.
This event *must* have been previously notified for
forward progress by iree_hal_hip_semaphore_notify_forward_progress_to.
If the return status is iree_ok_status(), and the out_hip_event is NULL,
it is because the event has already been signaled, and the result
is visible on the host.
The refcount for the event is incremented here, and the caller
must decrement when no longer needed.
```

<a id="sym-281218"></a>

## iree_hal_hip_semaphore_for_exported_timepoints

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 71 · prototype

```
iree_status_t iree_hal_hip_semaphore_for_exported_timepoints(iree_hal_semaphore_t * base_semaphore,uint64_t value)
```

Комментарий исходника

```
Waits until all exported timepoints (up to value) have been
submitted to the dispatch thread.
```

<a id="sym-281219"></a>

## iree_hal_hip_semaphore_create_event_and_record_if_necessary

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 74 · prototype

```
iree_status_t iree_hal_hip_semaphore_create_event_and_record_if_necessary(iree_hal_semaphore_t * base_semaphore,uint64_t value,iree_hal_hip_per_device_info_t * device,hipStream_t dispatch_stream,iree_hal_hip_event_pool_t * event_pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-281220"></a>

## iree_hal_hip_event_semaphore_advance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/event_semaphore.h, строка 79 · prototype

```
iree_status_t iree_hal_hip_event_semaphore_advance(iree_hal_semaphore_t * semaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-281221"></a>

## iree_hal_hip_graph_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/graph_command_buffer.h, строка 28 · prototype

```
iree_status_t iree_hal_hip_graph_command_buffer_create(iree_hal_allocator_t * device_allocator,const iree_hal_hip_dynamic_symbols_t * hip_symbols,iree_hal_stream_tracing_context_t * tracing_context,hipCtx_t context,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a command buffer that records into a HIP graph.

NOTE: the |block_pool| must remain live for the lifetime of the command
buffers that use it.
```

<a id="sym-281222"></a>

## iree_hal_hip_graph_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/graph_command_buffer.h, строка 39 · prototype

```
bool iree_hal_hip_graph_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a HIP graph-based command buffer.
```

<a id="sym-281223"></a>

## iree_hal_hip_graph_command_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/graph_command_buffer.h, строка 43 · prototype

```
hipGraphExec_t iree_hal_hip_graph_command_buffer_handle(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns the native HIP graph associated to the command buffer.
```

<a id="sym-281224"></a>

## iree_hal_hip_graph_tracing_notify_submitted_commands

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/graph_command_buffer.h, строка 48 · prototype

```
void iree_hal_hip_graph_tracing_notify_submitted_commands(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
This is to be called after the given |command_buffer| has been submitted
in order to notify the tracing system that there are events to collect.
```

<a id="sym-281225"></a>

## iree_hal_hip_graph_command_buffer_tracing_events

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/graph_command_buffer.h, строка 52 · prototype

```
iree_hal_stream_tracing_context_event_list_t iree_hal_hip_graph_command_buffer_tracing_events(iree_hal_command_buffer_t * base_command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281226"></a>

## iree_hal_hip_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_allocator.h, строка 21 · prototype

```
iree_status_t iree_hal_hip_allocator_create(iree_hal_device_t * parent_device,const iree_hal_hip_dynamic_symbols_t * hip_symbols,iree_hal_hip_device_topology_t topology,bool supports_memory_pools,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a HIP memory allocator.
|device| and |stream| will be used for management operations.
|pools| provides memory pools that may be shared across multiple allocators
and the pointer must remain valid for the lifetime of the allocator.
```

<a id="sym-281227"></a>

## iree_hal_hip_allocator_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_allocator.h, строка 27 · prototype

```
bool iree_hal_hip_allocator_isa(iree_hal_allocator_t * base_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281228"></a>

## iree_hal_hip_allocator_alloc_async

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_allocator.h, строка 29 · prototype

```
iree_status_t iree_hal_hip_allocator_alloc_async(iree_hal_allocator_t * base_allocator,iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281229"></a>

## iree_hal_hip_allocator_free_async

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_allocator.h, строка 32 · prototype

```
iree_status_t iree_hal_hip_allocator_free_async(iree_hal_allocator_t * allocator,iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281230"></a>

## iree_hal_hip_allocator_free_sync

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_allocator.h, строка 35 · prototype

```
iree_status_t iree_hal_hip_allocator_free_sync(iree_hal_allocator_t * allocator,iree_hal_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281231"></a>

## iree_hal_hip_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 32 · prototype

```
iree_status_t iree_hal_hip_buffer_wrap(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_hip_buffer_type_t buffer_type,hipDeviceptr_t device_ptr,void * host_ptr,iree_hal_buffer_release_callback_t release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps a HIP allocation in an iree_hal_buffer_t.
```

<a id="sym-281232"></a>

## iree_hal_hip_buffer_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 42 · prototype

```
iree_hal_hip_buffer_type_t iree_hal_hip_buffer_type(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the underlying HIP buffer type.
```

<a id="sym-281233"></a>

## iree_hal_hip_buffer_device_pointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 48 · prototype

```
hipDeviceptr_t iree_hal_hip_buffer_device_pointer(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the HIP base pointer for the given |buffer|.
This is the entire allocated_buffer and must be offset by the buffer
byte_offset and byte_length when used.
```

<a id="sym-281234"></a>

## iree_hal_hip_buffer_set_device_pointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 53 · prototype

```
void iree_hal_hip_buffer_set_device_pointer(iree_hal_buffer_t * buffer,hipDeviceptr_t pointer)
```

Комментарий исходника

```
Sets the HIP base pointer for the given |buffer|.
This is the entire allocated_buffer and must be offset by the buffer
byte_offset and byte_length when used.
```

<a id="sym-281235"></a>

## iree_hal_hip_buffer_set_allocation_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 57 · prototype

```
void iree_hal_hip_buffer_set_allocation_empty(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Marks the buffer as having an intentionally empty allocation.
```

<a id="sym-281236"></a>

## iree_hal_hip_buffer_host_pointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 60 · prototype

```
void * iree_hal_hip_buffer_host_pointer(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the HIP host pointer for the given |buffer|, if available.
```

<a id="sym-281237"></a>

## iree_hal_hip_buffer_drop_release_callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_buffer.h, строка 66 · prototype

```
void iree_hal_hip_buffer_drop_release_callback(iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Drops the release callback so that when the buffer is destroyed no callback
will be made. This is not thread safe but all callers are expected to be
holding an allocation and the earliest the buffer could be destroyed is after
this call returns and the caller has released its reference.
```

<a id="sym-281238"></a>

## iree_hal_hip_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_device.h, строка 21 · prototype

```
iree_status_t iree_hal_hip_device_create(iree_hal_driver_t * driver,iree_string_view_t identifier,const iree_hal_hip_device_params_t * params,const iree_hal_hip_dynamic_symbols_t * symbols,const iree_hal_hip_nccl_dynamic_symbols_t * nccl_symbols,iree_host_size_t device_count,hipDevice_t * devices,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device group from a set of hip devices that manage their own
hipCtxs.
```

<a id="sym-281239"></a>

## iree_hal_hip_device_dynamic_symbols

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_device.h, строка 37 · prototype

```
const iree_hal_hip_dynamic_symbols_t * iree_hal_hip_device_dynamic_symbols(iree_hal_device_t * device)
```

Комментарий исходника

```
Returns the dynamic symbol table from the |device| if it is a HIP device
and otherwise returns NULL.

WARNING: the symbols are only valid for as long as the device is. Hosting
libraries and applications should prefer to either link against HIP
themselves or maintain their own dynamic linking support: the IREE runtime
only provides the symbols required by the HAL driver and not the entirety of
the API.
```

<a id="sym-281240"></a>

## iree_hal_hip_device_ptr_to_device_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_device.h, строка 44 · function

```
iree_device_size_t iree_hal_hip_device_ptr_to_device_size(hipDeviceptr_t p)
```

AST · строки 44–47

```
46 Возвращает (uintptr_t)p
```

<a id="sym-281241"></a>

## iree_hal_hip_device_size_to_hip_device_prt

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_device.h, строка 48 · function

```
hipDeviceptr_t iree_hal_hip_device_size_to_hip_device_prt(iree_device_size_t p)
```

AST · строки 48–51

```
50 Возвращает (hipDeviceptr_t)p
```

<a id="sym-281242"></a>

## iree_hal_hip_device_add_asynchronous_cleanup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_device.h, строка 53 · prototype

```
iree_status_t iree_hal_hip_device_add_asynchronous_cleanup(iree_hal_device_t * base_device,iree_hal_hip_cleanup_callback_t callback,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-281243"></a>

## iree_hal_hip_multi_queue_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_multi_queue_command_buffer.h, строка 26 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_hip_multi_queue_command_buffer_create(iree_host_size_t command_buffer_count,iree_hal_command_buffer_t ** in_command_buffers,iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,const iree_hal_hip_dynamic_symbols_t * hip_symbols,iree_hal_hip_device_topology_t topology,iree_host_size_t binding_capacity,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a command buffer that records into multiple command buffers
at a time based on the given queue affinity.

After recording the underlying command buffers can be retrieved with
iree_hal_hip_multi_queue_command_buffer_get for submission.
```

<a id="sym-281244"></a>

## iree_hal_hip_multi_queue_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_multi_queue_command_buffer.h, строка 38 · prototype

```
IREE_API_EXPORT bool iree_hal_hip_multi_queue_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a multi command buffer.
```

<a id="sym-281245"></a>

## iree_hal_hip_multi_queue_command_buffer_get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/hip_multi_queue_command_buffer.h, строка 43 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_hip_multi_queue_command_buffer_get(iree_hal_command_buffer_t * base_command_buffer,iree_hal_queue_affinity_t queue_affinity,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Returns a recorded command_buffer with the given |queue_affinity|.
It is expected that only a single bit is set for the queue affinity here.
```

<a id="sym-281246"></a>

## iree_hal_hip_memory_pools_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 44 · prototype

```
iree_status_t iree_hal_hip_memory_pools_initialize(iree_hal_device_t * parent_device,const iree_hal_hip_dynamic_symbols_t * hip_symbols,hipDevice_t hip_device,const iree_hal_hip_memory_pooling_params_t * pooling_params,iree_allocator_t host_allocator,iree_hal_hip_memory_pools_t * IREE_RESTRICT out_pools)
```

Комментарий исходника

```
Initializes |out_pools| by configuring new HIP memory pools.
```

<a id="sym-281247"></a>

## iree_hal_hip_memory_pools_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 52 · prototype

```
void iree_hal_hip_memory_pools_deinitialize(iree_hal_hip_memory_pools_t * pools)
```

Комментарий исходника

```
Deinitializes the |pools| and releases the underlying HIP resources.
```

<a id="sym-281248"></a>

## iree_hal_hip_memory_pools_merge_statistics

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 55 · prototype

```
void iree_hal_hip_memory_pools_merge_statistics(iree_hal_hip_memory_pools_t * pools,iree_hal_allocator_statistics_t * statistics)
```

Комментарий исходника

```
Merges statistics information from |pools| into |statistics|.
```

<a id="sym-281249"></a>

## iree_hal_hip_memory_pools_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 60 · prototype

```
iree_status_t iree_hal_hip_memory_pools_trim(iree_hal_hip_memory_pools_t * pools,const iree_hal_hip_memory_pooling_params_t * pooling_params)
```

Комментарий исходника

```
Trims all memory pools by releasing resources back to the system.
```

<a id="sym-281250"></a>

## iree_hal_hip_memory_pools_allocate_pointer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 64 · prototype

```
iree_status_t iree_hal_hip_memory_pools_allocate_pointer(iree_hal_hip_memory_pools_t * pools,iree_hal_buffer_t * buffer,hipStream_t stream,iree_device_size_t allocation_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-281251"></a>

## iree_hal_hip_memory_pools_prepare_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 72 · prototype

```
iree_status_t iree_hal_hip_memory_pools_prepare_buffer(iree_hal_hip_memory_pools_t * pools,hipStream_t stream,iree_hal_allocator_pool_t pool,iree_hal_buffer_params_t params,iree_device_size_t allocation_size,iree_hal_buffer_t ** IREE_RESTRICT out_buffer)
```

Комментарий исходника

```
Prepares a buffer to be allocated from the given pool.
It does no actual allocations, they must happen on another thread.
Any calls to get the device_ptr from the buffer will
result in a wait until the allocation is available.
```

<a id="sym-281252"></a>

## iree_hal_hip_memory_pools_deallocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/memory_pools.h, строка 80 · prototype

```
iree_status_t iree_hal_hip_memory_pools_deallocate(iree_hal_hip_memory_pools_t * pools,hipStream_t stream,iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Asynchronously deallocates a buffer from its pool.
The deallocation will be stream-ordered on |stream|.
```

<a id="sym-281253"></a>

## iree_hal_hip_native_executable_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/native_executable.h, строка 47 · prototype

```
iree_status_t iree_hal_hip_native_executable_infer_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format of the executable and calculates its total size.
If executable_data.data_length is 0 attempts to infer size from the data.
Returns the canonical format string and total size of the executable data.
```

<a id="sym-281254"></a>

## iree_hal_hip_native_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/native_executable.h, строка 54 · prototype

```
iree_status_t iree_hal_hip_native_executable_create(const iree_hal_hip_dynamic_symbols_t * symbols,iree_hal_hip_device_topology_t topology,const iree_hal_executable_params_t * executable_params,iree_allocator_t host_allocator,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Creates an IREE executable from a HSACO module. The module may contain
several kernels that can be extracted along with the associated block size.
```

<a id="sym-281255"></a>

## iree_hal_hip_native_executable_lookup_kernel_params

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/native_executable.h, строка 62 · prototype

```
iree_status_t iree_hal_hip_native_executable_lookup_kernel_params(iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,iree_hal_queue_affinity_t queue_affinity,const iree_hal_hip_kernel_params_t ** out_params)
```

Комментарий исходника

```
Returns the kernel launch parameters for the given |entry_point| in the
|executable|.
```

<a id="sym-281256"></a>

## iree_hal_hip_nop_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/nop_executable_cache.h, строка 19 · prototype

```
iree_status_t iree_hal_hip_nop_executable_cache_create(iree_string_view_t identifier,const iree_hal_hip_dynamic_symbols_t * symbols,iree_hal_hip_device_topology_t topology,iree_allocator_t host_allocator,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates a no-op executable cache that does not cache at all.
This is useful to isolate pipeline caching behavior and verify compilation
behavior.
```

<a id="sym-281257"></a>

## iree_hal_hip_nccl_id_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_channel.h, строка 19 · function

```
bool iree_hal_hip_nccl_id_is_empty(const iree_hal_hip_nccl_id_t * id)
```

AST · строки 19–25

```
21 Цикл — for (iree_host_size_t i = 0; i < IREE_ARRAYSIZE(id->data); ++i)
22   Если (id->data[i] != 0)
22     Возвращает false
24 Возвращает true
```

<a id="sym-281258"></a>

## iree_hal_hip_nccl_get_unique_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_channel.h, строка 29 · prototype

```
iree_status_t iree_hal_hip_nccl_get_unique_id(const iree_hal_hip_nccl_dynamic_symbols_t * symbols,iree_hal_hip_nccl_id_t * out_id)
```

Комментарий исходника

```
Gets a unique ID to bootstrap a new communicator. It calls ncclGetUniqueId
under the hood.
```

<a id="sym-281259"></a>

## iree_hal_hip_nccl_channel_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_channel.h, строка 35 · prototype

```
iree_status_t iree_hal_hip_nccl_channel_create(const iree_hal_hip_dynamic_symbols_t * hip_symbols,const iree_hal_hip_nccl_dynamic_symbols_t * nccl_symbols,const iree_hal_hip_nccl_id_t * id,int rank,int count,iree_allocator_t host_allocator,iree_hal_channel_t ** out_channel)
```

Комментарий исходника

```
Creates a IREE HAL channel using the given NCCL |id|, |rank|, and |count|.
It calls ncclCommInitRankConfig under the hood.
```

<a id="sym-281260"></a>

## iree_hal_hip_nccl_submit_batch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_channel.h, строка 45 · prototype

```
iree_status_t iree_hal_hip_nccl_submit_batch(const iree_hal_hip_nccl_dynamic_symbols_t * nccl_symbols,iree_hal_stream_tracing_context_t * tracing_context,iree_hal_stream_tracing_context_event_list_t * tracing_event_list,const iree_hal_collective_batch_t * batch,hipStream_t stream)
```

Комментарий исходника

```
Performs a non-blocking submission of |batch| to |stream|.
The backing storage of |batch| is dropped immediately but all resources
referenced will be retained by the parent command buffer for its lifetime.
Note that operations in the batch may apply to different channels.
```

<a id="sym-281261"></a>

## iree_hal_hip_nccl_dynamic_symbols_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_dynamic_symbols.h, строка 42 · prototype

```
iree_status_t iree_hal_hip_nccl_dynamic_symbols_initialize(iree_allocator_t host_allocator,const iree_hal_hip_dynamic_symbols_t * hip_library,iree_hal_hip_nccl_dynamic_symbols_t * out_syms)
```

Комментарий исходника

```
Initializes |out_syms| in-place with dynamically loaded NCCL symbols.
iree_hal_hip_dynamic_symbols_deinitialize must be used to release the
library resources.
```

<a id="sym-281262"></a>

## iree_hal_hip_nccl_dynamic_symbols_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_dynamic_symbols.h, строка 50 · prototype

```
void iree_hal_hip_nccl_dynamic_symbols_deinitialize(iree_hal_hip_nccl_dynamic_symbols_t * syms)
```

Комментарий исходника

```
Deinitializes |syms| by unloading the backing library. All function pointers
will be invalidated. They _may_ still work if there are other reasons the
library remains loaded so be careful.
```

<a id="sym-281263"></a>

## iree_hal_hip_nccl_result_to_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/rccl_status_util.h, строка 56 · prototype

```
iree_status_t iree_hal_hip_nccl_result_to_status(const iree_hal_hip_nccl_dynamic_symbols_t * syms,ncclResult_t result,const char * file,uint32_t line)
```

Комментарий исходника

```
Converts a ncclResult_t to an iree_status_t object.
```

<a id="sym-281264"></a>

## iree_hal_hip_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/registration/driver_module.h, строка 19 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_hip_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281265"></a>

## iree_hal_hip_result_to_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/status_util.h, строка 64 · prototype

```
iree_status_t iree_hal_hip_result_to_status(const iree_hal_hip_dynamic_symbols_t * syms,hipError_t result,const char * file,uint32_t line)
```

Комментарий исходника

```
Converts a hipError_t to an iree_status_t object.
```

<a id="sym-281266"></a>

## iree_hal_hip_stream_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/stream_command_buffer.h, строка 28 · prototype

```
iree_status_t iree_hal_hip_stream_command_buffer_create(iree_hal_allocator_t * device_allocator,const iree_hal_hip_dynamic_symbols_t * hip_symbols,const iree_hal_hip_nccl_dynamic_symbols_t * nccl_symbols,iree_hal_stream_tracing_context_t * tracing_context,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,hipStream_t stream,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates command buffer that immediately issues commands against the given
HIP |stream|. Access to |stream| must be synchronized by the user.

If |block_pool| is non-NULL then the stream command buffer will retain copies
of input data until reset. If NULL then the caller must ensure the lifetime
of input data outlives the command buffer.

This command buffer is used to replay deferred command buffers. When
replaying the scratch data required for things like buffer updates is
retained by the source deferred command buffer and as such the |block_pool|
and can be NULL to avoid a double copy.
```

<a id="sym-281267"></a>

## iree_hal_hip_stream_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/stream_command_buffer.h, строка 41 · prototype

```
bool iree_hal_hip_stream_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a HIP stream-based command buffer.
```

<a id="sym-281268"></a>

## iree_hal_hip_stream_notify_submitted_commands

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/stream_command_buffer.h, строка 47 · prototype

```
void iree_hal_hip_stream_notify_submitted_commands(iree_hal_command_buffer_t * base_command_buffer)
```

Комментарий исходника

```
This is to be called after a command buffer has been submitted
in order to notify the tracing system that there are events
to collect.
```

<a id="sym-281269"></a>

## iree_hal_hip_stream_command_buffer_tracing_events

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/stream_command_buffer.h, строка 53 · prototype

```
iree_hal_stream_tracing_context_event_list_t iree_hal_hip_stream_command_buffer_tracing_events(iree_hal_command_buffer_t * base_command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281270"></a>

## iree_hal_hip_util_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/queue.h, строка 33 · prototype

```
void iree_hal_hip_util_queue_initialize(iree_allocator_t allocator,iree_host_size_t element_size,iree_host_size_t inline_count,iree_hal_hip_util_queue_t * out_queue)
```

Комментарий исходника

```
Initializes the queue with elements of the given |element_size|.

Optionally |inline_count| can be provided to notify the queue
that an initial allocation is present for the given number of elements.
```

<a id="sym-281271"></a>

## iree_hal_hip_util_queue_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/queue.h, строка 39 · prototype

```
void iree_hal_hip_util_queue_deinitialize(iree_hal_hip_util_queue_t * queue)
```

Комментарий исходника

```
Deinitializes the list, it does not have to be empty.
```

<a id="sym-281272"></a>

## iree_hal_hip_util_queue_push_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/queue.h, строка 43 · prototype

```
iree_status_t iree_hal_hip_util_queue_push_back(iree_hal_hip_util_queue_t * queue,void * element)
```

Комментарий исходника

```
Copies the given element into the back of the array. This may cause a
re-allocation of data.
```

<a id="sym-281273"></a>

## iree_hal_hip_util_queue_pop_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/queue.h, строка 47 · prototype

```
void iree_hal_hip_util_queue_pop_front(iree_hal_hip_util_queue_t * queue,iree_host_size_t count)
```

Комментарий исходника

```
Pops the element from the front of the array and moves the head.
```

<a id="sym-281274"></a>

## iree_hal_hip_util_queue_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/queue.h, строка 51 · prototype

```
void * iree_hal_hip_util_queue_at(const iree_hal_hip_util_queue_t * queue,iree_host_size_t i)
```

Комментарий исходника

```
Returns a pointer to the element at index i
```

<a id="sym-281275"></a>

## iree_hal_hip_util_tree_node_get_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 42 · prototype

```
void * iree_hal_hip_util_tree_node_get_value(const iree_hal_hip_util_tree_node_t * node)
```

Комментарий исходника

```
Returns the value associated with the given node.
```

<a id="sym-281276"></a>

## iree_hal_hip_util_tree_node_get_key

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 46 · prototype

```
iree_host_size_t iree_hal_hip_util_tree_node_get_key(const iree_hal_hip_util_tree_node_t * node)
```

Комментарий исходника

```
Returns the key for the given node.
```

<a id="sym-281277"></a>

## iree_hal_hip_util_tree_walk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 58 · prototype

```
void iree_hal_hip_util_tree_walk(const iree_hal_hip_util_tree_t * tree,iree_hal_hip_util_tree_walk_type_t walk_type,iree_hal_hip_util_tree_walk_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Walks the entire tree invoking the callback for every node in the tree.
```

<a id="sym-281278"></a>

## iree_hal_hip_util_tree_node_next

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 64 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_node_next(iree_hal_hip_util_tree_node_t * node)
```

Комментарий исходника

```
Returns the next node in the tree or NULL.
```

<a id="sym-281279"></a>

## iree_hal_hip_util_tree_node_prev

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 68 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_node_prev(iree_hal_hip_util_tree_node_t * node)
```

Комментарий исходника

```
Returns the previous node in the tree or NULL.
```

<a id="sym-281280"></a>

## iree_hal_hip_util_tree_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 91 · prototype

```
void iree_hal_hip_util_tree_initialize(iree_allocator_t allocator,iree_host_size_t element_size,void * initial_node_cache,iree_host_size_t initial_node_cache_size,iree_hal_hip_util_tree_t * out_tree)
```

Комментарий исходника

```
Initializes the tree for values of |element_size|.

If |initial_node_cache| is not null then it points to
a block of memory that will be used to hold nodes before
the tree ever tries to use the allocator.
```

<a id="sym-281281"></a>

## iree_hal_hip_util_tree_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 98 · prototype

```
void iree_hal_hip_util_tree_deinitialize(iree_hal_hip_util_tree_t * tree)
```

Комментарий исходника

```
Deinitializes the tree and frees any memory that was allocated.
```

<a id="sym-281282"></a>

## iree_hal_hip_util_tree_element_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 101 · prototype

```
iree_host_size_t iree_hal_hip_util_tree_element_size(const iree_hal_hip_util_tree_t * tree)
```

Комментарий исходника

```
Returns the number of bytes that are allocated for every value in the tree.
```

<a id="sym-281283"></a>

## iree_hal_hip_util_tree_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 107 · prototype

```
iree_status_t iree_hal_hip_util_tree_insert(iree_hal_hip_util_tree_t * tree,iree_host_size_t key,iree_hal_hip_util_tree_node_t ** out_data)
```

Комментарий исходника

```
Inserts a new node into the tree with the given |key|.

If the key is already present in the tree an error is returned.
```

<a id="sym-281284"></a>

## iree_hal_hip_util_tree_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 112 · prototype

```
iree_host_size_t iree_hal_hip_util_tree_size(const iree_hal_hip_util_tree_t * tree)
```

Комментарий исходника

```
Returns the number of elements in the tree.
```

<a id="sym-281285"></a>

## iree_hal_hip_util_tree_move_node

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 117 · prototype

```
iree_status_t iree_hal_hip_util_tree_move_node(iree_hal_hip_util_tree_t * tree,iree_hal_hip_util_tree_node_t * node,iree_host_size_t new_key)
```

Комментарий исходника

```
Moves a node that already exists in the tree to a new location with the given
key.
```

<a id="sym-281286"></a>

## iree_hal_hip_util_tree_get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 124 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_get(const iree_hal_hip_util_tree_t * tree,iree_host_size_t key)
```

Комментарий исходника

```
Returns the node in the tree that has a given key.

Returns NULL if the key could not be found in the tree.
```

<a id="sym-281287"></a>

## iree_hal_hip_util_tree_lower_bound

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 128 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_lower_bound(const iree_hal_hip_util_tree_t * tree,iree_host_size_t key)
```

Комментарий исходника

```
Returns the first node in the tree that has a key that is >= |key| or NULL.
```

<a id="sym-281288"></a>

## iree_hal_hip_util_tree_upper_bound

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 132 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_upper_bound(const iree_hal_hip_util_tree_t * tree,iree_host_size_t key)
```

Комментарий исходника

```
Returns the first node in the tree that has a key that is > |key| or NULL;
```

<a id="sym-281289"></a>

## iree_hal_hip_util_tree_first

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 136 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_first(const iree_hal_hip_util_tree_t * tree)
```

Комментарий исходника

```
Returns the node in the tree with the smallest |key| or NULL.
```

<a id="sym-281290"></a>

## iree_hal_hip_util_tree_last

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 140 · prototype

```
iree_hal_hip_util_tree_node_t * iree_hal_hip_util_tree_last(const iree_hal_hip_util_tree_t * tree)
```

Комментарий исходника

```
Returns the node in the tree with the largest |key| or NULL.
```

<a id="sym-281291"></a>

## iree_hal_hip_util_tree_erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/hip/util/tree.h, строка 144 · prototype

```
void iree_hal_hip_util_tree_erase(iree_hal_hip_util_tree_t * tree,iree_hal_hip_util_tree_node_t * node)
```

Комментарий исходника

```
Erases the given node from the tree.
```

<a id="sym-281292"></a>

## iree_hal_register_all_available_drivers

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/init.h, строка 25 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_register_all_available_drivers(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281293"></a>

## iree_hal_local_sync_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/registration/driver_module.h, строка 17 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_local_sync_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281294"></a>

## iree_hal_sync_device_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_device.h, строка 28 · prototype

```
void iree_hal_sync_device_params_initialize(iree_hal_sync_device_params_t * out_params)
```

Комментарий исходника

```
Initializes |out_params| to default values.
```

<a id="sym-281295"></a>

## iree_hal_sync_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_device.h, строка 34 · prototype

```
iree_status_t iree_hal_sync_device_create(iree_string_view_t identifier,const iree_hal_sync_device_params_t * params,iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a new synchronous local CPU device that performs execution inline
on threads issuing submissions. |loaders| is the set of executable
loaders that are available for loading in the device context.
```

<a id="sym-281296"></a>

## iree_hal_sync_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_driver.h, строка 22 · prototype

```
iree_status_t iree_hal_sync_driver_create(iree_string_view_t identifier,const iree_hal_sync_device_params_t * default_params,iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a new synchronous local CPU driver that creates devices that perform
execution inline on threads issuing submissions. |loaders| is the set of
executable loaders that are available for loading in each device context.
```

<a id="sym-281297"></a>

## iree_hal_sync_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_event.h, строка 17 · prototype

```
iree_status_t iree_hal_sync_event_create(iree_hal_queue_affinity_t queue_affinity,iree_hal_event_flags_t flags,iree_allocator_t host_allocator,iree_hal_event_t ** out_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-281298"></a>

## iree_hal_sync_semaphore_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_semaphore.h, строка 33 · prototype

```
void iree_hal_sync_semaphore_state_initialize(iree_hal_sync_semaphore_state_t * out_shared_state)
```

Комментарий исходника

```
Initializes state used to perform semaphore synchronization.
```

<a id="sym-281299"></a>

## iree_hal_sync_semaphore_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_semaphore.h, строка 38 · prototype

```
void iree_hal_sync_semaphore_state_deinitialize(iree_hal_sync_semaphore_state_t * shared_state)
```

Комментарий исходника

```
Deinitializes state used to perform semaphore synchronization; no semaphores
must be live with references.
```

<a id="sym-281300"></a>

## iree_hal_sync_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_semaphore.h, строка 51 · prototype

```
iree_status_t iree_hal_sync_semaphore_create(iree_hal_sync_semaphore_state_t * shared_state,uint64_t initial_value,iree_allocator_t host_allocator,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a semaphore that allows for ordering of operations on the local host.
Backed by a shared iree_notification_t in |shared_state|. Not efficient under
high contention or many simultaneous users but that's not what the
synchronous backend is intended for - if you want something efficient in the
face of hundreds or thousands of active asynchronous operations then use the
task system.
```

<a id="sym-281301"></a>

## iree_hal_sync_semaphore_multi_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_semaphore.h, строка 58 · prototype

```
iree_status_t iree_hal_sync_semaphore_multi_signal(iree_hal_sync_semaphore_state_t * shared_state,const iree_hal_semaphore_list_t semaphore_list)
```

Комментарий исходника

```
Performs a signal of a list of semaphores.
The semaphores will transition to their new values (nearly) atomically and
batching up signals will reduce synchronization overhead.
```

<a id="sym-281302"></a>

## iree_hal_sync_semaphore_multi_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_sync/sync_semaphore.h, строка 65 · prototype

```
iree_status_t iree_hal_sync_semaphore_multi_wait(iree_hal_sync_semaphore_state_t * shared_state,iree_hal_wait_mode_t wait_mode,const iree_hal_semaphore_list_t semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Комментарий исходника

```
Performs a multi-wait on one or more semaphores.
Returns IREE_STATUS_DEADLINE_EXCEEDED if the wait does not complete before
|timeout| elapses.
```

<a id="sym-281303"></a>

## iree_hal_local_task_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/registration/driver_module.h, строка 17 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_local_task_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281304"></a>

## iree_hal_task_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_command_buffer.h, строка 21 · prototype

```
iree_status_t iree_hal_task_command_buffer_create(iree_hal_allocator_t * device_allocator,iree_task_scope_t * scope,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281305"></a>

## iree_hal_task_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_command_buffer.h, строка 30 · prototype

```
bool iree_hal_task_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a task system command buffer.
```

<a id="sym-281306"></a>

## iree_hal_task_command_buffer_issue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_command_buffer.h, строка 49 · prototype

```
iree_status_t iree_hal_task_command_buffer_issue(iree_hal_command_buffer_t * command_buffer,iree_hal_task_queue_state_t * queue_state,iree_task_t * retire_task,iree_arena_allocator_t * arena,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Issues a recorded command buffer using the serial |queue_state|.
|queue_state| is used to track the synchronization scope of the queue from
prior commands such as signaled events and will be mutated as events are
reset or new events are signaled.

|retire_task| will be scheduled once all commands issued from the command
buffer retire and can be used as a fence point.

Any new tasks that are allocated as part of the issue operation (such as
barrier tasks to handle event synchronization) will be acquired from |arena|.
The lifetime of |arena| must be at least that of |retire_task| ensuring that
all of the allocated commands issued have completed and their memory in the
arena can be recycled.

|pending_submission| will receive the ready list of commands and must be
submitted to the executor (or discarded on failure) by the caller.
```

<a id="sym-281307"></a>

## iree_hal_task_device_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_device.h, строка 31 · prototype

```
void iree_hal_task_device_params_initialize(iree_hal_task_device_params_t * out_params)
```

Комментарий исходника

```
Initializes |out_params| to default values.
```

<a id="sym-281308"></a>

## iree_hal_task_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_device.h, строка 44 · prototype

```
iree_status_t iree_hal_task_device_create(iree_string_view_t identifier,const iree_hal_task_device_params_t * params,iree_host_size_t queue_count,iree_task_executor_t * const * queue_executors,iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a new iree/task/-based local CPU device that uses task executors for
scheduling tasks.

|queue_count| specifies the number of logical device queues exposed to
programs with one entry in |queue_executors| providing the scheduling scope.
Multiple queues may share the same executor. When multiple executors are used
queries for device capabilities will always report from the first.

|loaders| is the set of executable loaders that are available for loading in
the device context. The loaders are retained for the lifetime of the device.
```

<a id="sym-281309"></a>

## iree_hal_task_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_driver.h, строка 30 · prototype

```
iree_status_t iree_hal_task_driver_create(iree_string_view_t identifier,const iree_hal_task_device_params_t * default_params,iree_host_size_t queue_count,iree_task_executor_t * const * queue_executors,iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a new iree/task/-based local CPU driver that creates devices sharing
the provided executors for scheduling tasks.

|queue_count| specifies the number of logical device queues exposed to
programs with one entry in |queue_executors| providing the scheduling scope.
Multiple queues may share the same executor. When multiple executors are used
queries for device capabilities will always report from the first.

|loaders| is the set of executable loaders that are available for loading in
the device context. The loaders are retained for the lifetime of the device.
```

<a id="sym-281310"></a>

## iree_hal_task_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_event.h, строка 17 · prototype

```
iree_status_t iree_hal_task_event_create(iree_hal_queue_affinity_t queue_affinity,iree_hal_event_flags_t flags,iree_allocator_t host_allocator,iree_hal_event_t ** out_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-281311"></a>

## iree_hal_task_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 67 · prototype

```
void iree_hal_task_queue_initialize(iree_string_view_t identifier,iree_hal_queue_affinity_t affinity,iree_task_scope_flags_t scope_flags,iree_task_executor_t * executor,iree_arena_block_pool_t * small_block_pool,iree_arena_block_pool_t * large_block_pool,iree_hal_allocator_t * device_allocator,iree_hal_task_queue_t * out_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-281312"></a>

## iree_hal_task_queue_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 76 · prototype

```
void iree_hal_task_queue_deinitialize(iree_hal_task_queue_t * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-281313"></a>

## iree_hal_task_queue_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 78 · prototype

```
void iree_hal_task_queue_trim(iree_hal_task_queue_t * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-281314"></a>

## iree_hal_task_queue_submit_barrier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 80 · prototype

```
iree_status_t iree_hal_task_queue_submit_barrier(iree_hal_task_queue_t * queue,iree_hal_semaphore_list_t wait_semaphores,iree_hal_semaphore_list_t signal_semaphores)
```

Реализация для этой записи пока не установлена.

<a id="sym-281315"></a>

## iree_hal_task_queue_submit_commands

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 84 · prototype

```
iree_status_t iree_hal_task_queue_submit_commands(iree_hal_task_queue_t * queue,iree_host_size_t batch_count,const iree_hal_task_submission_batch_t * batches)
```

Реализация для этой записи пока не установлена.

<a id="sym-281316"></a>

## iree_hal_task_queue_submit_callback

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 88 · prototype

```
iree_status_t iree_hal_task_queue_submit_callback(iree_hal_task_queue_t * queue,iree_hal_semaphore_list_t wait_semaphores,iree_hal_semaphore_list_t signal_semaphores,iree_host_size_t resource_count,iree_hal_resource_t * const * resources,iree_task_call_closure_t callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-281317"></a>

## iree_hal_task_queue_submit_host_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 94 · prototype

```
iree_status_t iree_hal_task_queue_submit_host_call(iree_hal_task_queue_t * queue,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,iree_hal_semaphore_list_t wait_semaphores,iree_hal_semaphore_list_t signal_semaphores,iree_hal_host_call_t call,const uint64_t args[4],iree_hal_host_call_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281318"></a>

## iree_hal_task_queue_wait_idle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue.h, строка 101 · prototype

```
iree_status_t iree_hal_task_queue_wait_idle(iree_hal_task_queue_t * queue,iree_timeout_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-281319"></a>

## iree_hal_task_queue_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue_state.h, строка 30 · prototype

```
void iree_hal_task_queue_state_initialize(iree_hal_task_queue_state_t * out_queue_state)
```

Комментарий исходника

```
Initializes queue state with the given |identifier| used to annotate tasks
submitted to the queue.
```

<a id="sym-281320"></a>

## iree_hal_task_queue_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_queue_state.h, строка 34 · prototype

```
void iree_hal_task_queue_state_deinitialize(iree_hal_task_queue_state_t * queue_state)
```

Комментарий исходника

```
Deinitializes queue state and cleans up any tracking intermediates.
```

<a id="sym-281321"></a>

## iree_hal_task_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_semaphore.h, строка 25 · prototype

```
iree_status_t iree_hal_task_semaphore_create(iree_event_pool_t * event_pool,uint64_t initial_value,iree_allocator_t host_allocator,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a semaphore that integrates with the task system to allow for
pipelined wait and signal operations.
```

<a id="sym-281322"></a>

## iree_hal_task_semaphore_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_semaphore.h, строка 30 · prototype

```
bool iree_hal_task_semaphore_isa(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Returns true if |semaphore| is a task system semaphore.
```

<a id="sym-281323"></a>

## iree_hal_task_semaphore_enqueue_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_semaphore.h, строка 37 · prototype

```
iree_status_t iree_hal_task_semaphore_enqueue_timepoint(iree_hal_semaphore_t * semaphore,uint64_t minimum_value,iree_task_t * issue_task,iree_arena_allocator_t * arena,iree_task_submission_t * submission)
```

Комментарий исходника

```
Reserves a new timepoint in the timeline for the given minimum payload value.
|issue_task| will wait until the timeline semaphore is signaled to at least
|minimum_value| before proceeding, with a possible wait task generated and
appended to the |submission|. Allocations for any intermediates will be made
from |arena| whose lifetime must be tied to the submission.
```

<a id="sym-281324"></a>

## iree_hal_task_semaphore_multi_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/local_task/task_semaphore.h, строка 45 · prototype

```
iree_status_t iree_hal_task_semaphore_multi_wait(iree_hal_wait_mode_t wait_mode,const iree_hal_semaphore_list_t semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags,iree_event_pool_t * event_pool,iree_arena_block_pool_t * block_pool)
```

Комментарий исходника

```
Performs a multi-wait on one or more semaphores.
Returns IREE_STATUS_DEADLINE_EXCEEDED if the wait does not complete before
|deadline_ns| elapses.
```

<a id="sym-281325"></a>

## iree_hal_metal_device_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/api.h, строка 81 · prototype

```
void iree_hal_metal_device_params_initialize(iree_hal_metal_device_params_t * out_params)
```

Комментарий исходника

```
Initializes |out_params| to default values.
```

<a id="sym-281326"></a>

## iree_hal_metal_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/api.h, строка 92 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_metal_driver_create(iree_string_view_t identifier,const iree_hal_metal_device_params_t * device_params,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a Metal HAL driver, from which devices can be created with the given
|device_params|.

|out_driver| must be released by the caller (see iree_hal_driver_release).
```

<a id="sym-281327"></a>

## iree_hal_metal_builtin_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/builtin_executables.h, строка 41 · prototype

```
iree_status_t iree_hal_metal_builtin_executable_create(id<MTLDevice> device,iree_allocator_t host_allocator,iree_hal_metal_builtin_executable_t ** out_executable)
```

Комментарий исходника

```
Creates builtin executables for polyfill features not directly supported by
Metal API.
```

<a id="sym-281328"></a>

## iree_hal_metal_builtin_executable_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/builtin_executables.h, строка 45 · prototype

```
void iree_hal_metal_builtin_executable_destroy(iree_hal_metal_builtin_executable_t * executable)
```

Реализация для этой записи пока не установлена.

<a id="sym-281329"></a>

## iree_hal_metal_builtin_executable_fill_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/builtin_executables.h, строка 52 · prototype

```
iree_status_t iree_hal_metal_builtin_executable_fill_buffer(const iree_hal_metal_builtin_executable_t * executable,id<MTLComputeCommandEncoder> encoder,id<MTLBuffer> target_buffer,iree_device_size_t target_offset,iree_device_size_t length,uint32_t pattern)
```

Комментарий исходника

```
Fills the |target_buffer| at the given |target_offset| of |length| with
|pattern| using builtin executables dispatched via |encoder|.

Under the hood, this will record all necessary commands to bind kernel
objects and buffer resources, and the perform dispatch.
```

<a id="sym-281330"></a>

## iree_hal_metal_builtin_executable_copy_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/builtin_executables.h, строка 63 · prototype

```
iree_status_t iree_hal_metal_builtin_executable_copy_buffer(const iree_hal_metal_builtin_executable_t * executable,id<MTLComputeCommandEncoder> encoder,id<MTLBuffer> source_buffer,iree_device_size_t source_offset,id<MTLBuffer> target_buffer,iree_device_size_t target_offset,iree_device_size_t length)
```

Комментарий исходника

```
Copies the |source_buffer| at |source_offset| to the |target_buffer| at
|target_offset| of |length| using builtin executables dispatched via
|encoder|.

Under the hood, this will record all necessary commands to bind kernel
objects and buffer resources, and the perform dispatch.
```

<a id="sym-281331"></a>

## iree_hal_metal_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/direct_allocator.h, строка 28 · prototype

```
iree_status_t iree_hal_metal_allocator_create(iree_hal_device_t * parent_device,id<MTLDevice> device,id<MTLCommandQueue> queue,iree_hal_metal_resource_hazard_tracking_mode_t resource_tracking_mode,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a straightforward Metal allocator from the given |device| that
performs allocations separately without caching or suballocation.

On macOS, we additionally need the command queue to encode commands to make
buffer contents visible to the CPU for managed storage type.

|out_allocator| must be released by the caller (see
iree_hal_allocator_release).
```

<a id="sym-281332"></a>

## iree_hal_metal_allocator_command_queue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/direct_allocator.h, строка 39 · prototype

```
id<MTLCommandQueue> iree_hal_metal_allocator_command_queue(const iree_hal_allocator_t * allocator)
```

Комментарий исходника

```
Returns the underlying MetalCommandQueue associated with the given
|allocator|.
```

<a id="sym-281333"></a>

## iree_hal_metal_direct_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/direct_command_buffer.h, строка 39 · prototype

```
iree_status_t iree_hal_metal_direct_command_buffer_create(iree_hal_device_t * device,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_host_size_t binding_capacity,iree_hal_metal_command_buffer_resource_reference_mode_t resource_reference_mode,id<MTLCommandQueue> queue,iree_arena_block_pool_t * block_pool,iree_hal_metal_staging_buffer_t * staging_buffer,iree_hal_metal_builtin_executable_t * builtin_executable,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a Metal command buffer that directly records into a MTLCommandBuffer.
Such command buffers are one shot--they can only be submitted once.

The command buffer would have the given |mode| and be recorded and submitted
to the given |queue|.

|block_pool| will be used for internal allocations and retaining copies of
input data until reset.

|staging_buffer| is used for recording argument buffers and uploading source
buffer data for buffer updates.

|builtin_executables| are used for polyfilling fill/copy/update buffers that
are not directly supported by Metal APIs.

|out_command_buffer| must be released by the caller (see
iree_hal_command_buffer_release).
```

<a id="sym-281334"></a>

## iree_hal_metal_direct_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/direct_command_buffer.h, строка 52 · prototype

```
bool iree_hal_metal_direct_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a direct Metal command buffer.
```

<a id="sym-281335"></a>

## iree_hal_metal_direct_command_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/direct_command_buffer.h, строка 57 · prototype

```
id<MTLCommandBuffer> iree_hal_metal_direct_command_buffer_handle(const iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns the underlying Metal command buffer handle for the given
|command_buffer|.
```

<a id="sym-281336"></a>

## iree_hal_metal_executable_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/executable.h, строка 85 · prototype

```
iree_status_t iree_hal_metal_executable_infer_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format of the executable and calculates its total size.
If executable_data.data_length is 0 attempts to infer size from the data.
Returns the canonical format string and total size of the executable data.
```

<a id="sym-281337"></a>

## iree_hal_metal_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/executable.h, строка 102 · prototype

```
iree_status_t iree_hal_metal_executable_create(id<MTLDevice> device,const iree_hal_executable_params_t * executable_params,iree_allocator_t host_allocator,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Creates a Metal kernel library as an IREE executable. The Metal library may
contain several kernel functions that can be extracted along with the
associated block size.

Metal represents compute kernels as MTLFunctions. MTLLibrary is just an
allocation of MTLFunctions. One creates a MTLComputePipelineState from a
MTLFunction and uses the pipeline state for creating compute pipelines.
This class bundles all the necessary Metal objects for getting pipeline state
objects for a compute kernel.

|out_executable| must be released by the caller (see
iree_hal_executable_release).
```

<a id="sym-281338"></a>

## iree_hal_metal_executable_lookup_pipeline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/executable.h, строка 107 · prototype

```
iree_status_t iree_hal_metal_executable_lookup_pipeline(const iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_metal_pipeline_t ** out_pipeline)
```

Комментарий исходника

```
Returns the function launch parameters for the given |entry_point|.
```

<a id="sym-281339"></a>

## iree_hal_metal_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/metal_buffer.h, строка 22 · prototype

```
iree_status_t iree_hal_metal_buffer_wrap(iree_hal_buffer_placement_t placement,id<MTLCommandQueue> queue,id<MTLBuffer> metal_buffer,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_buffer_release_callback_t release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps a Metal allocation in an iree_hal_buffer_t by retaining |metal_buffer|.

|out_buffer| must be released by the caller (see iree_hal_buffer_release).
```

<a id="sym-281340"></a>

## iree_hal_metal_buffer_is_external

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/metal_buffer.h, строка 36 · prototype

```
bool iree_hal_metal_buffer_is_external(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns true if the buffer was wrapped from an external handle instead of
allocated by the HAL allocator.
```

<a id="sym-281341"></a>

## iree_hal_metal_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/metal_buffer.h, строка 39 · prototype

```
id<MTLBuffer> iree_hal_metal_buffer_handle(const iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Returns the underlying Metal buffer handle for the given |buffer|.
```

<a id="sym-281342"></a>

## iree_hal_metal_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/metal_device.h, строка 24 · prototype

```
iree_status_t iree_hal_metal_device_create(iree_string_view_t identifier,const iree_hal_metal_device_params_t * params,id<MTLDevice> device,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a Metal device by wrapping |device| from the given |driver| with the
specific |params|.

|out_device| must be released by the caller (see iree_hal_device_release).
```

<a id="sym-281343"></a>

## iree_hal_metal_device_params

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/metal_device.h, строка 30 · prototype

```
const iree_hal_metal_device_params_t * iree_hal_metal_device_params(const iree_hal_device_t * device)
```

Комментарий исходника

```
Returns the parameters used for creating the device.
```

<a id="sym-281344"></a>

## iree_hal_metal_nop_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/nop_executable_cache.h, строка 25 · prototype

```
iree_status_t iree_hal_metal_nop_executable_cache_create(id<MTLDevice> device,iree_string_view_t identifier,iree_allocator_t host_allocator,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates a no-op executable cache that does not cache at all.
This is useful to isolate pipeline caching behavior and verify compilation
behavior.

|out_executable_cache| must be released by the caller (see
iree_hal_executable_cache_release).
```

<a id="sym-281345"></a>

## iree_hal_metal_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/registration/driver_module.h, строка 18 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_metal_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281346"></a>

## iree_hal_metal_shared_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/shared_event.h, строка 26 · prototype

```
iree_status_t iree_hal_metal_shared_event_create(id<MTLDevice> device,uint64_t initial_value,MTLSharedEventListener * listener,iree_allocator_t host_allocator,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a Metal shared event with the given |initial_value| to implement an
IREE semaphore.

|listener| is used for dispatching notifications for async execution.

|out_semaphore| must be released by the caller (see
iree_hal_semaphore_release).
```

<a id="sym-281347"></a>

## iree_hal_metal_shared_event_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/shared_event.h, строка 32 · prototype

```
bool iree_hal_metal_shared_event_isa(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Returns true if |semaphore| is a Metal shared event.
```

<a id="sym-281348"></a>

## iree_hal_metal_shared_event_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/shared_event.h, строка 35 · prototype

```
id<MTLSharedEvent> iree_hal_metal_shared_event_handle(const iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Returns the underlying Metal shared event handle for the given |semaphore|.
```

<a id="sym-281349"></a>

## iree_hal_metal_shared_event_multi_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/shared_event.h, строка 40 · prototype

```
iree_status_t iree_hal_metal_shared_event_multi_wait(iree_hal_wait_mode_t wait_mode,const iree_hal_semaphore_list_t * semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Комментарий исходника

```
Waits on the shared events in the given |semaphore_list| according to the
|wait_mode| before |timeout|.
```

<a id="sym-281350"></a>

## iree_hal_metal_staging_buffer_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 58 · prototype

```
uint32_t offset iree_hal_metal_staging_buffer_t::IREE_GUARDED_BY(offset_mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
Current write offset of the device buffer.
```

<a id="sym-281351"></a>

## iree_hal_metal_staging_buffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 68 · prototype

```
iree_status_t iree_hal_metal_staging_buffer_initialize(id<MTLDevice> device,iree_host_size_t buffer_capacity,iree_hal_metal_staging_buffer_t * out_staging_buffer)
```

Комментарий исходника

```
Initializes |out_staging_buffer| with the given |buffer_capacity|.
```

<a id="sym-281352"></a>

## iree_hal_metal_staging_buffer_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 72 · prototype

```
void iree_hal_metal_staging_buffer_deinitialize(iree_hal_metal_staging_buffer_t * staging_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281353"></a>

## iree_hal_metal_staging_buffer_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 77 · prototype

```
iree_status_t iree_hal_metal_staging_buffer_reserve(iree_hal_metal_staging_buffer_t * staging_buffer,iree_host_size_t length,iree_host_size_t alignment,iree_byte_span_t * out_reservation,uint32_t * out_offset)
```

Комментарий исходника

```
Reserves |length| bytes from the staging buffer and returns a pointer to it
in |out_reservation|.
```

<a id="sym-281354"></a>

## iree_hal_metal_staging_buffer_append

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 83 · prototype

```
iree_status_t iree_hal_metal_staging_buffer_append(iree_hal_metal_staging_buffer_t * staging_buffer,iree_const_byte_span_t source,iree_host_size_t alignment,uint32_t * out_offset)
```

Комментарий исходника

```
Appends |data| of |length| bytes to the staging buffer.
```

<a id="sym-281355"></a>

## iree_hal_metal_staging_buffer_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 89 · prototype

```
void iree_hal_metal_staging_buffer_reset(iree_hal_metal_staging_buffer_t * staging_buffer)
```

Комментарий исходника

```
Resets the staging buffer to discard all its contents.
```

<a id="sym-281356"></a>

## iree_hal_metal_staging_buffer_increase_command_buffer_refcount

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 93 · prototype

```
void iree_hal_metal_staging_buffer_increase_command_buffer_refcount(iree_hal_metal_staging_buffer_t * staging_buffer)
```

Комментарий исходника

```
Increases the command buffer using this staging buffer by one.
```

<a id="sym-281357"></a>

## iree_hal_metal_staging_buffer_decrease_command_buffer_refcount

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/metal/staging_buffer.h, строка 98 · prototype

```
void iree_hal_metal_staging_buffer_decrease_command_buffer_refcount(iree_hal_metal_staging_buffer_t * staging_buffer)
```

Комментарий исходника

```
Decreases the command buffer using this staging buffer by one, which may
trigger reclaiming of resources.
```

<a id="sym-281358"></a>

## iree_hal_null_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/allocator.h, строка 18 · prototype

```
iree_status_t iree_hal_null_allocator_create(iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a {Null} buffer allocator used for persistent allocations.
```

<a id="sym-281359"></a>

## iree_hal_null_device_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/api.h, строка 31 · prototype

```
IREE_API_EXPORT void iree_hal_null_device_options_initialize(iree_hal_null_device_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to default values.
```

<a id="sym-281360"></a>

## iree_hal_null_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/api.h, строка 41 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_null_device_create(iree_string_view_t identifier,const iree_hal_null_device_options_t * options,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a {Null} HAL device with the given |options|.

The provided |identifier| will be used by programs to distinguish the device
type from other HAL implementations. If compiling programs with the IREE
compiler this must match the value used by `IREE::HAL::TargetDevice`.

|out_device| must be released by the caller (see iree_hal_device_release).
```

<a id="sym-281361"></a>

## iree_hal_null_driver_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/api.h, строка 62 · prototype

```
IREE_API_EXPORT void iree_hal_null_driver_options_initialize(iree_hal_null_driver_options_t * out_options)
```

Комментарий исходника

```
Initializes the given |out_options| with default driver creation options.
```

<a id="sym-281362"></a>

## iree_hal_null_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/api.h, строка 73 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_null_driver_create(iree_string_view_t identifier,const iree_hal_null_driver_options_t * options,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a {Null} HAL driver with the given |options|, from which {Null}
devices can be enumerated and created with specific parameters.

The provided |identifier| will be used by programs to distinguish the device
type from other HAL implementations. If compiling programs with the IREE
compiler this must match the value used by IREE::HAL::TargetDevice.

|out_driver| must be released by the caller (see iree_hal_driver_release).
```

<a id="sym-281363"></a>

## iree_hal_null_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/buffer.h, строка 18 · prototype

```
iree_status_t iree_hal_null_buffer_wrap(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree_hal_buffer_release_callback_t release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps a {Null} allocation in an iree_hal_buffer_t.
```

<a id="sym-281364"></a>

## iree_hal_null_channel_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/channel.h, строка 18 · prototype

```
iree_status_t iree_hal_null_channel_create(iree_hal_channel_params_t params,iree_allocator_t host_allocator,iree_hal_channel_t ** out_channel)
```

Комментарий исходника

```
Creates a {Null} HAL collective channel using the given |params|.
```

<a id="sym-281365"></a>

## iree_hal_null_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/command_buffer.h, строка 18 · prototype

```
iree_status_t iree_hal_null_command_buffer_create(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates {Null} command buffer.
```

<a id="sym-281366"></a>

## iree_hal_null_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/command_buffer.h, строка 26 · prototype

```
bool iree_hal_null_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a {Null} command buffer.
```

<a id="sym-281367"></a>

## iree_hal_null_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/event.h, строка 18 · prototype

```
iree_status_t iree_hal_null_event_create(iree_hal_queue_affinity_t queue_affinity,iree_hal_event_flags_t flags,iree_allocator_t host_allocator,iree_hal_event_t ** out_event)
```

Комментарий исходника

```
WIP API and may change. Mostly ignored for now.
```

<a id="sym-281368"></a>

## iree_hal_null_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/executable.h, строка 21 · prototype

```
iree_status_t iree_hal_null_executable_create(const iree_hal_executable_params_t * executable_params,iree_allocator_t host_allocator,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Creates a {Null} executable from a binary in memory. Each executable may
contain multiple entry points and be composed of several modules presented to
the HAL as a single instance. See iree_hal_executable_params_t for more
information about the lifetime of the resources referenced within.
```

<a id="sym-281369"></a>

## iree_hal_null_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/executable_cache.h, строка 23 · prototype

```
iree_status_t iree_hal_null_executable_cache_create(iree_string_view_t identifier,iree_allocator_t host_allocator,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates a no-op executable cache that does not cache at all.
This is useful to isolate pipeline caching behavior and verify compilation
behavior.

TODO(null): retain any shared resources (like device handles and symbols)
that are needed to create executables.
```

<a id="sym-281370"></a>

## iree_hal_null_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/registration/driver_module.h, строка 18 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_null_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281371"></a>

## iree_hal_null_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/null/semaphore.h, строка 19 · prototype

```
iree_status_t iree_hal_null_semaphore_create(iree_hal_queue_affinity_t queue_affinity,uint64_t initial_value,iree_hal_semaphore_flags_t flags,iree_allocator_t host_allocator,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a {Null} semaphore used for ordering queue operations and
synchronizing between host/device and device/device.
```

<a id="sym-281372"></a>

## VK_DEFINE_HANDLE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 46 · prototype

```
VK_DEFINE_HANDLE(VkInstance)
```

[Одноимённые определения макроса](macros.md#macro-2018)

<a id="sym-281373"></a>

## VK_DEFINE_HANDLE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 47 · prototype

```
VK_DEFINE_HANDLE(VkPhysicalDevice)
```

[Одноимённые определения макроса](macros.md#macro-2018)

<a id="sym-281374"></a>

## VK_DEFINE_HANDLE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 48 · prototype

```
VK_DEFINE_HANDLE(VkDevice)
```

[Одноимённые определения макроса](macros.md#macro-2018)

<a id="sym-281375"></a>

## VK_DEFINE_NON_DISPATCHABLE_HANDLE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 49 · prototype

```
VK_DEFINE_NON_DISPATCHABLE_HANDLE(VkDeviceMemory)
```

[Одноимённые определения макроса](macros.md#macro-2019)

<a id="sym-281376"></a>

## VK_DEFINE_NON_DISPATCHABLE_HANDLE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 50 · prototype

```
VK_DEFINE_NON_DISPATCHABLE_HANDLE(VkBuffer)
```

[Одноимённые определения макроса](macros.md#macro-2019)

<a id="sym-281377"></a>

## VK_DEFINE_NON_DISPATCHABLE_HANDLE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 51 · prototype

```
VK_DEFINE_NON_DISPATCHABLE_HANDLE(VkSemaphore)
```

[Одноимённые определения макроса](macros.md#macro-2019)

<a id="sym-281378"></a>

## iree_hal_vulkan_query_extensibility_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 149 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_query_extensibility_set(iree_hal_vulkan_features_t requested_features,iree_hal_vulkan_extensibility_set_t set,iree_host_size_t string_capacity,iree_host_size_t * out_string_count,const char ** out_string_values)
```

Комментарий исходника

```
Queries the names of the Vulkan layers and extensions used for a given set of
IREE |requested_features|. All devices used by IREE must have the required
layers and extensions as defined by these sets. Optional layers and
extensions will be used when needed and otherwise have fallbacks for when
they are not available.

Instance extensions should be enabled on VkInstances passed to
|iree_hal_vulkan_driver_create_using_instance| and device extensions should
be enabled on VkDevices passed to |iree_hal_vulkan_driver_wrap_device|.

|string_capacity| defines the number of elements available in
|out_string_values| and |out_string_count| will be set with the actual number
of strings returned. If |string_capacity| is too small then
IREE_STATUS_OUT_OF_RANGE will be returned with the required capacity in
|out_string_count|. To only query the required capacity then
|out_string_values| may be passed as NULL.

The returned strings originate from the _EXTENSION_NAME Vulkan macros
(such as 'VK_KHR_GET_PHYSICAL_DEVICE_PROPERTIES_2_EXTENSION_NAME') and have a
lifetime matching whatever module they are defined in.
```

<a id="sym-281379"></a>

## iree_hal_vulkan_syms_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 168 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_syms_create(void * vkGetInstanceProcAddr_fn,iree_allocator_t host_allocator,iree_hal_vulkan_syms_t ** out_syms)
```

Комментарий исходника

```
Loads Vulkan functions by invoking |vkGetInstanceProcAddr|.

|vkGetInstanceProcAddr| can be obtained in whatever way suites the calling
application, such as via `dlsym` or `GetProcAddress` when dynamically
loading Vulkan, or `reinterpret_cast<void*>(&vkGetInstanceProcAddr)` when
statically linking Vulkan.

|out_syms| must be released by the caller.
```

<a id="sym-281380"></a>

## iree_hal_vulkan_syms_create_from_system_loader

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 177 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_syms_create_from_system_loader(iree_allocator_t host_allocator,iree_hal_vulkan_syms_t ** out_syms)
```

Комментарий исходника

```
Loads Vulkan functions from the Vulkan loader.
This will look for a Vulkan loader on the system (like libvulkan.so) and
dlsym the functions from that.

|out_syms| must be released by the caller with iree_hal_vulkan_syms_release.
```

<a id="sym-281381"></a>

## iree_hal_vulkan_syms_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 181 · prototype

```
IREE_API_EXPORT void iree_hal_vulkan_syms_retain(iree_hal_vulkan_syms_t * syms)
```

Комментарий исходника

```
Retains the given |syms| for the caller.
```

<a id="sym-281382"></a>

## iree_hal_vulkan_syms_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 184 · prototype

```
IREE_API_EXPORT void iree_hal_vulkan_syms_release(iree_hal_vulkan_syms_t * syms)
```

Комментарий исходника

```
Releases the given |syms| from the caller.
```

<a id="sym-281383"></a>

## iree_hal_vulkan_device_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 218 · prototype

```
IREE_API_EXPORT void iree_hal_vulkan_device_options_initialize(iree_hal_vulkan_device_options_t * out_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-281384"></a>

## iree_hal_vulkan_wrap_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 250 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_wrap_device(iree_string_view_t identifier,const iree_hal_vulkan_device_options_t * options,const iree_hal_vulkan_syms_t * instance_syms,VkInstance instance,VkPhysicalDevice physical_device,VkDevice logical_device,const iree_hal_vulkan_queue_set_t * compute_queue_set,const iree_hal_vulkan_queue_set_t * transfer_queue_set,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a Vulkan HAL device that wraps an existing VkDevice.

HAL devices created in this way may share Vulkan resources and synchronize
within the same physical VkPhysicalDevice and logical VkDevice directly.

|logical_device| is expected to have been created with all extensions
returned by |iree_hal_vulkan_get_extensions| and
IREE_HAL_DRIVERS_VULKAN_DEVICE_REQUIRED using the features provided during
driver creation.

|instance_syms| must have at least the instance-specific functions resolved
and device symbols will be queried from |logical_device| as needed.

The device will schedule commands against the queues in
|compute_queue_set| and (if set) |transfer_queue_set|.

Applications may choose how these queues are created and selected in order
to control how commands submitted by this device are prioritized and
scheduled. For example, a low priority queue could be provided to one IREE
device for background processing or a high priority queue could be provided
for latency-sensitive processing.

Dedicated compute queues (no graphics capabilities) are preferred within
|compute_queue_set|, if they are available.
Similarly, dedicated transfer queues (no compute or graphics) are preferred
within |transfer_queue_set|.
The queue sets can be the same.

|out_device| must be released by the caller (see |iree_hal_device_release|).
```

<a id="sym-281385"></a>

## iree_hal_vulkan_driver_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 286 · prototype

```
IREE_API_EXPORT void iree_hal_vulkan_driver_options_initialize(iree_hal_vulkan_driver_options_t * out_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-281386"></a>

## iree_hal_vulkan_driver_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 292 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_driver_create(iree_string_view_t identifier,const iree_hal_vulkan_driver_options_t * options,iree_hal_vulkan_syms_t * syms,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a Vulkan HAL driver that manages its own VkInstance.

|out_driver| must be released by the caller (see |iree_hal_driver_release|).
```

<a id="sym-281387"></a>

## iree_hal_vulkan_driver_create_using_instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 305 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_driver_create_using_instance(iree_string_view_t identifier,const iree_hal_vulkan_driver_options_t * options,iree_hal_vulkan_syms_t * instance_syms,VkInstance instance,iree_allocator_t host_allocator,iree_hal_driver_t ** out_driver)
```

Комментарий исходника

```
Creates a Vulkan HAL driver that shares an existing VkInstance.

|instance| is expected to have been created with all extensions returned by
the instance-specific |iree_hal_vulkan_query_extensibility_set| queries.

|instance| must remain valid for the life of |out_driver| and |out_driver|
itself must be released by the caller (see |iree_hal_driver_release|).
```

<a id="sym-281388"></a>

## iree_hal_vulkan_allocated_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 322 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_allocated_buffer_handle(iree_hal_buffer_t * allocated_buffer,VkDeviceMemory * out_memory,VkBuffer * out_handle)
```

Комментарий исходника

```
TODO(benvanik): make this safer (dyn_cast-like, lookup allocated buffer).
Returns the backing device memory and logical buffer handle of a HAL buffer
managed by the Vulkan HAL. Invalid to call on any buffer but a base allocated
Vulkan HAL buffer.

NOTE: |out_memory| will be VK_NULL_HANDLE in cases where sparse residency is
used.
```

<a id="sym-281389"></a>

## iree_hal_vulkan_semaphore_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/api.h, строка 334 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_semaphore_handle(iree_hal_semaphore_t * semaphore,VkSemaphore * out_handle)
```

Комментарий исходника

```
EXPERIMENTAL: need to rework semaphores to track resources. Until then this
may be returning something not all semaphores we work with can handle. It
also assumes the semaphore is a timeline semaphore and that may not be the
case on imported semaphores.
```

<a id="sym-281390"></a>

## iree_hal_vulkan_find_memory_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/base_buffer.h, строка 71 · prototype

```
iree_status_t iree_hal_vulkan_find_memory_type(const VkPhysicalDeviceProperties * device_props,const VkPhysicalDeviceMemoryProperties * memory_props,const iree_hal_buffer_params_t * IREE_RESTRICT params,uint32_t allowed_type_indices,uint32_t * out_memory_type_index)
```

Комментарий исходника

```
Finds the memory type that satisfies the required and preferred buffer
|params| and returns it in |out_memory_type_index|. Only memory types present
in |allowed_type_indices| will be returned. Fails if no memory type satisfies
the requirements.
```

<a id="sym-281391"></a>

## iree_hal_vulkan_populate_memory_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/base_buffer.h, строка 79 · prototype

```
iree_status_t iree_hal_vulkan_populate_memory_types(const VkPhysicalDeviceProperties * device_props,const VkPhysicalDeviceMemoryProperties * memory_props,iree_hal_vulkan_memory_types_t * out_memory_types)
```

Комментарий исходника

```
Queries the underlying Vulkan implementation to decide which memory type
should be used for particular operations.
```

<a id="sym-281392"></a>

## iree_hal_vulkan_query_memory_heaps

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/base_buffer.h, строка 85 · prototype

```
iree_status_t iree_hal_vulkan_query_memory_heaps(const VkPhysicalDeviceProperties * device_props,const VkPhysicalDeviceMemoryProperties * memory_props,const iree_hal_vulkan_memory_types_t * memory_types,iree_host_size_t capacity,iree_hal_allocator_memory_heap_t * IREE_RESTRICT heaps,iree_host_size_t * IREE_RESTRICT out_count)
```

Комментарий исходника

```
Common implementation of iree_hal_allocator_query_memory_heaps.
```

<a id="sym-281393"></a>

## iree_hal_vulkan_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/base_buffer.h, строка 111 · function

```
VkBuffer iree_hal_vulkan_buffer_handle(iree_hal_buffer_t * buffer)
```

AST · строки 111–117

```
113 Возвращает buffer ? ((iree_hal_vulkan_base_buffer_t*) iree_hal_buffer_allocated_buffer(buffer)) ->handle : VK_NULL_HANDLE
```

<a id="sym-281394"></a>

## iree::hal::vulkan::BuiltinExecutables::BuiltinExecutables

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/builtin_executables.h, строка 33 · prototype

```
iree::hal::vulkan::BuiltinExecutables::BuiltinExecutables(VkDeviceHandle * logical_device)
```

Реализация для этой записи пока не установлена.

<a id="sym-281395"></a>

## iree::hal::vulkan::BuiltinExecutables::~BuiltinExecutables

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/builtin_executables.h, строка 34 · prototype

```
iree::hal::vulkan::BuiltinExecutables::~BuiltinExecutables()
```

Реализация для этой записи пока не установлена.

<a id="sym-281396"></a>

## iree::hal::vulkan::BuiltinExecutables::syms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/builtin_executables.h, строка 36 · function

```
const ref_ptr<DynamicSymbols> & iree::hal::vulkan::BuiltinExecutables::syms() const
```

Возвращает результат logical_device_->syms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–38

```
37 Возвращает logical_device_->syms()
```

<a id="sym-281397"></a>

## iree::hal::vulkan::BuiltinExecutables::InitializeExecutables

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/builtin_executables.h, строка 40 · prototype

```
iree_status_t iree::hal::vulkan::BuiltinExecutables::InitializeExecutables()
```

Реализация для этой записи пока не установлена.

<a id="sym-281398"></a>

## iree::hal::vulkan::BuiltinExecutables::FillBufferUnaligned

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/builtin_executables.h, строка 46 · prototype

```
iree_status_t iree::hal::vulkan::BuiltinExecutables::FillBufferUnaligned(VkCommandBuffer command_buffer,DescriptorSetArena * descriptor_set_arena,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,const void * pattern,iree_host_size_t pattern_length)
```

Комментарий исходника

```
Fills a buffer without 4 byte offset or length requirements.

This only implements the unaligned edges of fills, vkCmdFillBuffer should
be used for the aligned interior (if any).
```

<a id="sym-281399"></a>

## iree::hal::vulkan::CommandQueue::~CommandQueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 51 · function

```
iree::hal::vulkan::CommandQueue::~CommandQueue()
```

AST · строки 51–57

```
52 Вызывает IREE_TRACE_SCOPE_NAMED("CommandQueue::dtor")
53 Вызывает iree_slim_mutex_lock(&queue_mutex_)
54 Вызывает syms()->vkQueueWaitIdle(queue_)
55 Вызывает iree_slim_mutex_unlock(&queue_mutex_)
56 Вызывает iree_slim_mutex_deinitialize(&queue_mutex_)
```

<a id="sym-281400"></a>

## iree::hal::vulkan::CommandQueue::syms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 59 · function

```
const ref_ptr<DynamicSymbols> & iree::hal::vulkan::CommandQueue::syms() const
```

Возвращает результат logical_device_->syms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–61

```
60 Возвращает logical_device_->syms()
```

<a id="sym-281401"></a>

## iree::hal::vulkan::CommandQueue::handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 63 · function

```
VkQueue iree::hal::vulkan::CommandQueue::handle() const
```

AST · строки 63–63

```
63 Возвращает queue_
```

<a id="sym-281402"></a>

## iree::hal::vulkan::CommandQueue::tracing_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 65 · function

```
iree_hal_vulkan_tracing_context_t * iree::hal::vulkan::CommandQueue::tracing_context()
```

AST · строки 65–67

```
66 Возвращает tracing_context_
```

<a id="sym-281403"></a>

## iree::hal::vulkan::CommandQueue::set_tracing_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 68 · function

```
void iree::hal::vulkan::CommandQueue::set_tracing_context(iree_hal_vulkan_tracing_context_t * tracing_context)
```

Выполняет присваивание tracing_context_ из tracing_context. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–70

```
69 Записывает в tracing_context_ значение tracing_context
```

<a id="sym-281404"></a>

## iree::hal::vulkan::CommandQueue::can_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 72 · function

```
bool iree::hal::vulkan::CommandQueue::can_dispatch() const
```

Возвращает результат iree_all_bits_set с аргументами supported_categories_, IREE_HAL_COMMAND_CATEGORY_DISPATCH. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
73 Возвращает iree_all_bits_set(supported_categories_, IREE_HAL_COMMAND_CATEGORY_DISPATCH)
```

<a id="sym-281405"></a>

## iree::hal::vulkan::CommandQueue::Submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 76 · prototype

```
iree_status_t iree::hal::vulkan::CommandQueue::Submit(iree_host_size_t batch_count,const iree_hal_vulkan_submission_batch_t * batches)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-281406"></a>

## iree::hal::vulkan::CommandQueue::WaitIdle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 80 · prototype

```
iree_status_t iree::hal::vulkan::CommandQueue::WaitIdle(iree_timeout_t timeout)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-281407"></a>

## iree::hal::vulkan::CommandQueue::CommandQueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 83 · function

```
iree::hal::vulkan::CommandQueue::CommandQueue(VkDeviceHandle * logical_device,iree_hal_command_category_t supported_categories,VkQueue queue)
```

AST · строки 83–89

```
85 Инициализирует — : logical_device_(logical_device), supported_categories_(supported_categories), queue_(queue)
88 Вызывает iree_slim_mutex_initialize(&queue_mutex_)
```

<a id="sym-281408"></a>

## iree::hal::vulkan::CommandQueue::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/command_queue.h, строка 98 · prototype

```
VkQueue queue_ iree::hal::vulkan::CommandQueue::IREE_GUARDED_BY(queue_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-697)

<a id="sym-281409"></a>

## iree_hal_vulkan_debug_reporter_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/debug_reporter.h, строка 27 · prototype

```
iree_status_t iree_hal_vulkan_debug_reporter_allocate(VkInstance instance,iree::hal::vulkan::DynamicSymbols * syms,int32_t min_verbosity,const VkAllocationCallbacks * allocation_callbacks,iree_allocator_t host_allocator,iree_hal_vulkan_debug_reporter_t ** out_reporter)
```

Реализация для этой записи пока не установлена.

<a id="sym-281410"></a>

## iree_hal_vulkan_debug_reporter_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/debug_reporter.h, строка 33 · prototype

```
void iree_hal_vulkan_debug_reporter_free(iree_hal_vulkan_debug_reporter_t * reporter)
```

Реализация для этой записи пока не установлена.

<a id="sym-281411"></a>

## iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 39 · prototype

```
iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-281412"></a>

## iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 40 · function

```
iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup(DescriptorPoolCache * descriptor_pool_cache,std::vector<DescriptorPool> descriptor_pools)
```

AST · строки 40–43

```
42 Инициализирует — : descriptor_pool_cache_(descriptor_pool_cache), descriptor_pools_(std::move(descriptor_pools))
43 Пустое тело функции.
```

<a id="sym-281413"></a>

## iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 44 · prototype

```
iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup(const DescriptorSetGroup &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-281414"></a>

## iree::hal::vulkan::DescriptorSetGroup::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 45 · prototype

```
DescriptorSetGroup & iree::hal::vulkan::DescriptorSetGroup::operator =(const DescriptorSetGroup &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-281415"></a>

## iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 46 · function

```
iree::hal::vulkan::DescriptorSetGroup::DescriptorSetGroup(DescriptorSetGroup && other)
```

AST · строки 46–48

```
47 Инициализирует — : descriptor_pool_cache_(std::move(other.descriptor_pool_cache_)), descriptor_pools_(std::move(other.descriptor_pools_))
48 Пустое тело функции.
```

<a id="sym-281416"></a>

## iree::hal::vulkan::DescriptorSetGroup::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 49 · function

```
DescriptorSetGroup & iree::hal::vulkan::DescriptorSetGroup::operator =(DescriptorSetGroup && other)
```

Границы Ctags · строки 49–53

```
50 Вызывает std::swap(descriptor_pool_cache_, other.descriptor_pool_cache_)
51 Вызывает std::swap(descriptor_pools_, other.descriptor_pools_)
52 Возвращает *this
```

<a id="sym-281417"></a>

## iree::hal::vulkan::DescriptorSetGroup::~DescriptorSetGroup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 54 · prototype

```
iree::hal::vulkan::DescriptorSetGroup::~DescriptorSetGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-281418"></a>

## iree::hal::vulkan::DescriptorSetGroup::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 56 · prototype

```
iree_status_t iree::hal::vulkan::DescriptorSetGroup::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-281419"></a>

## iree::hal::vulkan::DescriptorPoolCache::DescriptorPoolCache

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 71 · prototype

```
iree::hal::vulkan::DescriptorPoolCache::DescriptorPoolCache(VkDeviceHandle * logical_device)
```

Реализация для этой записи пока не установлена.

<a id="sym-281420"></a>

## iree::hal::vulkan::DescriptorPoolCache::logical_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 73 · function

```
VkDeviceHandle * iree::hal::vulkan::DescriptorPoolCache::logical_device() const
```

AST · строки 73–73

```
73 Возвращает logical_device_
```

<a id="sym-281421"></a>

## iree::hal::vulkan::DescriptorPoolCache::syms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 74 · function

```
const DynamicSymbols & iree::hal::vulkan::DescriptorPoolCache::syms() const
```

Границы Ctags · строки 74–74

```
74 Возвращает *logical_device_->syms()
```

<a id="sym-281422"></a>

## iree::hal::vulkan::DescriptorPoolCache::AcquireDescriptorPool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 80 · prototype

```
iree_status_t iree::hal::vulkan::DescriptorPoolCache::AcquireDescriptorPool(VkDescriptorType descriptor_type,int max_descriptor_count,DescriptorPool * out_descriptor_pool)
```

Комментарий исходника

```
Acquires a new descriptor pool for use by the caller.
The pool will have been reset and have all descriptor sets available.
When all sets allocated from the pool are no longer in use it must be
returned to the cache with ReleaseDescriptorPool.
```

<a id="sym-281423"></a>

## iree::hal::vulkan::DescriptorPoolCache::ReleaseDescriptorPools

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_pool_cache.h, строка 86 · prototype

```
iree_status_t iree::hal::vulkan::DescriptorPoolCache::ReleaseDescriptorPools(const std::vector<DescriptorPool> & descriptor_pools)
```

Комментарий исходника

```
Releases descriptor pools back to the cache. The pools will be reset
immediately and must no longer be in use by any in-flight command.
```

<a id="sym-281424"></a>

## iree::hal::vulkan::DescriptorSetArena::DescriptorSetArena

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_set_arena.h, строка 32 · prototype

```
iree::hal::vulkan::DescriptorSetArena::DescriptorSetArena(DescriptorPoolCache * descriptor_pool_cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-281425"></a>

## iree::hal::vulkan::DescriptorSetArena::~DescriptorSetArena

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_set_arena.h, строка 33 · prototype

```
iree::hal::vulkan::DescriptorSetArena::~DescriptorSetArena()
```

Реализация для этой записи пока не установлена.

<a id="sym-281426"></a>

## iree::hal::vulkan::DescriptorSetArena::BindDescriptorSet

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_set_arena.h, строка 38 · prototype

```
iree_status_t iree::hal::vulkan::DescriptorSetArena::BindDescriptorSet(VkCommandBuffer command_buffer,iree_hal_vulkan_pipeline_layout_t * pipeline_layout,uint32_t set,iree_host_size_t binding_count,const iree_hal_buffer_ref_t * bindings)
```

Комментарий исходника

```
Allocates and binds a descriptor set from the arena.
The command buffer will have the descriptor set containing |bindings| bound
to it.
```

<a id="sym-281427"></a>

## iree::hal::vulkan::DescriptorSetArena::Flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_set_arena.h, строка 46 · prototype

```
DescriptorSetGroup iree::hal::vulkan::DescriptorSetArena::Flush()
```

Комментарий исходника

```
Flushes all pending writes to descriptor sets allocated from the arena and
returns a group that - when dropped - will release the descriptor sets
back to the pools they were allocated from.
```

<a id="sym-281428"></a>

## iree::hal::vulkan::DescriptorSetArena::syms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_set_arena.h, строка 49 · function

```
const DynamicSymbols & iree::hal::vulkan::DescriptorSetArena::syms() const
```

Границы Ctags · строки 49–49

```
49 Возвращает *logical_device_->syms()
```

<a id="sym-281429"></a>

## iree::hal::vulkan::DescriptorSetArena::PushDescriptorSet

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/descriptor_set_arena.h, строка 52 · prototype

```
void iree::hal::vulkan::DescriptorSetArena::PushDescriptorSet(VkCommandBuffer command_buffer,iree_hal_vulkan_pipeline_layout_t * pipeline_layout,uint32_t set,iree_host_size_t binding_count,const iree_hal_buffer_ref_t * bindings)
```

Комментарий исходника

```
Pushes the descriptor set to the command buffer, if supported.
```

<a id="sym-281430"></a>

## iree_hal_vulkan_direct_command_buffer_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_buffer.h, строка 27 · prototype

```
iree_status_t iree_hal_vulkan_direct_command_buffer_allocate(iree_hal_allocator_t * device_allocator,iree::hal::vulkan::VkDeviceHandle * logical_device,iree::hal::vulkan::VkCommandPoolHandle * command_pool,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_hal_vulkan_tracing_context_t * tracing_context,iree::hal::vulkan::DescriptorPoolCache * descriptor_pool_cache,iree::hal::vulkan::BuiltinExecutables * builtin_executables,iree_arena_block_pool_t * block_pool,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates a command buffer that directly records into a VkCommandBuffer.

NOTE: the |block_pool| must remain live for the lifetime of the command
buffers that use it.
```

<a id="sym-281431"></a>

## iree_hal_vulkan_direct_command_buffer_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_buffer.h, строка 41 · prototype

```
VkCommandBuffer iree_hal_vulkan_direct_command_buffer_handle(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns the native Vulkan VkCommandBuffer handle.
```

<a id="sym-281432"></a>

## iree_hal_vulkan_direct_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_buffer.h, строка 45 · prototype

```
bool iree_hal_vulkan_direct_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a Vulkan command buffer.
```

<a id="sym-281433"></a>

## iree::hal::vulkan::DirectCommandQueue::DirectCommandQueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_queue.h, строка 23 · prototype

```
iree::hal::vulkan::DirectCommandQueue::DirectCommandQueue(VkDeviceHandle * logical_device,iree_hal_command_category_t supported_categories,VkQueue queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-281434"></a>

## iree::hal::vulkan::DirectCommandQueue::Submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_queue.h, строка 28 · prototype

```
iree_status_t iree::hal::vulkan::DirectCommandQueue::Submit(iree_host_size_t batch_count,const iree_hal_vulkan_submission_batch_t * batches)
```

Реализация для этой записи пока не установлена.

<a id="sym-281435"></a>

## iree::hal::vulkan::DirectCommandQueue::WaitIdle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_queue.h, строка 32 · prototype

```
iree_status_t iree::hal::vulkan::DirectCommandQueue::WaitIdle(iree_timeout_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-281436"></a>

## iree::hal::vulkan::DirectCommandQueue::TranslateBatchInfo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/direct_command_queue.h, строка 35 · prototype

```
iree_status_t iree::hal::vulkan::DirectCommandQueue::TranslateBatchInfo(const iree_hal_vulkan_submission_batch_t * batch,VkSubmitInfo * submit_info,VkTimelineSemaphoreSubmitInfo * timeline_submit_info,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-281437"></a>

## iree::hal::vulkan::DynamicSymbols::DynamicSymbols

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 62 · prototype

```
iree::hal::vulkan::DynamicSymbols::DynamicSymbols()
```

Реализация для этой записи пока не установлена.

<a id="sym-281438"></a>

## iree::hal::vulkan::DynamicSymbols::~DynamicSymbols

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 63 · prototype

```
iree::hal::vulkan::DynamicSymbols::~DynamicSymbols()
```

Реализация для этой записи пока не установлена.

<a id="sym-281439"></a>

## iree::hal::vulkan::DynamicSymbols::Create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 70 · prototype

```
iree_status_t iree::hal::vulkan::DynamicSymbols::Create(const GetProcAddrFn & get_proc_addr,ref_ptr<DynamicSymbols> * out_syms)
```

Комментарий исходника

```
Creates the dynamic symbol table using the given |get_proc_addr| to resolve
the vkCreateInstance function.

After the instance is created the caller must use LoadFromInstance (or
LoadFromDevice) to load the remaining symbols.
```

<a id="sym-281440"></a>

## iree::hal::vulkan::DynamicSymbols::CreateFromSystemLoader

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 80 · prototype

```
iree_status_t iree::hal::vulkan::DynamicSymbols::CreateFromSystemLoader(iree_allocator_t host_allocator,ref_ptr<DynamicSymbols> * out_syms)
```

Комментарий исходника

```
Loads all required and optional Vulkan functions from the Vulkan loader.
This will look for a Vulkan loader on the system (like libvulkan.so) and
dlsym the functions from that.

The loaded function pointers will point to thunks in the ICD. This may
enable additional debug checking and more readable stack traces (as
errors come from within the ICD, where we have symbols).
```

<a id="sym-281441"></a>

## iree::hal::vulkan::DynamicSymbols::LoadFromInstance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 88 · prototype

```
iree_status_t iree::hal::vulkan::DynamicSymbols::LoadFromInstance(VkInstance instance)
```

Комментарий исходника

```
Loads all required and optional Vulkan functions from the given instance.

The loaded function pointers will point to thunks in the ICD. This may
enable additional debug checking and more readable stack traces (as
errors come from within the ICD, where we have symbols).
```

<a id="sym-281442"></a>

## iree::hal::vulkan::DynamicSymbols::LoadFromDevice

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 96 · prototype

```
iree_status_t iree::hal::vulkan::DynamicSymbols::LoadFromDevice(VkInstance instance,VkDevice device)
```

Комментарий исходника

```
Loads all required and optional Vulkan functions from the given device,
falling back to the instance when required.

This attempts to directly query the methods from the device, bypassing any
ICD or shim layers. These methods will generally have less overhead at
runtime as they need not jump through the various trampolines.
```

<a id="sym-281443"></a>

## iree::hal::vulkan::DynamicSymbols::REQUIRED_PFN

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 108 · prototype

```
iree::hal::vulkan::DynamicSymbols::REQUIRED_PFN(vkGetInstanceProcAddr)
```

[Одноимённые определения макроса](macros.md#macro-1729)

<a id="sym-281444"></a>

## iree::hal::vulkan::DynamicSymbols::REQUIRED_PFN

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 109 · prototype

```
iree::hal::vulkan::DynamicSymbols::REQUIRED_PFN(vkGetDeviceProcAddr)
```

[Одноимённые определения макроса](macros.md#macro-1729)

<a id="sym-281445"></a>

## iree::hal::vulkan::DynamicSymbols::IREE_VULKAN_DYNAMIC_SYMBOL_TABLES

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 110 · prototype

```
iree::hal::vulkan::DynamicSymbols::IREE_VULKAN_DYNAMIC_SYMBOL_TABLES(PFN_MEMBER,PFN_MEMBER)
```

[Одноимённые определения макроса](macros.md#macro-704)

<a id="sym-281446"></a>

## iree::hal::vulkan::DynamicSymbols::FixupExtensionFunctions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/dynamic_symbols.h, строка 117 · prototype

```
void iree::hal::vulkan::DynamicSymbols::FixupExtensionFunctions()
```

Реализация для этой записи пока не установлена.

<a id="sym-281447"></a>

## iree_hal_vulkan_match_available_instance_layers

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/extensibility_util.h, строка 26 · prototype

```
iree_status_t iree_hal_vulkan_match_available_instance_layers(const iree::hal::vulkan::DynamicSymbols * syms,const iree_hal_vulkan_string_list_t * required_layers,const iree_hal_vulkan_string_list_t * optional_layers,iree::Arena * arena,iree_hal_vulkan_string_list_t * out_enabled_layers)
```

Комментарий исходника

```
Populates |out_enabled_layers| with all layers that are both available in the
implementation and |required_layers| and |optional_layers| lists.
|out_enabled_layers| must have capacity at least the sum of
|required_layers|.count and |optional_layer|.count.
Returns failure if any |required_layers| are unavailable.
```

<a id="sym-281448"></a>

## iree_hal_vulkan_match_available_instance_extensions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/extensibility_util.h, строка 37 · prototype

```
iree_status_t iree_hal_vulkan_match_available_instance_extensions(const iree::hal::vulkan::DynamicSymbols * syms,const iree_hal_vulkan_string_list_t * required_extensions,const iree_hal_vulkan_string_list_t * optional_extensions,iree::Arena * arena,iree_hal_vulkan_string_list_t * out_enabled_extensions)
```

Комментарий исходника

```
Populates |out_enabled_extensions| with all extensions that are both
available in the implementation and |required_extensions| and
|optional_extensions| lists. |out_enabled_extensions| must have capacity at
least the sum of |required_extensions|.count and |optional_extensions|.count.
Returns failure if any |required_extensions| are unavailable.
```

<a id="sym-281449"></a>

## iree_hal_vulkan_match_available_device_extensions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/extensibility_util.h, строка 48 · prototype

```
iree_status_t iree_hal_vulkan_match_available_device_extensions(const iree::hal::vulkan::DynamicSymbols * syms,VkPhysicalDevice physical_device,const iree_hal_vulkan_string_list_t * required_extensions,const iree_hal_vulkan_string_list_t * optional_extensions,iree::Arena * arena,iree_hal_vulkan_string_list_t * out_enabled_extensions)
```

Комментарий исходника

```
Populates |out_enabled_extensions| with all extensions that are both
available in the implementation and |required_extensions| and
|optional_extensions| lists. |out_enabled_extensions| must have capacity at
least the sum of |required_extensions|.count and |optional_extensions|.count.
Returns failure if any |required_extensions| are unavailable.
```

<a id="sym-281450"></a>

## iree_hal_vulkan_populate_enabled_instance_extensions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/extensibility_util.h, строка 67 · prototype

```
iree_hal_vulkan_instance_extensions_t iree_hal_vulkan_populate_enabled_instance_extensions(const iree_hal_vulkan_string_list_t * enabled_extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-281451"></a>

## iree_hal_vulkan_populate_enabled_device_extensions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/extensibility_util.h, строка 99 · prototype

```
iree_hal_vulkan_device_extensions_t iree_hal_vulkan_populate_enabled_device_extensions(const iree_hal_vulkan_string_list_t * enabled_extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-281452"></a>

## iree_hal_vulkan_infer_enabled_device_extensions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/extensibility_util.h, строка 106 · prototype

```
iree_hal_vulkan_device_extensions_t iree_hal_vulkan_infer_enabled_device_extensions(const iree::hal::vulkan::DynamicSymbols * device_syms)
```

Реализация для этой записи пока не установлена.

<a id="sym-281453"></a>

## iree::hal::vulkan::exchange

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 34 · function

```
T iree::hal::vulkan::exchange(T & obj,U && new_value)
```

AST · строки 34–38

```
35 Объявляет — T old_value = std::move(obj);
36 Записывает в obj значение std::forward<U>(new_value)
37 Возвращает old_value
```

<a id="sym-281454"></a>

## iree::hal::vulkan::VkDeviceHandle::VkDeviceHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 42 · function

```
iree::hal::vulkan::VkDeviceHandle::VkDeviceHandle(DynamicSymbols * syms,VkPhysicalDevice physical_device,iree_hal_vulkan_features_t enabled_features,iree_hal_vulkan_device_extensions_t enabled_extensions,iree_hal_vulkan_device_properties_t supported_properties,bool owns_device,iree_allocator_t host_allocator,const VkAllocationCallbacks * allocator=nullptr)
```

AST · строки 42–55

```
48 Инициализирует — : physical_device_(physical_device), syms_(add_ref(syms)), enabled_features_(enabled_features), enabled_extensions_(enabled_extensions), supported_properties_(supported_properties), owns_device_(owns_device), allocator_(allocator), host_allocator_(host_allocator)
55 Пустое тело функции.
```

<a id="sym-281455"></a>

## iree::hal::vulkan::VkDeviceHandle::~VkDeviceHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 56 · function

```
iree::hal::vulkan::VkDeviceHandle::~VkDeviceHandle()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает reset()
```

<a id="sym-281456"></a>

## iree::hal::vulkan::VkDeviceHandle::VkDeviceHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 58 · prototype

```
iree::hal::vulkan::VkDeviceHandle::VkDeviceHandle(const VkDeviceHandle &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-281457"></a>

## iree::hal::vulkan::VkDeviceHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 59 · prototype

```
VkDeviceHandle & iree::hal::vulkan::VkDeviceHandle::operator =(const VkDeviceHandle &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-281458"></a>

## iree::hal::vulkan::VkDeviceHandle::VkDeviceHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 60 · function

```
iree::hal::vulkan::VkDeviceHandle::VkDeviceHandle(VkDeviceHandle && other)
```

AST · строки 60–70

```
61 Инициализирует — : physical_device_( exchange(other.physical_device_, static_cast<VkPhysicalDevice>(VK_NULL_HANDLE))), value_(exchange(other.value_, static_cast<VkDevice>(VK_NULL_HANDLE))), syms_(std::move(other.syms_)), enabled_extensions_(other.enabled_extensions_), supported_properties_(other.supported_properties_), owns_device_(other.owns_device_), allocator_(other.allocator_), host_allocator_(other.host_allocator_)
70 Пустое тело функции.
```

<a id="sym-281459"></a>

## iree::hal::vulkan::VkDeviceHandle::reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 72 · function

```
void iree::hal::vulkan::VkDeviceHandle::reset()
```

AST · строки 72–78

```
73 Если (value_ == VK_NULL_HANDLE)
73   Завершает вызов без значения
74 Если (owns_device_)
75   Вызывает syms_->vkDestroyDevice(value_, allocator_)
77 Записывает в value_ значение VK_NULL_HANDLE
```

<a id="sym-281460"></a>

## iree::hal::vulkan::VkDeviceHandle::physical_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 80 · function

```
VkPhysicalDevice iree::hal::vulkan::VkDeviceHandle::physical_device() const
```

AST · строки 80–80

```
80 Возвращает physical_device_
```

<a id="sym-281461"></a>

## iree::hal::vulkan::VkDeviceHandle::operator VkPhysicalDevice

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 81 · function

```
iree::hal::vulkan::VkDeviceHandle::operator VkPhysicalDevice() const
```

Границы Ctags · строки 81–81

```
81 Возвращает physical_device_
```

<a id="sym-281462"></a>

## iree::hal::vulkan::VkDeviceHandle::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 83 · function

```
VkDevice iree::hal::vulkan::VkDeviceHandle::value() const
```

AST · строки 83–83

```
83 Возвращает value_
```

<a id="sym-281463"></a>

## iree::hal::vulkan::VkDeviceHandle::mutable_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 84 · function

```
VkDevice * iree::hal::vulkan::VkDeviceHandle::mutable_value()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 84–84

```
84 Возвращает &value_
```

<a id="sym-281464"></a>

## iree::hal::vulkan::VkDeviceHandle::operator VkDevice

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 85 · function

```
iree::hal::vulkan::VkDeviceHandle::operator VkDevice() const
```

Границы Ctags · строки 85–85

```
85 Возвращает value_
```

<a id="sym-281465"></a>

## iree::hal::vulkan::VkDeviceHandle::syms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 87 · function

```
const ref_ptr<DynamicSymbols> & iree::hal::vulkan::VkDeviceHandle::syms() const
```

Границы Ctags · строки 87–87

```
87 Возвращает syms_
```

<a id="sym-281466"></a>

## iree::hal::vulkan::VkDeviceHandle::allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 88 · function

```
const VkAllocationCallbacks * iree::hal::vulkan::VkDeviceHandle::allocator() const
```

AST · строки 88–88

```
88 Возвращает allocator_
```

<a id="sym-281467"></a>

## iree::hal::vulkan::VkDeviceHandle::host_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 89 · function

```
iree_allocator_t iree::hal::vulkan::VkDeviceHandle::host_allocator() const
```

AST · строки 89–89

```
89 Возвращает host_allocator_
```

<a id="sym-281468"></a>

## iree::hal::vulkan::VkDeviceHandle::enabled_features

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 91 · function

```
iree_hal_vulkan_features_t iree::hal::vulkan::VkDeviceHandle::enabled_features() const
```

AST · строки 91–93

```
92 Возвращает enabled_features_
```

<a id="sym-281469"></a>

## iree::hal::vulkan::VkDeviceHandle::enabled_extensions

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 95 · function

```
const iree_hal_vulkan_device_extensions_t & iree::hal::vulkan::VkDeviceHandle::enabled_extensions() const
```

Границы Ctags · строки 95–97

```
96 Возвращает enabled_extensions_
```

<a id="sym-281470"></a>

## iree::hal::vulkan::VkDeviceHandle::supported_properties

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 99 · function

```
const iree_hal_vulkan_device_properties_t & iree::hal::vulkan::VkDeviceHandle::supported_properties() const
```

Границы Ctags · строки 99–101

```
100 Возвращает supported_properties_
```

<a id="sym-281471"></a>

## iree::hal::vulkan::VkCommandPoolHandle::VkCommandPoolHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 117 · function

```
iree::hal::vulkan::VkCommandPoolHandle::VkCommandPoolHandle(VkDeviceHandle * logical_device)
```

AST · строки 117–120

```
118 Инициализирует — : logical_device_(logical_device)
119 Вызывает iree_slim_mutex_initialize(&mutex_)
```

<a id="sym-281472"></a>

## iree::hal::vulkan::VkCommandPoolHandle::~VkCommandPoolHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 121 · function

```
iree::hal::vulkan::VkCommandPoolHandle::~VkCommandPoolHandle()
```

AST · строки 121–124

```
122 Вызывает reset()
123 Вызывает iree_slim_mutex_deinitialize(&mutex_)
```

<a id="sym-281473"></a>

## iree::hal::vulkan::VkCommandPoolHandle::VkCommandPoolHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 126 · prototype

```
iree::hal::vulkan::VkCommandPoolHandle::VkCommandPoolHandle(const VkCommandPoolHandle &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-281474"></a>

## iree::hal::vulkan::VkCommandPoolHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 127 · prototype

```
VkCommandPoolHandle & iree::hal::vulkan::VkCommandPoolHandle::operator =(const VkCommandPoolHandle &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-281475"></a>

## iree::hal::vulkan::VkCommandPoolHandle::VkCommandPoolHandle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 128 · function

```
iree::hal::vulkan::VkCommandPoolHandle::VkCommandPoolHandle(VkCommandPoolHandle && other)
```

AST · строки 128–131

```
129 Инициализирует — : logical_device_(std::move(other.logical_device_)), value_(exchange(other.value_, static_cast<VkCommandPool>(VK_NULL_HANDLE)))
131 Пустое тело функции.
```

<a id="sym-281476"></a>

## iree::hal::vulkan::VkCommandPoolHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 132 · function

```
VkCommandPoolHandle & iree::hal::vulkan::VkCommandPoolHandle::operator =(VkCommandPoolHandle && other)
```

Границы Ctags · строки 132–136

```
133 Вызывает std::swap(logical_device_, other.logical_device_)
134 Вызывает std::swap(value_, other.value_)
135 Возвращает *this
```

<a id="sym-281477"></a>

## iree::hal::vulkan::VkCommandPoolHandle::reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 138 · function

```
void iree::hal::vulkan::VkCommandPoolHandle::reset()
```

AST · строки 138–142

```
139 Если (value_ == VK_NULL_HANDLE)
139   Завершает вызов без значения
140 Вызывает syms()->vkDestroyCommandPool(*logical_device_, value_, allocator())
141 Записывает в value_ значение VK_NULL_HANDLE
```

<a id="sym-281478"></a>

## iree::hal::vulkan::VkCommandPoolHandle::value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 144 · function

```
VkCommandPool iree::hal::vulkan::VkCommandPoolHandle::value() const
```

AST · строки 144–144

```
144 Возвращает value_
```

<a id="sym-281479"></a>

## iree::hal::vulkan::VkCommandPoolHandle::mutable_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 145 · function

```
VkCommandPool * iree::hal::vulkan::VkCommandPoolHandle::mutable_value()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 145–145

```
145 Возвращает &value_
```

<a id="sym-281480"></a>

## iree::hal::vulkan::VkCommandPoolHandle::operator VkCommandPool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 146 · function

```
iree::hal::vulkan::VkCommandPoolHandle::operator VkCommandPool() const
```

Границы Ctags · строки 146–146

```
146 Возвращает value_
```

<a id="sym-281481"></a>

## iree::hal::vulkan::VkCommandPoolHandle::logical_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 148 · function

```
const VkDeviceHandle * iree::hal::vulkan::VkCommandPoolHandle::logical_device() const
```

AST · строки 148–150

```
149 Возвращает logical_device_
```

<a id="sym-281482"></a>

## iree::hal::vulkan::VkCommandPoolHandle::syms

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 151 · function

```
const ref_ptr<DynamicSymbols> & iree::hal::vulkan::VkCommandPoolHandle::syms() const
```

Возвращает результат logical_device_->syms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–153

```
152 Возвращает logical_device_->syms()
```

<a id="sym-281483"></a>

## iree::hal::vulkan::VkCommandPoolHandle::allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 154 · function

```
const VkAllocationCallbacks * iree::hal::vulkan::VkCommandPoolHandle::allocator() const
```

Возвращает результат logical_device_->allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–156

```
155 Возвращает logical_device_->allocator()
```

<a id="sym-281484"></a>

## iree::hal::vulkan::VkCommandPoolHandle::Allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 158 · function

```
iree_status_t iree::hal::vulkan::VkCommandPoolHandle::Allocate(const VkCommandBufferAllocateInfo * allocate_info,VkCommandBuffer * out_handle)
```

AST · строки 158–167

```
160 Вызывает iree_slim_mutex_lock(&mutex_)
161 Объявляет — iree_status_t status = VK_RESULT_TO_STATUS(syms()->vkAllocateCommandBuffers( *logical_device_, allocate_info, out_handle), "vkAllocateCommandBuffers");
165 Вызывает iree_slim_mutex_unlock(&mutex_)
166 Возвращает status
```

<a id="sym-281485"></a>

## iree::hal::vulkan::VkCommandPoolHandle::Free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/handle_util.h, строка 169 · function

```
void iree::hal::vulkan::VkCommandPoolHandle::Free(VkCommandBuffer handle)
```

AST · строки 169–173

```
170 Вызывает iree_slim_mutex_lock(&mutex_)
171 Вызывает syms()->vkFreeCommandBuffers(*logical_device_, value_, 1, &handle)
172 Вызывает iree_slim_mutex_unlock(&mutex_)
```

<a id="sym-281486"></a>

## iree_hal_vulkan_native_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_allocator.h, строка 20 · prototype

```
iree_status_t iree_hal_vulkan_native_allocator_create(const iree_hal_vulkan_device_options_t * options,iree_hal_device_t * parent_device,VkInstance instance,VkPhysicalDevice physical_device,iree::hal::vulkan::VkDeviceHandle * logical_device,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a native Vulkan API-based allocator that directly allocates memory
from the underlying implementation with no pooling or suballocation.
```

<a id="sym-281487"></a>

## iree_hal_vulkan_native_buffer_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_buffer.h, строка 37 · prototype

```
iree_status_t iree_hal_vulkan_native_buffer_wrap(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree::hal::vulkan::VkDeviceHandle * logical_device,VkDeviceMemory device_memory,VkBuffer handle,iree_hal_vulkan_native_buffer_release_callback_t internal_release_callback,iree_hal_buffer_release_callback_t user_release_callback,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
Wraps a Vulkan |buffer| bound to device |device_memory| for exposure into the
HAL. The provided callback is made when the buffer is destroyed to allow the
caller to clean up as appropriate.
```

<a id="sym-281488"></a>

## iree_hal_vulkan_native_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_event.h, строка 19 · prototype

```
iree_status_t iree_hal_vulkan_native_event_create(iree::hal::vulkan::VkDeviceHandle * logical_device,iree_hal_queue_affinity_t queue_affinity,iree_hal_event_flags_t flags,iree_hal_event_t ** out_event)
```

Комментарий исходника

```
Creates a native Vulkan VkEvent object.
```

<a id="sym-281489"></a>

## iree_hal_vulkan_native_event_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_event.h, строка 25 · prototype

```
VkEvent iree_hal_vulkan_native_event_handle(const iree_hal_event_t * event)
```

Комментарий исходника

```
Returns Vulkan event handle.
```

<a id="sym-281490"></a>

## iree_hal_vulkan_native_executable_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_executable.h, строка 38 · prototype

```
iree_status_t iree_hal_vulkan_native_executable_infer_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format of the executable and calculates its total size.
If executable_data.data_length is 0 attempts to infer size from the data.
Returns the canonical format string and total size of the executable data.
```

<a id="sym-281491"></a>

## iree_hal_vulkan_native_executable_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_executable.h, строка 46 · prototype

```
iree_status_t iree_hal_vulkan_native_executable_create(iree::hal::vulkan::VkDeviceHandle * logical_device,VkPipelineCache pipeline_cache,const iree_hal_executable_params_t * executable_params,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Creates a wrapper for one or more VkPipelines that are sourced from the same
IREE executable. Each of the pipelines will share the same shader module
and just differs by the entry point into the shader module they reference.
```

<a id="sym-281492"></a>

## iree_hal_vulkan_native_executable_lookup_pipeline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_executable.h, строка 53 · prototype

```
iree_status_t iree_hal_vulkan_native_executable_lookup_pipeline(iree_hal_executable_t * executable,uint32_t entry_ordinal,const iree_hal_vulkan_pipeline_t ** out_pipeline)
```

Комментарий исходника

```
Returns the pipeline for the given |entry_point| in the |executable|.
```

<a id="sym-281493"></a>

## iree_hal_vulkan_native_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_semaphore.h, строка 21 · prototype

```
iree_status_t iree_hal_vulkan_native_semaphore_create(iree::hal::vulkan::VkDeviceHandle * logical_device,uint64_t initial_value,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a timeline semaphore implemented using the native VkSemaphore type.
```

<a id="sym-281494"></a>

## iree_hal_vulkan_native_semaphore_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_semaphore.h, строка 26 · prototype

```
bool iree_hal_vulkan_native_semaphore_isa(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Returns true if |semaphore| is a Vulkan native semaphore.
```

<a id="sym-281495"></a>

## iree_hal_vulkan_native_semaphore_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_semaphore.h, строка 29 · prototype

```
VkSemaphore iree_hal_vulkan_native_semaphore_handle(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Returns the Vulkan timeline semaphore handle.
```

<a id="sym-281496"></a>

## iree_hal_vulkan_native_semaphore_multi_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/native_semaphore.h, строка 38 · prototype

```
iree_status_t iree_hal_vulkan_native_semaphore_multi_wait(iree::hal::vulkan::VkDeviceHandle * logical_device,const iree_hal_semaphore_list_t * semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags,VkSemaphoreWaitFlags wait_flags)
```

Комментарий исходника

```
Performs a multi-wait on one or more semaphores.
By default this is an all-wait but |wait_flags| may contain
VK_SEMAPHORE_WAIT_ANY_BIT to change to an any-wait.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the wait does not complete before
|deadline_ns| elapses.
```

<a id="sym-281497"></a>

## iree_hal_vulkan_nop_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/nop_executable_cache.h, строка 21 · prototype

```
iree_status_t iree_hal_vulkan_nop_executable_cache_create(iree::hal::vulkan::VkDeviceHandle * logical_device,iree_string_view_t identifier,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates a no-op executable cache that does not cache at all.
This is useful to isolate pipeline caching behavior and verify compilation
behavior.
```

<a id="sym-281498"></a>

## iree_hal_vulkan_descriptor_set_layout_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 33 · prototype

```
iree_status_t iree_hal_vulkan_descriptor_set_layout_create(iree::hal::vulkan::VkDeviceHandle * logical_device,VkDescriptorSetLayoutCreateFlags flags,iree_host_size_t binding_count,const VkDescriptorSetLayoutBinding * bindings,iree_hal_vulkan_descriptor_set_layout_t ** out_descriptor_set_layout)
```

Комментарий исходника

```
Creates a native Vulkan VkDescriptorSetLayout object.
```

<a id="sym-281499"></a>

## iree_hal_vulkan_descriptor_set_layout_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 40 · prototype

```
void iree_hal_vulkan_descriptor_set_layout_retain(iree_hal_vulkan_descriptor_set_layout_t * descriptor_set_layout)
```

Комментарий исходника

```
Retains the given |descriptor_set_layout| for the caller.
```

<a id="sym-281500"></a>

## iree_hal_vulkan_descriptor_set_layout_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 44 · prototype

```
void iree_hal_vulkan_descriptor_set_layout_release(iree_hal_vulkan_descriptor_set_layout_t * descriptor_set_layout)
```

Комментарий исходника

```
Releases the given |descriptor_set_layout| from the caller.
```

<a id="sym-281501"></a>

## iree_hal_vulkan_descriptor_set_layout_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 48 · prototype

```
VkDescriptorSetLayout iree_hal_vulkan_descriptor_set_layout_handle(iree_hal_vulkan_descriptor_set_layout_t * descriptor_set_layout)
```

Комментарий исходника

```
Returns the native Vulkan VkDescriptorSetLayout handle.
```

<a id="sym-281502"></a>

## iree_hal_vulkan_pipeline_layout_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 65 · prototype

```
iree_status_t iree_hal_vulkan_pipeline_layout_create(iree::hal::vulkan::VkDeviceHandle * logical_device,iree_host_size_t push_constant_range_count,const VkPushConstantRange * push_constant_ranges,iree_host_size_t set_layout_count,iree_hal_vulkan_descriptor_set_layout_t * const * set_layouts,iree_hal_vulkan_pipeline_layout_t ** out_pipeline_layout)
```

Комментарий исходника

```
Creates a VkPipelineLayout-based pipeline layout composed of one or more
descriptor set layouts.
```

<a id="sym-281503"></a>

## iree_hal_vulkan_pipeline_layout_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 74 · prototype

```
void iree_hal_vulkan_pipeline_layout_retain(iree_hal_vulkan_pipeline_layout_t * pipeline_layout)
```

Комментарий исходника

```
Retains the given |pipeline_layout| for the caller.
```

<a id="sym-281504"></a>

## iree_hal_vulkan_pipeline_layout_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 78 · prototype

```
void iree_hal_vulkan_pipeline_layout_release(iree_hal_vulkan_pipeline_layout_t * pipeline_layout)
```

Комментарий исходника

```
Releases the given |pipeline_layout| from the caller.
```

<a id="sym-281505"></a>

## iree_hal_vulkan_pipeline_layout_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 82 · prototype

```
VkPipelineLayout iree_hal_vulkan_pipeline_layout_handle(iree_hal_vulkan_pipeline_layout_t * pipeline_layout)
```

Комментарий исходника

```
Returns the native VkPipelineLayout handle for the pipeline layout.
```

<a id="sym-281506"></a>

## iree_hal_vulkan_pipeline_layout_set_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 86 · prototype

```
iree_host_size_t iree_hal_vulkan_pipeline_layout_set_count(iree_hal_vulkan_pipeline_layout_t * pipeline_layout)
```

Комментарий исходника

```
Returns the total number of descriptor sets within the layout.
```

<a id="sym-281507"></a>

## iree_hal_vulkan_pipeline_layout_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/pipeline_layout.h, строка 90 · prototype

```
iree_hal_vulkan_descriptor_set_layout_t * iree_hal_vulkan_pipeline_layout_set(iree_hal_vulkan_pipeline_layout_t * pipeline_layout,iree_host_size_t set_index)
```

Комментарий исходника

```
Returns the descriptor set layout with the given |set_index|.
```

<a id="sym-281508"></a>

## iree_hal_vulkan_driver_module_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/registration/driver_module.h, строка 22 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_vulkan_driver_module_register(iree_hal_driver_registry_t * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-281509"></a>

## iree_hal_vulkan_sparse_buffer_create_bound_sync

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/sparse_buffer.h, строка 28 · prototype

```
iree_status_t iree_hal_vulkan_sparse_buffer_create_bound_sync(iree_hal_buffer_placement_t placement,iree_hal_memory_type_t memory_type,iree_hal_memory_access_t allowed_access,iree_hal_buffer_usage_t allowed_usage,iree_device_size_t allocation_size,iree_device_size_t byte_offset,iree_device_size_t byte_length,iree::hal::vulkan::VkDeviceHandle * logical_device,VkQueue queue,VkBuffer handle,VkMemoryRequirements requirements,uint32_t memory_type_index,VkDeviceSize max_allocation_size,iree_allocator_t host_allocator,iree_hal_buffer_t ** out_buffer)
```

Комментарий исходника

```
EXPERIMENTAL: allocate a buffer with fully bound memory with undefined
contents. Allocation and binding will happen synchronously on the calling
thread.

This will eventually be replaced with HAL device APIs for controlling the
reserve/commit/decommit/release behavior of the virtual/physical storage.
```

<a id="sym-281510"></a>

## iree_hal_vulkan_result_to_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/status_util.h, строка 86 · prototype

```
iree_status_t iree_hal_vulkan_result_to_status(VkResult result,const char * file,uint32_t line)
```

Комментарий исходника

```
Converts a VkResult to a Status object.

Vulkan considers the following as "success codes" and users should ensure
they first check the result prior to converting:

- VK_SUCCESS        -> OkStatus()
- VK_NOT_READY      -> OkStatus()
- VK_TIMEOUT        -> OkStatus()
- VK_EVENT_SET      -> OkStatus()
- VK_EVENT_RESET    -> OkStatus()
- VK_INCOMPLETE     -> OkStatus()
- VK_SUBOPTIMAL_KHR -> OkStatus()

The rest are considered as "error codes":

- VK_ERROR_OUT_OF_HOST_MEMORY          -> ResourceExhaustedError("VK...")
- VK_ERROR_OUT_OF_DEVICE_MEMORY        -> ResourceExhaustedError("VK...")
- VK_ERROR_INITIALIZATION_FAILED       -> InternalError("VK...")
- VK_ERROR_DEVICE_LOST                 -> InternalError("VK...")
- VK_ERROR_MEMORY_MAP_FAILED           -> InternalError("VK...")
- VK_ERROR_LAYER_NOT_PRESENT           -> NotFoundError("VK...")
- VK_ERROR_EXTENSION_NOT_PRESENT       -> NotFoundError("VK...")
- VK_ERROR_FEATURE_NOT_PRESENT         -> NotFoundError("VK...")
- VK_ERROR_INCOMPATIBLE_DRIVER         -> FailedPreconditionError("VK...")
- VK_ERROR_TOO_MANY_OBJECTS            -> ResourceExhaustedError("VK...")
- VK_ERROR_FORMAT_NOT_SUPPORTED        -> UnimplementedError("VK...")
- VK_ERROR_FRAGMENTED_POOL             -> ResourceExhaustedError("VK...")
- VK_ERROR_OUT_OF_POOL_MEMORY          -> ResourceExhaustedError("VK...")
- VK_ERROR_INVALID_EXTERNAL_HANDLE     -> InvalidArgumentError("VK...")
- VK_ERROR_SURFACE_LOST_KHR            -> InternalError("VK...")
- VK_ERROR_NATIVE_WINDOW_IN_USE_KHR    -> InternalError("VK...")
- VK_ERROR_OUT_OF_DATE_KHR             -> InternalError("VK...")
- VK_ERROR_INCOMPATIBLE_DISPLAY_KHR    -> InternalError("VK...")
- VK_ERROR_VALIDATION_FAILED_EXT       -> InternalError("VK...")
- VK_ERROR_INVALID_SHADER_NV           -> InternalError("VK...")
- VK_ERROR_INVALID_DRM_FORMAT_MODIFIER_PLANE_LAYOUT_EXT  -> InternalError
- VK_ERROR_FRAGMENTATION_EXT           -> ResourceExhaustedError("VK...")
- VK_ERROR_NOT_PERMITTED_EXT           -> PermissionDeniedError("VK...")
- VK_ERROR_INVALID_DEVICE_ADDRESS_EXT  -> OutOfRangeError("VK...")
- VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT -> InternalError("VK...")
```

<a id="sym-281511"></a>

## iree_hal_vulkan_tracing_context_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/tracing.h, строка 76 · prototype

```
iree_status_t iree_hal_vulkan_tracing_context_allocate(VkPhysicalDevice physical_device,iree::hal::vulkan::VkDeviceHandle * logical_device,VkQueue queue,iree_string_view_t queue_name,VkQueue maintenance_dispatch_queue,iree::hal::vulkan::VkCommandPoolHandle * maintenance_command_pool,iree_allocator_t host_allocator,iree_hal_vulkan_tracing_context_t ** out_context)
```

Комментарий исходника

```
Allocates a tracing context for the given Vulkan queue.
Each context must only be used with the queue it was created with.

|maintenance_dispatch_queue| may be used to perform query pool maintenance
tasks and must support graphics or compute commands.
```

<a id="sym-281512"></a>

## iree_hal_vulkan_tracing_context_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/tracing.h, строка 86 · prototype

```
void iree_hal_vulkan_tracing_context_free(iree_hal_vulkan_tracing_context_t * context)
```

Комментарий исходника

```
Frees a tracing context and all associated Vulkan resources.
All submissions using the resources must be completed prior to calling.
```

<a id="sym-281513"></a>

## iree_hal_vulkan_tracing_context_collect

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/tracing.h, строка 96 · prototype

```
void iree_hal_vulkan_tracing_context_collect(iree_hal_vulkan_tracing_context_t * context,VkCommandBuffer command_buffer)
```

Комментарий исходника

```
Collects in-flight timestamp queries from the queue and feeds them to tracy.
Must be called frequently (every submission, etc) to drain the backlog;
tracing may start failing if the internal ringbuffer is exceeded.

The provided |command_buffer| may receive additional bookkeeping commands
that should have no impact on correctness or behavior. If VK_NULL_HANDLE is
provided then collection will occur synchronously.
```

<a id="sym-281514"></a>

## iree_hal_vulkan_tracing_zone_begin_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/tracing.h, строка 103 · prototype

```
void iree_hal_vulkan_tracing_zone_begin_impl(iree_hal_vulkan_tracing_context_t * context,VkCommandBuffer command_buffer,const iree_tracing_location_t * src_loc)
```

Комментарий исходника

```
Begins a normal zone derived on the calling |src_loc|.
Must be perfectly nested and paired with a corresponding zone end.
```

<a id="sym-281515"></a>

## iree_hal_vulkan_tracing_zone_begin_external_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/tracing.h, строка 109 · prototype

```
void iree_hal_vulkan_tracing_zone_begin_external_impl(iree_hal_vulkan_tracing_context_t * context,VkCommandBuffer command_buffer,const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Комментарий исходника

```
Begins an external zone using the given source information.
The provided strings will be copied into the tracy buffer.
```

<a id="sym-281516"></a>

## iree_hal_vulkan_tracing_zone_end_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/tracing.h, строка 115 · prototype

```
void iree_hal_vulkan_tracing_zone_end_impl(iree_hal_vulkan_tracing_context_t * context,VkCommandBuffer command_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-281517"></a>

## iree::Span::Span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 20 · function

```
iree::Span::Span(T * data,size_t size)
```

AST · строки 20–20

```
20 Инициализирует — : data_(data), size_(size)
20 Пустое тело функции.
```

<a id="sym-281518"></a>

## iree::Span::data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 22 · function

```
T * iree::Span::data() const
```

AST · строки 22–22

```
22 Возвращает data_
```

<a id="sym-281519"></a>

## iree::Span::size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 23 · function

```
size_t iree::Span::size() const
```

AST · строки 23–23

```
23 Возвращает size_
```

<a id="sym-281520"></a>

## iree::Span::empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 24 · function

```
bool iree::Span::empty() const
```

AST · строки 24–24

```
24 Возвращает size() == 0
```

<a id="sym-281521"></a>

## iree::Span::operator []

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 26 · function

```
T & iree::Span::operator [](size_t i)
```

Границы Ctags · строки 26–26

```
26 Возвращает *(data() + i)
```

<a id="sym-281522"></a>

## iree::Arena::Arena

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 52 · function

```
iree::Arena::Arena()
```

AST · строки 52–52

```
52 Инициализирует — : Arena(kDefaultBlockSize)
52 Пустое тело функции.
```

<a id="sym-281523"></a>

## iree::Arena::Arena

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 53 · prototype

```
iree::Arena::Arena(size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-281524"></a>

## iree::Arena::~Arena

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 54 · prototype

```
iree::Arena::~Arena()
```

Реализация для этой записи пока не установлена.

<a id="sym-281525"></a>

## iree::Arena::Clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 58 · prototype

```
void iree::Arena::Clear()
```

Комментарий исходника

```
Clears all data in the arena and deallocates blocks.
Use Reset to avoid reallocation.
```

<a id="sym-281526"></a>

## iree::Arena::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 62 · prototype

```
void iree::Arena::Reset()
```

Комментарий исходника

```
Resets data in the arena but does not deallocate blocks.
Use Clear to reclaim memory.
```

<a id="sym-281527"></a>

## iree::Arena::block_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 66 · function

```
size_t iree::Arena::block_size() const
```

AST · строки 66–66

```
66 Возвращает block_size_
```

<a id="sym-281528"></a>

## iree::Arena::bytes_allocated

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 69 · function

```
size_t iree::Arena::bytes_allocated() const
```

AST · строки 69–69

```
69 Возвращает bytes_allocated_
```

<a id="sym-281529"></a>

## iree::Arena::block_bytes_allocated

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 73 · function

```
size_t iree::Arena::block_bytes_allocated() const
```

AST · строки 73–73

```
73 Возвращает block_bytes_allocated_
```

<a id="sym-281530"></a>

## iree::Arena::Allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 77 · function

```
T * iree::Arena::Allocate()
```

AST · строки 77–80

```
78 Объявляет — void* storage = AllocateBytes(sizeof(T));
79 Возвращает new (storage) T()
```

<a id="sym-281531"></a>

## iree::Arena::Allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 85 · function

```
T * iree::Arena::Allocate(Args &&...args)
```

AST · строки 85–88

```
86 Объявляет — void* storage = AllocateBytes(sizeof(T));
87 Возвращает new (storage) T(std::forward<Args>(args)...)
```

<a id="sym-281532"></a>

## iree::Arena::AllocateSpan

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 92 · function

```
Span<T> iree::Arena::AllocateSpan(size_t count)
```

AST · строки 92–95

```
93 Объявляет — void* storage = AllocateBytes(count * sizeof(T));
94 Возвращает Span<T>(reinterpret_cast<T*>(storage), count)
```

<a id="sym-281533"></a>

## iree::Arena::AllocateBytes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/arena.h, строка 99 · prototype

```
uint8_t * iree::Arena::AllocateBytes(size_t length)
```

Комментарий исходника

```
Allocates a block of raw bytes from the arena.
Zero-byte allocations will return nullptr.
```

<a id="sym-281534"></a>

## iree::IntrusiveListLink::IntrusiveListLink

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 66 · prototype

```
iree::IntrusiveListLink::IntrusiveListLink()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-281535"></a>

## iree::IntrusiveListLink::IntrusiveListLink

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 69 · prototype

```
iree::IntrusiveListLink::IntrusiveListLink(const IntrusiveListLink &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-281536"></a>

## iree::IntrusiveListLink::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 70 · prototype

```
IntrusiveListLink & iree::IntrusiveListLink::operator =(const IntrusiveListLink &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-281537"></a>

## iree::IntrusiveListBase::IntrusiveListBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 94 · prototype

```
iree::IntrusiveListBase::IntrusiveListBase()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-281538"></a>

## iree::IntrusiveListBase::~IntrusiveListBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 95 · function

```
iree::IntrusiveListBase::~IntrusiveListBase()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает clear()
```

<a id="sym-281539"></a>

## iree::IntrusiveListBase::IntrusiveListBase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 98 · prototype

```
iree::IntrusiveListBase::IntrusiveListBase(const IntrusiveListBase &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-281540"></a>

## iree::IntrusiveListBase::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 99 · prototype

```
IntrusiveListBase & iree::IntrusiveListBase::operator =(const IntrusiveListBase &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-281541"></a>

## iree::IntrusiveListBase::empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 103 · function

```
bool iree::IntrusiveListBase::empty() const
```

Результат определяет оператор == для левого операнда head_ и правого операнда nullptr.

AST · строки 103–103

```
103 Возвращает head_ == nullptr
```

<a id="sym-281542"></a>

## iree::IntrusiveListBase::size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 107 · function

```
size_t iree::IntrusiveListBase::size() const
```

AST · строки 107–107

```
107 Возвращает count_
```

<a id="sym-281543"></a>

## iree::IntrusiveListBase::contains

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 111 · prototype

```
bool iree::IntrusiveListBase::contains(T * value) const
```

[Разбор связанной реализации](symbols-0282.md#sym-281589)

Комментарий исходника

```
Returns true if the given item is contained within the list.
Performance: O(n)
```

<a id="sym-281544"></a>

## iree::IntrusiveListBase::merge_from

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 116 · prototype

```
void iree::IntrusiveListBase::merge_from(self_type * other_list)
```

[Разбор связанной реализации](symbols-0282.md#sym-281590)

Комментарий исходника

```
Appends the contents of the given list to this one.
The |other_list| is cleared.
Performance: O(1)
```

<a id="sym-281545"></a>

## iree::IntrusiveListBase::clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 120 · prototype

```
void iree::IntrusiveListBase::clear()
```

[Разбор связанной реализации](symbols-0282.md#sym-281591)

Комментарий исходника

```
Removes all items from the list.
Performance: O(n)
```

<a id="sym-281546"></a>

## iree::IntrusiveListBase::begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 122 · function

```
IteratorT iree::IntrusiveListBase::begin() const
```

Возвращает результат IteratorT с аргументами head_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает IteratorT(head_)
```

<a id="sym-281547"></a>

## iree::IntrusiveListBase::end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 123 · function

```
IteratorT iree::IntrusiveListBase::end() const
```

Возвращает результат IteratorT с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает IteratorT(nullptr)
```

<a id="sym-281548"></a>

## iree::IntrusiveListBase::rbegin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 124 · function

```
ReverseIteratorT iree::IntrusiveListBase::rbegin() const
```

Возвращает результат ReverseIteratorT с аргументами tail_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает ReverseIteratorT(tail_)
```

<a id="sym-281549"></a>

## iree::IntrusiveListBase::rend

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 125 · function

```
ReverseIteratorT iree::IntrusiveListBase::rend() const
```

Возвращает результат ReverseIteratorT с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает ReverseIteratorT(nullptr)
```

<a id="sym-281550"></a>

## iree::IntrusiveListBase::next

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 130 · prototype

```
T * iree::IntrusiveListBase::next(T * value) const
```

[Разбор связанной реализации](symbols-0282.md#sym-281592)

Комментарий исходника

```
Returns the next item in the list relative to the given item.
|value| must exist in the list.
Performance: O(1)
```

<a id="sym-281551"></a>

## iree::IntrusiveListBase::previous

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 135 · prototype

```
T * iree::IntrusiveListBase::previous(T * value) const
```

[Разбор связанной реализации](symbols-0282.md#sym-281593)

Комментарий исходника

```
Returns the previous item in the list relative to the given item.
|value| must exist in the list.
Performance: O(1)
```

<a id="sym-281552"></a>

## iree::IntrusiveListBase::front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 139 · prototype

```
T * iree::IntrusiveListBase::front() const
```

[Разбор связанной реализации](symbols-0282.md#sym-281594)

Комментарий исходника

```
Returns the item at the front of the list, if any.
Performance: O(1)
```

<a id="sym-281553"></a>

## iree::IntrusiveListBase::push_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 143 · prototype

```
void iree::IntrusiveListBase::push_front(T * value)
```

[Разбор связанной реализации](symbols-0282.md#sym-281595)

Комментарий исходника

```
Inserts an item at the front of the list.
Performance: O(1)
```

<a id="sym-281554"></a>

## iree::IntrusiveListBase::pop_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 147 · prototype

```
void iree::IntrusiveListBase::pop_front()
```

[Разбор связанной реализации](symbols-0282.md#sym-281596)

Комментарий исходника

```
Removes the item at the front of the list.
Performance: O(1)
```

<a id="sym-281555"></a>

## iree::IntrusiveListBase::back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 151 · prototype

```
T * iree::IntrusiveListBase::back() const
```

[Разбор связанной реализации](symbols-0282.md#sym-281597)

Комментарий исходника

```
Returns the item at the back of the list, if any.
Performance: O(1)
```

<a id="sym-281556"></a>

## iree::IntrusiveListBase::push_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 155 · prototype

```
void iree::IntrusiveListBase::push_back(T * value)
```

[Разбор связанной реализации](symbols-0282.md#sym-281598)

Комментарий исходника

```
Inserts an item at the back of the list.
Performance: O(1)
```

<a id="sym-281557"></a>

## iree::IntrusiveListBase::pop_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 159 · prototype

```
void iree::IntrusiveListBase::pop_back()
```

[Разбор связанной реализации](symbols-0282.md#sym-281599)

Комментарий исходника

```
Removes the item at the back of the list.
Performance: O(1)
```

<a id="sym-281558"></a>

## iree::IntrusiveListBase::insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 163 · function

```
void iree::IntrusiveListBase::insert(const IteratorT & it,T * value)
```

Возвращает результат insert с аргументами *it, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает insert(*it, value)
```

<a id="sym-281559"></a>

## iree::IntrusiveListBase::insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 164 · prototype

```
void iree::IntrusiveListBase::insert(T * position,T * value)
```

[Разбор связанной реализации](symbols-0282.md#sym-281600)

<a id="sym-281560"></a>

## iree::IntrusiveListBase::erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 169 · prototype

```
T * iree::IntrusiveListBase::erase(T * value)
```

[Разбор связанной реализации](symbols-0282.md#sym-281601)

Комментарий исходника

```
Erases the given item from the list.
Returns the item following the erased item, if any.
Performance: O(1)
```

<a id="sym-281561"></a>

## iree::IntrusiveListBase::erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 173 · prototype

```
IteratorT iree::IntrusiveListBase::erase(const IteratorT & it)
```

[Разбор связанной реализации](symbols-0282.md#sym-281602)

Комментарий исходника

```
Erases the item from the list at the given iterator.
Performance: O(1)
```

<a id="sym-281562"></a>

## iree::IntrusiveListBase::erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 174 · prototype

```
ReverseIteratorT iree::IntrusiveListBase::erase(const ReverseIteratorT & it)
```

[Разбор связанной реализации](symbols-0282.md#sym-281603)

<a id="sym-281563"></a>

## iree::IntrusiveListBase::replace

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 179 · prototype

```
void iree::IntrusiveListBase::replace(T * old_value,T * new_value)
```

[Разбор связанной реализации](symbols-0282.md#sym-281604)

Комментарий исходника

```
Replaces the item with a new item at the same position.
|new_value| must not be contained in any list.
Performance: O(1)
```

<a id="sym-281564"></a>

## iree::IntrusiveListBase::sort

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 186 · prototype

```
void iree::IntrusiveListBase::sort(bool (* compare_fn)(T * a,T * b))
```

[Разбор связанной реализации](symbols-0282.md#sym-281605)

Комментарий исходника

```
Sorts the list with the given comparison function.
The sort function is the same as used by std::sort.

Uses merge sort O(N log N) using the algorithm described here:
http://www.chiark.greenend.org.uk/~sgtatham/algorithms/listsort.html
```

<a id="sym-281565"></a>

## iree::IntrusiveListBase::OnAdd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 190 · function

```
void iree::IntrusiveListBase::OnAdd(T * value)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-281566"></a>

## iree::IntrusiveListBase::OnRemove

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 192 · function

```
void iree::IntrusiveListBase::OnRemove(T * value)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-281567"></a>

## iree::IntrusiveListBase::OnDeallocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 194 · function

```
void iree::IntrusiveListBase::OnDeallocate(T * value)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-281568"></a>

## iree::IntrusiveListBase::CheckCorrectness

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 200 · prototype

```
void iree::IntrusiveListBase::CheckCorrectness() const
```

[Разбор связанной реализации](symbols-0282.md#sym-281588)

Комментарий исходника

```
Performs expensive correctness checks on the list structure. It's too slow
to use in normal builds (even dbg), so it should only be used when there's
a suspected issue with an intrusive list. Define
IREE_PARANOID_INTRUSIVE_LIST to enable.
```

<a id="sym-281569"></a>

## iree::IntrusiveListIterator::IntrusiveListIterator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 221 · function

```
iree::IntrusiveListIterator::IntrusiveListIterator(IntrusiveListLink * current)
```

AST · строки 221–222

```
222 Инициализирует — : current_(current)
222 Пустое тело функции.
```

<a id="sym-281570"></a>

## iree::IntrusiveListIterator::operator ++

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 223 · prototype

```
IntrusiveListIterator & iree::IntrusiveListIterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-281571"></a>

## iree::IntrusiveListIterator::operator ++

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 224 · prototype

```
self_type iree::IntrusiveListIterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-281572"></a>

## iree::IntrusiveListIterator::operator --

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 225 · prototype

```
self_type & iree::IntrusiveListIterator::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-281573"></a>

## iree::IntrusiveListIterator::operator --

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 226 · prototype

```
self_type iree::IntrusiveListIterator::operator --(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-281574"></a>

## iree::IntrusiveListIterator::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 227 · prototype

```
bool iree::IntrusiveListIterator::operator ==(const self_type & rhs) const
```

[Разбор связанной реализации](symbols-0282.md#sym-281584)

<a id="sym-281575"></a>

## iree::IntrusiveListIterator::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 228 · prototype

```
bool iree::IntrusiveListIterator::operator !=(const self_type & rhs) const
```

[Разбор связанной реализации](symbols-0282.md#sym-281585)

<a id="sym-281576"></a>

## iree::IntrusiveListIterator::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 229 · prototype

```
T * iree::IntrusiveListIterator::operator *() const
```

[Разбор связанной реализации](symbols-0282.md#sym-281586)

<a id="sym-281577"></a>

## iree::IntrusiveListUnrefBase::clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 252 · prototype

```
void iree::IntrusiveListUnrefBase::clear(const std::function<void (T *)> & deleter)
```

[Разбор связанной реализации](symbols-0282.md#sym-281587)

Комментарий исходника

```
Removes all items from the list and calls the given deleter function for
each of them. The built-in OnDeallocate will not be used.
Performance: O(n)
```

<a id="sym-281578"></a>

## iree::impl::LinkToT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 295 · function

```
T * iree::impl::LinkToT(IntrusiveListLink * link)
```

AST · строки 295–301

```
296 Если (link)
297   Возвращает reinterpret_cast<T*>(reinterpret_cast<uintptr_t>(link) - kOffset)
298 Иначе
299   Возвращает nullptr
```

<a id="sym-281579"></a>

## iree::impl::TToLink

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 305 · function

```
IntrusiveListLink * iree::impl::TToLink(T * value)
```

AST · строки 305–312

```
306 Если (value)
307   Возвращает reinterpret_cast<IntrusiveListLink*>( reinterpret_cast<uintptr_t>(value) + kOffset)
309 Иначе
310   Возвращает nullptr
```

<a id="sym-281580"></a>

## iree::IntrusiveListIterator::operator ++

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 318 · function

```
IntrusiveListIterator<T,kOffset,kForward> & iree::IntrusiveListIterator::operator ++()
```

AST · строки 318–323

```
319 Если (current_)
320   Записывает в current_ значение kForward ? current_->next : current_->prev
322 Возвращает *this
```

<a id="sym-281581"></a>

## iree::IntrusiveListIterator::operator ++

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 327 · function

```
IntrusiveListIterator<T,kOffset,kForward> iree::IntrusiveListIterator::operator ++(int)
```

AST с фрагментами · строки 327–331

```
328 Объявляет — self_type tmp(current_);
329 Фрагмент с неоднозначным синтаксисом — operator++()
329 Операция — ;
330 Возвращает tmp
```

<a id="sym-281582"></a>

## iree::IntrusiveListIterator::operator --

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 335 · function

```
IntrusiveListIterator<T,kOffset,kForward> & iree::IntrusiveListIterator::operator --()
```

AST · строки 335–340

```
336 Если (current_)
337   Записывает в current_ значение kForward ? current_->prev : current_->next
339 Возвращает *this
```

<a id="sym-281583"></a>

## iree::IntrusiveListIterator::operator --

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 344 · function

```
IntrusiveListIterator<T,kOffset,kForward> iree::IntrusiveListIterator::operator --(int)
```

AST с фрагментами · строки 344–348

```
345 Объявляет — self_type tmp(current_);
346 Фрагмент с неоднозначным синтаксисом — operator--()
346 Операция — ;
347 Возвращает tmp
```

<a id="sym-281584"></a>

## iree::IntrusiveListIterator::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 351 · function

```
bool iree::IntrusiveListIterator::operator ==(const self_type & rhs) const
```

Результат определяет оператор == для левого операнда rhs.current_ и правого операнда current_.

AST · строки 351–354

```
353 Возвращает rhs.current_ == current_
```

<a id="sym-281585"></a>

## iree::IntrusiveListIterator::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 357 · function

```
bool iree::IntrusiveListIterator::operator !=(const self_type & rhs) const
```

AST · строки 357–360

```
359 Возвращает !operator==(rhs)
```

<a id="sym-281586"></a>

## iree::IntrusiveListIterator::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 363 · function

```
T * iree::IntrusiveListIterator::operator *() const
```

AST · строки 363–365

```
364 Возвращает impl::LinkToT<T, kOffset>(current_)
```

<a id="sym-281587"></a>

## iree::IntrusiveListUnrefBase::clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 368 · function

```
void iree::IntrusiveListUnrefBase::clear(const std::function<void (T *)> & deleter)
```

AST · строки 368–379

```
370 Объявляет — auto* link = head_;
371 Цикл с условием — while (link)
372   Объявляет — auto* next = link->next;
373   Записывает в link->prev значение link->next = nullptr
374   Вызывает deleter(impl::LinkToT<T, kOffset>(link))
375   Записывает в link значение next
377 Записывает в head_ значение tail_ = nullptr
378 Записывает в count_ значение 0
```

<a id="sym-281588"></a>

## iree::IntrusiveListBase::CheckCorrectness

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 384 · function

```
void iree::IntrusiveListBase::CheckCorrectness() const
```

Границы Ctags · строки 384–403

```
385 Ветка препроцессора — #if defined(IREE_PARANOID_INTRUSIVE_LIST)
386   Объявляет — auto* link = head_;
387   Объявляет — IntrusiveListLink* previous = nullptr;
388   Объявляет — size_t actual_count = 0;
389   Цикл с условием — while (link)
390     Операция — ++actual_count
391     Если (!link->prev)
392       Вызывает IREE_ASSERT_EQ(link, head_)
394     Если (!link->next)
395       Вызывает IREE_ASSERT_EQ(link, tail_)
397     Вызывает IREE_ASSERT_EQ(link->prev, previous)
398     Записывает в previous значение link
399     Записывает в link значение link->next
401   Вызывает IREE_ASSERT_EQ(actual_count, count_)
```

<a id="sym-281589"></a>

## iree::IntrusiveListBase::contains

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 407 · function

```
bool iree::IntrusiveListBase::contains(T * value) const
```

AST · строки 407–420

```
409 Если (!value)
409   Возвращает false
411 Объявляет — auto* needle = impl::TToLink<T, kOffset>(value);
412 Объявляет — auto* link = head_;
413 Цикл с условием — while (link)
414   Если (link == needle)
415     Возвращает true
417   Записывает в link значение link->next
419 Возвращает false
```

<a id="sym-281590"></a>

## iree::IntrusiveListBase::merge_from

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 424 · function

```
void iree::IntrusiveListBase::merge_from(self_type * other_list)
```

AST · строки 424–442

```
426 Если (tail_)
427   Записывает в tail_->next значение other_list->head_
429 Если (other_list->head_)
430   Записывает в other_list->head_->prev значение tail_
432 Если (!head_)
433   Записывает в head_ значение other_list->head_
435 Записывает в tail_ значение other_list->tail_
437 Записывает в other_list->head_ значение nullptr
438 Записывает в other_list->tail_ значение nullptr
440 Обновляет count_ операцией += с other_list->count_
441 Записывает в other_list->count_ значение 0
```

<a id="sym-281591"></a>

## iree::IntrusiveListBase::clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 446 · function

```
void iree::IntrusiveListBase::clear()
```

AST · строки 446–456

```
447 Объявляет — auto* link = head_;
448 Цикл с условием — while (link)
449   Объявляет — auto* next = link->next;
450   Записывает в link->prev значение link->next = nullptr
451   Вызывает OnDeallocate(impl::LinkToT<T, kOffset>(link))
452   Записывает в link значение next
454 Записывает в head_ значение tail_ = nullptr
455 Записывает в count_ значение 0
```

<a id="sym-281592"></a>

## iree::IntrusiveListBase::next

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 460 · function

```
T * iree::IntrusiveListBase::next(T * value) const
```

AST · строки 460–467

```
462 Если (!value)
463   Возвращает nullptr
465 Объявляет — auto* link = impl::TToLink<T, kOffset>(value);
466 Возвращает impl::LinkToT<T, kOffset>(link->next)
```

<a id="sym-281593"></a>

## iree::IntrusiveListBase::previous

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 471 · function

```
T * iree::IntrusiveListBase::previous(T * value) const
```

AST · строки 471–478

```
473 Если (!value)
474   Возвращает nullptr
476 Объявляет — auto* link = impl::TToLink<T, kOffset>(value);
477 Возвращает impl::LinkToT<T, kOffset>(link->prev)
```

<a id="sym-281594"></a>

## iree::IntrusiveListBase::front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 482 · function

```
T * iree::IntrusiveListBase::front() const
```

AST · строки 482–485

```
484 Возвращает impl::LinkToT<T, kOffset>(head_)
```

<a id="sym-281595"></a>

## iree::IntrusiveListBase::push_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 489 · function

```
void iree::IntrusiveListBase::push_front(T * value)
```

AST · строки 489–507

```
491 Вызывает IREE_ASSERT(value)
492 Объявляет — auto* link = impl::TToLink<T, kOffset>(value);
493 Вызывает IREE_ASSERT(!link->next)
494 Вызывает IREE_ASSERT(!link->prev)
495 Записывает в link->next значение head_
496 Записывает в link->prev значение nullptr
497 Записывает в head_ значение link
498 Если (link->next)
499   Записывает в link->next->prev значение link
501 Если (!tail_)
502   Записывает в tail_ значение link
504 Операция — ++count_
505 Вызывает OnAdd(value)
506 Вызывает CheckCorrectness()
```

<a id="sym-281596"></a>

## iree::IntrusiveListBase::pop_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 511 · function

```
void iree::IntrusiveListBase::pop_front()
```

AST · строки 511–527

```
512 Вызывает IREE_ASSERT(head_)
513 Объявляет — auto* link = head_;
514 Если (link)
515   Записывает в head_ значение head_->next
516   Записывает в link->next значение link->prev = nullptr
517   Если (head_)
518     Записывает в head_->prev значение nullptr
520   Если (link == tail_)
521     Записывает в tail_ значение nullptr
523   Операция — --count_
524   Вызывает OnDeallocate(impl::LinkToT<T, kOffset>(link))
526 Вызывает CheckCorrectness()
```

<a id="sym-281597"></a>

## iree::IntrusiveListBase::back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 531 · function

```
T * iree::IntrusiveListBase::back() const
```

AST · строки 531–534

```
533 Возвращает impl::LinkToT<T, kOffset>(tail_)
```

<a id="sym-281598"></a>

## iree::IntrusiveListBase::push_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 538 · function

```
void iree::IntrusiveListBase::push_back(T * value)
```

AST · строки 538–556

```
540 Вызывает IREE_ASSERT(value)
541 Объявляет — auto* link = impl::TToLink<T, kOffset>(value);
542 Вызывает IREE_ASSERT(!link->next)
543 Вызывает IREE_ASSERT(!link->prev)
544 Записывает в link->prev значение tail_
545 Записывает в link->next значение nullptr
546 Записывает в tail_ значение link
547 Если (link->prev)
548   Записывает в link->prev->next значение link
550 Если (!head_)
551   Записывает в head_ значение link
553 Операция — ++count_
554 Вызывает OnAdd(value)
555 Вызывает CheckCorrectness()
```

<a id="sym-281599"></a>

## iree::IntrusiveListBase::pop_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 560 · function

```
void iree::IntrusiveListBase::pop_back()
```

AST · строки 560–576

```
561 Вызывает IREE_ASSERT(tail_)
562 Объявляет — auto* link = tail_;
563 Если (link)
564   Записывает в tail_ значение tail_->prev
565   Записывает в link->next значение link->prev = nullptr
566   Если (tail_)
567     Записывает в tail_->next значение nullptr
569   Если (link == head_)
570     Записывает в head_ значение nullptr
572   Операция — --count_
573   Вызывает OnDeallocate(impl::LinkToT<T, kOffset>(link))
575 Вызывает CheckCorrectness()
```

<a id="sym-281600"></a>

## iree::IntrusiveListBase::insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 580 · function

```
void iree::IntrusiveListBase::insert(T * position,T * value)
```

AST · строки 580–601

```
582 Вызывает IREE_ASSERT(value)
583 Объявляет — auto* link = impl::TToLink<T, kOffset>(value);
584 Объявляет — auto* position_link = impl::TToLink<T, kOffset>(position);
585 Вызывает IREE_ASSERT(!link->next)
586 Вызывает IREE_ASSERT(!link->prev)
588 Если (position_link == head_)
589   Вызывает push_front(value)
590 Иначе
590   Если (position_link == nullptr)
591     Вызывает push_back(value)
592   Иначе
593     Записывает в link->next значение position_link
594     Записывает в link->prev значение position_link->prev
595     Записывает в position_link->prev->next значение link
596     Записывает в position_link->prev значение link
597     Операция — ++count_
598     Вызывает OnAdd(value)
600 Вызывает CheckCorrectness()
```

<a id="sym-281601"></a>

## iree::IntrusiveListBase::erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 605 · function

```
T * iree::IntrusiveListBase::erase(T * value)
```

AST · строки 605–630

```
606 Если (!value)
607   Возвращает nullptr
609 Объявляет — auto* link = impl::TToLink<T, kOffset>(value);
610 Если (link->prev)
611   Вызывает IREE_ASSERT_NE(link, head_)
612   Записывает в link->prev->next значение link->next
613 Иначе
614   Вызывает IREE_ASSERT_EQ(link, head_)
615   Записывает в head_ значение link->next
617 Если (link->next)
618   Вызывает IREE_ASSERT_NE(link, tail_)
619   Записывает в link->next->prev значение link->prev
620 Иначе
621   Вызывает IREE_ASSERT_EQ(link, tail_)
622   Записывает в tail_ значение link->prev
624 Объявляет — auto* next = link->next;
625 Записывает в link->next значение link->prev = nullptr
626 Операция — --count_
627 Вызывает OnDeallocate(value)
628 Вызывает CheckCorrectness()
629 Возвращает impl::LinkToT<T, kOffset>(next)
```

<a id="sym-281602"></a>

## iree::IntrusiveListBase::erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 634 · function

```
IteratorT iree::IntrusiveListBase::erase(const IteratorT & it)
```

AST · строки 634–637

```
636 Возвращает IteratorT(impl::TToLink<T, kOffset>(erase(*it)))
```

<a id="sym-281603"></a>

## iree::IntrusiveListBase::erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 642 · function

```
ReverseIteratorT iree::IntrusiveListBase::erase(const ReverseIteratorT & it)
```

Границы Ctags · строки 642–644

```
643 Возвращает ReverseIteratorT(impl::TToLink<T, kOffset>(erase(*it)))
```

<a id="sym-281604"></a>

## iree::IntrusiveListBase::replace

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 648 · function

```
void iree::IntrusiveListBase::replace(T * old_value,T * new_value)
```

AST · строки 648–671

```
650 Вызывает IREE_ASSERT(old_value)
651 Вызывает IREE_ASSERT(new_value)
652 Вызывает IREE_ASSERT_NE(old_value, new_value)
653 Объявляет — auto* old_link = impl::TToLink<T, kOffset>(old_value);
654 Объявляет — auto* new_link = impl::TToLink<T, kOffset>(new_value);
655 Записывает в new_link->next значение old_link->next
656 Записывает в new_link->prev значение old_link->prev
657 Если (new_link->prev)
658   Записывает в new_link->prev->next значение new_link
659 Иначе
660   Записывает в head_ значение new_link
662 Если (new_link->next)
663   Записывает в new_link->next->prev значение new_link
664 Иначе
665   Записывает в tail_ значение new_link
667 Записывает в old_link->next значение old_link->prev = nullptr
668 Вызывает OnAdd(new_value)
669 Вызывает OnDeallocate(old_value)
670 Вызывает CheckCorrectness()
```

<a id="sym-281605"></a>

## iree::IntrusiveListBase::sort

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/intrusive_list.h, строка 675 · function

```
void iree::IntrusiveListBase::sort(bool (* compare_fn)(T * a,T * b))
```

AST · строки 675–750

```
677 Если (empty())
679   Завершает вызов без значения
682 Объявляет — int in_size = 1;
683 Цикл с условием — while (true)
684   Объявляет — IntrusiveListLink* p = head_;
685   Объявляет — IntrusiveListLink* q = nullptr;
686   Объявляет — IntrusiveListLink* e = nullptr;
687   Объявляет — IntrusiveListLink* tail = nullptr;
688   Записывает в head_ значение nullptr
689   Записывает в tail_ значение nullptr
691   Объявляет — int merge_count = 0;
692   Тело цикла — do
693     Операция — ++merge_count
694     Записывает в q значение p
696     Объявляет — int p_size = 0;
697     Цикл — for (int i = 0; i < in_size; ++i)
698       Операция — ++p_size
699       Записывает в q значение q->next
700       Если (!q)
701         Выходит из ближайшего цикла или switch — break;
705     Объявляет — int q_size = in_size;
706     Цикл с условием — while (p_size > 0 || (q_size > 0 && q))
707       Если (p_size == 0)
709         Записывает в e значение q
710         Записывает в q значение q->next
711         Операция — --q_size
712       Иначе
712         Если (q_size == 0 || !q)
714           Записывает в e значение p
715           Записывает в p значение p->next
716           Операция — --p_size
717         Иначе
717           Если (compare_fn(impl::LinkToT<T, kOffset>(p), impl::LinkToT<T, kOffset>(q)))
720             Записывает в e значение p
721             Записывает в p значение p->next
722             Операция — --p_size
723           Иначе
725             Записывает в e значение q
726             Записывает в q значение q->next
727             Операция — --q_size
730       Если (tail)
731         Записывает в tail->next значение e
732       Иначе
733         Записывает в head_ значение e
735       Записывает в e->prev значение tail
736       Записывает в tail значение e
738     Записывает в p значение q
692   Условие продолжения — (p)
740   Записывает в tail->next значение nullptr
741   Если (merge_count <= 1)
743     Записывает в tail_ значение tail
744     Вызывает CheckCorrectness()
745     Завершает вызов без значения
748   Обновляет in_size операцией *= с 2
```

<a id="sym-281606"></a>

## iree::make_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 35 · function

```
ref_ptr<T> iree::make_ref(Args &&...args)
```

AST · строки 35–37

```
36 Возвращает ref_ptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-281607"></a>

## iree::assign_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 44 · function

```
ref_ptr<T> iree::assign_ref(T * value)
```

AST · строки 44–46

```
45 Возвращает ref_ptr<T>(value)
```

<a id="sym-281608"></a>

## iree::add_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 54 · function

```
ref_ptr<T> iree::add_ref(T * value)
```

AST · строки 54–57

```
55 Если (value)
55   Вызывает ref_ptr_add_ref(value)
56 Возвращает ref_ptr<T>(value)
```

<a id="sym-281609"></a>

## iree::add_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 65 · function

```
ref_ptr<T> iree::add_ref(const ref_ptr<T> & value)
```

AST · строки 65–68

```
66 Если (value.get())
66   Вызывает ref_ptr_add_ref(value.get())
67 Возвращает ref_ptr<T>(value.get())
```

<a id="sym-281610"></a>

## iree::ref_ptr::ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 109 · prototype

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::ref_ptr::ref_ptr()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-281611"></a>

## iree::ref_ptr::ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 113 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::ref_ptr::ref_ptr(std::nullptr_t)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-281612"></a>

## iree::ref_ptr::ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 118 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::ref_ptr::ref_ptr(T * p)
```

Границы Ctags · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-281613"></a>

## iree::ref_ptr::~ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 121 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree::ref_ptr::~ref_ptr()
```

AST · строки 121–123

```
122 Если (px_)
122   Вызывает ref_ptr_release_ref(px_)
```

<a id="sym-281614"></a>

## iree::ref_ptr::ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 126 · prototype

```
iree::ref_ptr::ref_ptr(const ref_ptr &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-281615"></a>

## iree::ref_ptr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 127 · prototype

```
ref_ptr & iree::ref_ptr::operator =(const ref_ptr &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-281616"></a>

## iree::ref_ptr::ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 130 · function

```
iree::ref_ptr::ref_ptr(ref_ptr && rhs)
```

AST · строки 130–130

```
130 Инициализирует — : px_(rhs.release())
130 Пустое тело функции.
```

<a id="sym-281617"></a>

## iree::ref_ptr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 131 · function

```
ref_ptr & iree::ref_ptr::operator =(ref_ptr && rhs)
```

Границы Ctags · строки 131–137

```
132 Если (px_ != rhs.px_)
133   Если (px_)
133     Вызывает ref_ptr_release_ref(px_)
134   Записывает в px_ значение rhs.release()
136 Возвращает *this
```

<a id="sym-281618"></a>

## iree::ref_ptr::ref_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 141 · function

```
iree::ref_ptr::ref_ptr(ref_ptr<U> && rhs)
```

AST · строки 141–141

```
141 Инициализирует — : px_(rhs.release())
141 Пустое тело функции.
```

<a id="sym-281619"></a>

## iree::ref_ptr::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 143 · function

```
ref_ptr & iree::ref_ptr::operator =(ref_ptr<U> && rhs)
```

Границы Ctags · строки 143–149

```
144 Если (px_ != rhs.get())
145   Если (px_)
145     Вызывает ref_ptr_release_ref(px_)
146   Записывает в px_ значение rhs.release()
148 Возвращает *this
```

<a id="sym-281620"></a>

## iree::ref_ptr::reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 153 · function

```
void iree::ref_ptr::reset()
```

AST · строки 153–158

```
154 Если (px_)
155   Вызывает ref_ptr_release_ref(px_)
156   Записывает в px_ значение nullptr
```

<a id="sym-281621"></a>

## iree::ref_ptr::release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 165 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE T * iree::ref_ptr::release()
```

AST · строки 165–169

```
166 Объявляет — T* p = px_;
167 Записывает в px_ значение nullptr
168 Возвращает p
```

<a id="sym-281622"></a>

## iree::ref_ptr::assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 174 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree::ref_ptr::assign(T * value)
```

AST · строки 174–177

```
175 Вызывает reset()
176 Записывает в px_ значение value
```

<a id="sym-281623"></a>

## iree::ref_ptr::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 181 · function

```
T * iree::ref_ptr::get() const
```

AST · строки 181–181

```
181 Возвращает px_
```

<a id="sym-281624"></a>

## iree::ref_ptr::operator *

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 182 · function

```
T & iree::ref_ptr::operator *() const
```

Границы Ctags · строки 182–182

```
182 Возвращает *px_
```

<a id="sym-281625"></a>

## iree::ref_ptr::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 183 · function

```
T * iree::ref_ptr::operator ->() const
```

AST · строки 183–183

```
183 Возвращает px_
```

<a id="sym-281626"></a>

## iree::ref_ptr::operator unspecified_bool_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 187 · function

```
iree::ref_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 187–189

```
188 Возвращает px_ ? &this_type::px_ : nullptr
```

<a id="sym-281627"></a>

## iree::ref_ptr::operator !

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 191 · function

```
bool iree::ref_ptr::operator !() const
```

Возвращает результат применения оператора ! к px_.

AST · строки 191–191

```
191 Возвращает !px_
```

<a id="sym-281628"></a>

## iree::ref_ptr::swap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 194 · function

```
void iree::ref_ptr::swap(ref_ptr & rhs)
```

Передаёт управление std::swap с аргументами px_, rhs.px_. Сам вызов записан как отдельная инструкция.

AST · строки 194–194

```
194 Вызывает std::swap(px_, rhs.px_)
```

<a id="sym-281629"></a>

## iree::RefObject::has_custom_deleter::Test

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 239 · prototype

```
decltype(C::Delete (nullptr),std::true_type ()) iree::RefObject::has_custom_deleter::Test(C * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-281630"></a>

## iree::RefObject::has_custom_deleter::Test

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 241 · prototype

```
std::false_type iree::RefObject::has_custom_deleter::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-281631"></a>

## iree::RefObject::delete_thunk::Delete

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 248 · function

```
void iree::RefObject::delete_thunk::Delete(V * p)
```

AST · строки 248–259

```
249 Объявляет — auto ref_obj = static_cast<RefObject<V>*>(p);
250 Объявляет — int previous_count = ref_obj->counter_.fetch_sub(1);
251 Ветка препроцессора — #ifdef IREE_VERBOSE_REF_PTR
252   Вызывает fprintf(stdout, "ro-- %s %p now %d%s", typeid(V).name(), p, previous_count - 1, previous_count == 1 ? " DEAD (CUSTOM)" : "")
255 Если (previous_count == 1)
257   Вызывает V::Delete(p)
```

<a id="sym-281632"></a>

## iree::RefObject::delete_thunk::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 260 · function

```
void iree::RefObject::delete_thunk::Destroy(V * p)
```

Передаёт управление V::Delete с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 260–260

```
260 Вызывает V::Delete(p)
```

<a id="sym-281633"></a>

## iree::RefObject::delete_thunk::Delete

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 265 · function

```
void iree::RefObject::delete_thunk::Delete(V * p)
```

AST · строки 265–276

```
266 Объявляет — auto ref_obj = static_cast<RefObject<V>*>(p);
267 Объявляет — int previous_count = ref_obj->counter_.fetch_sub(1);
268 Ветка препроцессора — #ifdef IREE_VERBOSE_REF_PTR
269   Вызывает fprintf(stdout, "ro-- %s %p now %d%s", typeid(V).name(), p, previous_count - 1, previous_count == 1 ? " DEAD" : "")
272 Если (previous_count == 1)
274   Операция — delete p
```

<a id="sym-281634"></a>

## iree::RefObject::delete_thunk::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 277 · function

```
void iree::RefObject::delete_thunk::Destroy(V * p)
```

AST · строки 277–277

```
277 Операция — delete p
```

<a id="sym-281635"></a>

## iree::ref_ptr_add_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 282 · function

```
void iree::ref_ptr_add_ref(T * p)
```

AST · строки 282–290

```
283 Объявляет — auto ref_obj = static_cast<RefObject*>(p);
284 Операция — ++ref_obj->counter_
286 Ветка препроцессора — #ifdef IREE_VERBOSE_REF_PTR
287   Вызывает fprintf(stdout, "ro++ %s %p now %d", typeid(T).name(), p, ref_obj->counter_.load())
```

<a id="sym-281636"></a>

## iree::ref_ptr_release_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 293 · function

```
void iree::ref_ptr_release_ref(T * p)
```

AST · строки 293–295

```
294 Вызывает delete_thunk<T, has_custom_deleter::value>::Delete(p)
```

<a id="sym-281637"></a>

## iree::ref_ptr_destroy_ref

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 298 · function

```
void iree::ref_ptr_destroy_ref(T * p)
```

AST · строки 298–300

```
299 Вызывает delete_thunk<T, has_custom_deleter::value>::Destroy(p)
```

<a id="sym-281638"></a>

## iree::RefObject::DirectDestroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 303 · function

```
void iree::RefObject::DirectDestroy(void * p)
```

AST · строки 303–305

```
304 Вызывает ref_ptr_destroy_ref(reinterpret_cast<T*>(p))
```

<a id="sym-281639"></a>

## iree::RefObject::AddReference

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 310 · function

```
void iree::RefObject::AddReference()
```

AST · строки 310–310

```
310 Вызывает ref_ptr_add_ref(static_cast<T*>(this))
```

<a id="sym-281640"></a>

## iree::RefObject::ReleaseReference

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 315 · function

```
void iree::RefObject::ReleaseReference()
```

AST · строки 315–315

```
315 Вызывает ref_ptr_release_ref(static_cast<T*>(this))
```

<a id="sym-281641"></a>

## iree::RefObject::offsetof_counter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 328 · function

```
size_t iree::RefObject::offsetof_counter()
```

Возвращает результат offsetof с аргументами T, counter_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает offsetof(T, counter_)
```

<a id="sym-281642"></a>

## iree::RefObject::RefObject

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 331 · function

```
iree::RefObject::RefObject()
```

AST · строки 331–331

```
331 Вызывает ref_ptr_add_ref(static_cast<T*>(this))
```

<a id="sym-281643"></a>

## iree::RefObject::RefObject

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 332 · prototype

```
iree::RefObject::RefObject(const RefObject &)
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-281644"></a>

## iree::RefObject::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 333 · function

```
RefObject & iree::RefObject::operator =(const RefObject &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 333–333

```
333 Возвращает *this
```

<a id="sym-281645"></a>

## iree::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 341 · function

```
bool iree::operator ==(ref_ptr<T> const & a,ref_ptr<U> const & b)
```

AST · строки 341–343

```
342 Возвращает a.get() == b.get()
```

<a id="sym-281646"></a>

## iree::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 346 · function

```
bool iree::operator !=(ref_ptr<T> const & a,ref_ptr<U> const & b)
```

AST · строки 346–348

```
347 Возвращает a.get() != b.get()
```

<a id="sym-281647"></a>

## iree::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 351 · function

```
bool iree::operator ==(ref_ptr<T> const & a,U * b)
```

AST · строки 351–353

```
352 Возвращает a.get() == b
```

<a id="sym-281648"></a>

## iree::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 356 · function

```
bool iree::operator !=(ref_ptr<T> const & a,U * b)
```

AST · строки 356–358

```
357 Возвращает a.get() != b
```

<a id="sym-281649"></a>

## iree::operator ==

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 361 · function

```
bool iree::operator ==(T * a,ref_ptr<U> const & b)
```

AST · строки 361–363

```
362 Возвращает a == b.get()
```

<a id="sym-281650"></a>

## iree::operator !=

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 366 · function

```
bool iree::operator !=(T * a,ref_ptr<U> const & b)
```

AST · строки 366–368

```
367 Возвращает a != b.get()
```

<a id="sym-281651"></a>

## iree::operator <

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 371 · function

```
bool iree::operator <(ref_ptr<T> const & a,ref_ptr<T> const & b)
```

AST · строки 371–373

```
372 Возвращает a.get() < b.get()
```

<a id="sym-281652"></a>

## iree::swap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/util/ref_ptr.h, строка 377 · function

```
void iree::swap(ref_ptr<T> & lhs,ref_ptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 377–379

```
378 Вызывает lhs.swap(rhs)
```

<a id="sym-281653"></a>

## iree_hal_vulkan_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/drivers/vulkan/vulkan_device.h, строка 26 · prototype

```
iree_status_t iree_hal_vulkan_device_create(iree_hal_driver_t * driver,iree_string_view_t identifier,iree_hal_vulkan_features_t requested_features,const iree_hal_vulkan_device_options_t * options,iree_hal_vulkan_syms_t * instance_syms,VkInstance instance,VkPhysicalDevice physical_device,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a device that owns and manages its own VkDevice.

The |driver| will be retained for as long as the device is live such that if
the driver owns the |instance| provided it is ensured to be valid. |driver|
may be NULL if there is no parent driver to retain (such as when wrapping
existing VkInstances provided by the application).
```

<a id="sym-281654"></a>

## iree_hal_event_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/event.h, строка 52 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_event_create(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,iree_hal_event_flags_t flags,iree_hal_event_t ** out_event)
```

Комментарий исходника

```
Creates an event for recording into command buffers.
The returned event object is only usable with the device it is created on and
only on the queues specified. Events must only be used to synchronize within
the same queue.
```

<a id="sym-281655"></a>

## iree_hal_event_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/event.h, строка 57 · prototype

```
IREE_API_EXPORT void iree_hal_event_retain(iree_hal_event_t * event)
```

Комментарий исходника

```
Retains the given |event| for the caller.
```

<a id="sym-281656"></a>

## iree_hal_event_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/event.h, строка 60 · prototype

```
IREE_API_EXPORT void iree_hal_event_release(iree_hal_event_t * event)
```

Комментарий исходника

```
Releases the given |event| from the caller.
```

<a id="sym-281657"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/event.h, строка 69 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_event_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-281658"></a>

## iree_hal_event_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/event.h, строка 71 · prototype

```
IREE_API_EXPORT void iree_hal_event_destroy(iree_hal_event_t * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-281659"></a>

## iree_hal_executable_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 126 · prototype

```
IREE_API_EXPORT void iree_hal_executable_retain(iree_hal_executable_t * executable)
```

Комментарий исходника

```
Retains the given |executable| for the caller.
```

<a id="sym-281660"></a>

## iree_hal_executable_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 130 · prototype

```
IREE_API_EXPORT void iree_hal_executable_release(iree_hal_executable_t * executable)
```

Комментарий исходника

```
Releases the given |executable| from the caller.
```

<a id="sym-281661"></a>

## iree_hal_executable_export_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 135 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_executable_export_count(iree_hal_executable_t * executable)
```

Реализация для этой записи пока не установлена.

<a id="sym-281662"></a>

## iree_hal_executable_export_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 138 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_export_info(iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,iree_hal_executable_export_info_t * out_info)
```

Комментарий исходника

```
Returns information about the export with the given |export_ordinal|.
```

<a id="sym-281663"></a>

## iree_hal_executable_export_parameters

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 146 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_export_parameters(iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,iree_host_size_t capacity,iree_hal_executable_export_parameter_t * out_parameters)
```

Комментарий исходника

```
Populates the |out_parameters| array with up to |capacity| parameters.
Returns the total number populated up to |capacity|. Callers should allocate
the parameter array based on the parameter_count in the export info.
```

<a id="sym-281664"></a>

## iree_hal_executable_lookup_export_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 153 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_lookup_export_by_name(iree_hal_executable_t * executable,iree_string_view_t name,iree_hal_executable_export_ordinal_t * out_export_ordinal)
```

Комментарий исходника

```
Finds the export with the given |name| and returns its ordinal if found.
```

<a id="sym-281665"></a>

## iree_hal_executable_vtable_t::iree_host_size_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 164 · prototype

```
iree_hal_executable_vtable_t::iree_host_size_t(IREE_API_PTR * export_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-281666"></a>

## iree_hal_executable_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 167 · prototype

```
iree_hal_executable_vtable_t::iree_status_t(IREE_API_PTR * export_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-281667"></a>

## iree_hal_executable_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 172 · prototype

```
iree_hal_executable_vtable_t::iree_status_t(IREE_API_PTR * export_parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-281668"></a>

## iree_hal_executable_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 178 · prototype

```
iree_hal_executable_vtable_t::iree_status_t(IREE_API_PTR * lookup_export_by_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-281669"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 182 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_executable_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-281670"></a>

## iree_hal_executable_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable.h, строка 184 · prototype

```
IREE_API_EXPORT void iree_hal_executable_destroy(iree_hal_executable_t * executable)
```

Реализация для этой записи пока не установлена.

<a id="sym-281671"></a>

## iree_hal_executable_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 121 · prototype

```
void iree_hal_executable_params_initialize(iree_hal_executable_params_t * out_executable_params)
```

Комментарий исходника

```
Initializes |out_executable_params| to the default values for normal
executables. Callers must override the fields as required.
```

<a id="sym-281672"></a>

## iree_hal_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 153 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_cache_create(iree_hal_device_t * device,iree_string_view_t identifier,iree_loop_t loop,iree_hal_executable_cache_t ** out_executable_cache)
```

Комментарий исходника

```
Creates an executable cache using the given identifier.
The identifier is provided to the backing cache API as way to partition
caches between different groups of executables (from different modules, etc).

Any host-side work that needs to be performed will be scheduled on |loop|.
This enables JITs, device-specific translation, and verification to be
parallelized using a shared scheduler. The loop must remain valid for the
lifetime of the executable cache.
```

<a id="sym-281673"></a>

## iree_hal_executable_cache_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 158 · prototype

```
IREE_API_EXPORT void iree_hal_executable_cache_retain(iree_hal_executable_cache_t * executable_cache)
```

Комментарий исходника

```
Retains the given |executable_cache| for the caller.
```

<a id="sym-281674"></a>

## iree_hal_executable_cache_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 162 · prototype

```
IREE_API_EXPORT void iree_hal_executable_cache_release(iree_hal_executable_cache_t * executable_cache)
```

Комментарий исходника

```
Releases the given |executable_cache| from the caller.
```

<a id="sym-281675"></a>

## iree_hal_executable_cache_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 181 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_cache_infer_format(iree_hal_executable_cache_t * executable_cache,iree_hal_executable_caching_mode_t caching_mode,iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Attempts to infer the executable format from the given |executable_data|.
Returns the format string in |executable_format| and the inferred data size
in |out_inferred_size|. The inferred size indicates the size of valid data
following the |executable_data| base pointer and may be less than the
provided size.

If the size of the data is not know callers can pass the base pointer in
|executable_data| with a 0 size. The loader will attempt to discover how many
valid bytes follow the pointer _with no bounds check_. **THIS IS UNSAFE** as
the data could trivially say it's the entire rest of memory and then we'll be
wiring that for access. CUDA (and HIP) have a terrible API, though, and this
is required to support loading their modules. This should never be used if
the size is available (file length, etc).

Returns IREE_STATUS_INCOMPATIBLE if the format could not be recognized by the
loader.
```

<a id="sym-281676"></a>

## iree_hal_executable_cache_can_prepare_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 191 · prototype

```
IREE_API_EXPORT bool iree_hal_executable_cache_can_prepare_format(iree_hal_executable_cache_t * executable_cache,iree_hal_executable_caching_mode_t caching_mode,iree_string_view_t executable_format)
```

Комментарий исходника

```
Returns true if the executable cache can prepare the given executable input
format. Preparation may still fail if the particular version or features
required by the executable are not supported.
```

<a id="sym-281677"></a>

## iree_hal_executable_cache_prepare_executable

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 205 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_cache_prepare_executable(iree_hal_executable_cache_t * executable_cache,const iree_hal_executable_params_t * executable_params,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Prepares the executable defined by |executable_params| for use.
The provided |executable_data| (in a format defined by |executable_format|)
will be used to either lookup a previously prepared executable in the cache
or prepare a new one.

Depending on the driver preparation may take a non-trivial amount of time
(such as when JITing/etc). As the cache is internally synchronized callers
can issue preparation requests from multiple threads - even for the same
executables - and calls will block until preparation completes.
```

<a id="sym-281678"></a>

## iree_hal_executable_cache_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 217 · prototype

```
iree_hal_executable_cache_vtable_t::iree_status_t(IREE_API_PTR * infer_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-281679"></a>

## iree_hal_executable_cache_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 229 · prototype

```
iree_hal_executable_cache_vtable_t::iree_status_t(IREE_API_PTR * prepare_executable)
```

Реализация для этой записи пока не установлена.

<a id="sym-281680"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 234 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_executable_cache_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-281681"></a>

## iree_hal_executable_cache_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/executable_cache.h, строка 236 · prototype

```
IREE_API_EXPORT void iree_hal_executable_cache_destroy(iree_hal_executable_cache_t * executable_cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-281682"></a>

## iree_hal_fence_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 50 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_create(iree_host_size_t capacity,iree_allocator_t host_allocator,iree_hal_fence_t ** out_fence)
```

Комментарий исходника

```
Creates a new fence with the given |capacity| and returns it in |out_fence|.
The capacity defines the maximum number of unique semaphores that can be
inserted into the fence.
```

<a id="sym-281683"></a>

## iree_hal_fence_create_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 55 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_create_at(iree_hal_semaphore_t * semaphore,uint64_t value,iree_allocator_t host_allocator,iree_hal_fence_t ** out_fence)
```

Комментарий исходника

```
Creates a new fence with a single timepoint.
```

<a id="sym-281684"></a>

## iree_hal_fence_join

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 60 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_join(iree_host_size_t fence_count,iree_hal_fence_t ** fences,iree_allocator_t host_allocator,iree_hal_fence_t ** out_fence)
```

Комментарий исходника

```
Creates a new fence joining all |fences| as a wait-all operation.
```

<a id="sym-281685"></a>

## iree_hal_fence_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 65 · prototype

```
IREE_API_EXPORT void iree_hal_fence_retain(iree_hal_fence_t * fence)
```

Комментарий исходника

```
Retains the |fence| for the caller.
```

<a id="sym-281686"></a>

## iree_hal_fence_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 68 · prototype

```
IREE_API_EXPORT void iree_hal_fence_release(iree_hal_fence_t * fence)
```

Комментарий исходника

```
Releases |fence| and destroys it if the caller is the last owner.
```

<a id="sym-281687"></a>

## iree_hal_fence_semaphore_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 72 · prototype

```
IREE_API_EXPORT iree_hal_semaphore_list_t iree_hal_fence_semaphore_list(iree_hal_fence_t * fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-281688"></a>

## iree_hal_fence_timepoint_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 76 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_fence_timepoint_count(const iree_hal_fence_t * fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-281689"></a>

## iree_hal_fence_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 81 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_insert(iree_hal_fence_t * fence,iree_hal_semaphore_t * semaphore,uint64_t value)
```

Комментарий исходника

```
Inserts a |semaphore| with the given payload |value| into |fence|.
If the semaphore is already present the maximum value between this and the
existing insertion will be used.
```

<a id="sym-281690"></a>

## iree_hal_fence_extend

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 86 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_extend(iree_hal_fence_t * into_fence,iree_hal_fence_t * from_fence)
```

Комментарий исходника

```
Extends |into_fence| with all semaphore values in |from_fence|. This is
equivalent to calling |iree_hal_fence_insert| on each contained payload.
```

<a id="sym-281691"></a>

## iree_hal_fence_query

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 94 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_query(iree_hal_fence_t * fence)
```

Комментарий исходника

```
Queries the status of the fence.
Returns OK if the fence has been signaled, IREE_STATUS_DEFERRED if it has
not yet been signaled, or a failure if one or more timepoint semaphores have
failed. The same failure status will be returned regardless of when in the
timeline the error occurred.
```

<a id="sym-281692"></a>

## iree_hal_fence_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 98 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_signal(iree_hal_fence_t * fence)
```

Комментарий исходника

```
Signals a |fence| to indicate the joined timepoint it represents has been
reached.
```

<a id="sym-281693"></a>

## iree_hal_fence_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 102 · prototype

```
IREE_API_EXPORT void iree_hal_fence_fail(iree_hal_fence_t * fence,iree_status_t signal_status)
```

Комментарий исходника

```
Signals a |fence| to indicate it has failed and all semaphores will fail with
|signal_status|.
```

<a id="sym-281694"></a>

## iree_hal_fence_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 123 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fence_wait(iree_hal_fence_t * fence,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Комментарий исходника

```
Blocks the caller until the fence is reached or the |timeout| elapses.

Returns success if the wait is successful and the fence reached its
timepoints successfully.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the |timeout| elapses without the
fence being reached. If an asynchronous failure occurred on any timeline
tracked by the fence this will return the failure status that was set
immediately.

Returns IREE_STATUS_ABORTED if one or more semaphores has failed. Callers can
use iree_hal_fence_query to get the status.

NOTE: this is not the most optimal way to wait on fences; if at all possible
use a single wait on a single semaphore to avoid additional overheads in
multiplexing fences across device implementations. This fence wait should be
used to perform a join that will propagate failures from any semaphore used
in timepoints.
```

<a id="sym-281695"></a>

## iree_hal_fence_await

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 130 · prototype

```
IREE_API_EXPORT iree_wait_source_t iree_hal_fence_await(iree_hal_fence_t * fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-281696"></a>

## iree_hal_fence_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/fence.h, строка 136 · prototype

```
IREE_API_EXPORT void iree_hal_fence_destroy(iree_hal_fence_t * fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-281697"></a>

## iree_hal_file_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 86 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_file_import(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,iree_hal_memory_access_t access,iree_io_file_handle_t * handle,iree_hal_external_file_flags_t flags,iree_hal_file_t ** out_file)
```

Комментарий исходника

```
Imports an externally-owned |external_file| handle for use on |device|.

Access checks will be performed against the provided |access| bits and
callers must ensure the access is accurate (don't allow writes to read-only
mapped memory, etc).

The provided |external_file| handle is not owned and callers must either
ensure it remains valid for the lifetime of the handle or retain it prior
to calling and release it with the provided optional |release_callback|.
The release callback allows the caller to listen for when the underlying
resource is no longer in use by the HAL and can be used to perform lifetime
management of the external file handle, file system synchronization, etc.

|out_file| must be released by the caller.
Fails with IREE_STATUS_UNAVAILABLE if the allocator cannot import the file.
This may be due to unavailable device/platform capabilities or the properties
of the external file handle.
```

<a id="sym-281698"></a>

## iree_hal_file_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 92 · prototype

```
IREE_API_EXPORT void iree_hal_file_retain(iree_hal_file_t * file)
```

Комментарий исходника

```
Retains the given |file| for the caller.
```

<a id="sym-281699"></a>

## iree_hal_file_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 95 · prototype

```
IREE_API_EXPORT void iree_hal_file_release(iree_hal_file_t * file)
```

Комментарий исходника

```
Releases the given |file| from the caller.
```

<a id="sym-281700"></a>

## iree_hal_file_allowed_access

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 101 · prototype

```
IREE_API_EXPORT iree_hal_memory_access_t iree_hal_file_allowed_access(iree_hal_file_t * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-281701"></a>

## iree_hal_file_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 105 · prototype

```
IREE_API_EXPORT uint64_t iree_hal_file_length(iree_hal_file_t * file)
```

Комментарий исходника

```
Returns the total accessible range of the file.
This may be a portion of the original file backing this handle.
```

<a id="sym-281702"></a>

## iree_hal_file_storage_buffer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 111 · prototype

```
IREE_API_EXPORT iree_hal_buffer_t * iree_hal_file_storage_buffer(iree_hal_file_t * file)
```

Комментарий исходника

```
Returns an optional device-accessible storage buffer representing the file.
Available if the implementation is able to perform import/address-space
mapping/etc such that device-side transfers can directly access the resources
as if they were a normal device buffer.
```

<a id="sym-281703"></a>

## iree_hal_file_supports_synchronous_io

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 119 · prototype

```
IREE_API_EXPORT bool iree_hal_file_supports_synchronous_io(iree_hal_file_t * file)
```

Комментарий исходника

```
Returns true if the iree_hal_file_read and iree_hal_file_write APIs are
available for use on the file. Not all implementations support synchronous
I/O.
```

<a id="sym-281704"></a>

## iree_hal_file_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 125 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_file_read(iree_hal_file_t * file,uint64_t file_offset,iree_hal_buffer_t * buffer,iree_device_size_t buffer_offset,iree_device_size_t length)
```

Комментарий исходника

```
Synchronously reads a segment of |file| into |buffer|.
Blocks the caller until completed. Buffers are always host mappable.
Only available if iree_hal_file_supports_synchronous_io is true.
```

<a id="sym-281705"></a>

## iree_hal_file_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 132 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_file_write(iree_hal_file_t * file,uint64_t file_offset,iree_hal_buffer_t * buffer,iree_device_size_t buffer_offset,iree_device_size_t length)
```

Комментарий исходника

```
Synchronously writes a segment of |buffer| into |file|.
Blocks the caller until completed. Buffers are always host mappable.
Only available if iree_hal_file_supports_synchronous_io is true.
```

<a id="sym-281706"></a>

## iree_hal_file_vtable_t::iree_hal_memory_access_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 143 · prototype

```
iree_hal_file_vtable_t::iree_hal_memory_access_t(IREE_API_PTR * allowed_access)
```

Реализация для этой записи пока не установлена.

<a id="sym-281707"></a>

## iree_hal_file_vtable_t::uint64_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 145 · prototype

```
iree_hal_file_vtable_t::uint64_t(IREE_API_PTR * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-281708"></a>

## iree_hal_file_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 150 · prototype

```
iree_hal_file_vtable_t::iree_status_t(IREE_API_PTR * read)
```

Реализация для этой записи пока не установлена.

<a id="sym-281709"></a>

## iree_hal_file_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 154 · prototype

```
iree_hal_file_vtable_t::iree_status_t(IREE_API_PTR * write)
```

Реализация для этой записи пока не установлена.

<a id="sym-281710"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 160 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_file_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-281711"></a>

## iree_hal_file_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/file.h, строка 162 · prototype

```
IREE_API_EXPORT void iree_hal_file_destroy(iree_hal_file_t * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-281712"></a>

## iree_elf_machine_is_valid

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 19 · prototype

```
bool iree_elf_machine_is_valid(iree_elf_half_t machine)
```

Комментарий исходника

```
Returns true if the reported ELF machine specification is valid for the
current architecture.
```

<a id="sym-281713"></a>

## iree_elf_arch_apply_relocations

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 42 · prototype

```
iree_status_t iree_elf_arch_apply_relocations(iree_elf_relocation_state_t * state)
```

Комментарий исходника

```
Applies architecture-specific relocations.
```

<a id="sym-281714"></a>

## iree_elf_call_v_v

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 53 · prototype

```
void iree_elf_call_v_v(const void * symbol_ptr)
```

Комментарий исходника

```
Host -> ELF: void(*)(void)
```

<a id="sym-281715"></a>

## iree_elf_call_p_i

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 56 · prototype

```
void * iree_elf_call_p_i(const void * symbol_ptr,int a0)
```

Комментарий исходника

```
Host -> ELF: void*(*)(int)
```

<a id="sym-281716"></a>

## iree_elf_call_p_ip

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 59 · prototype

```
void * iree_elf_call_p_ip(const void * symbol_ptr,int a0,void * a1)
```

Комментарий исходника

```
Host -> ELF: void*(*)(int, void*)
```

<a id="sym-281717"></a>

## iree_elf_call_i_p

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 62 · prototype

```
int iree_elf_call_i_p(const void * symbol_ptr,void * a0)
```

Комментарий исходника

```
Host -> ELF: int(*)(void*)
```

<a id="sym-281718"></a>

## iree_elf_call_i_ppp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 65 · prototype

```
int iree_elf_call_i_ppp(const void * symbol_ptr,void * a0,void * a1,void * a2)
```

Комментарий исходника

```
Host -> ELF: int(*)(void*, void*, void*)
```

<a id="sym-281719"></a>

## iree_elf_call_p_ppp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 68 · prototype

```
void * iree_elf_call_p_ppp(const void * symbol_ptr,void * a0,void * a1,void * a2)
```

Комментарий исходника

```
Host -> ELF: void*(*)(void*, void*, void*)
```

<a id="sym-281720"></a>

## iree_elf_thunk_i_ppp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/arch.h, строка 71 · prototype

```
int iree_elf_thunk_i_ppp(const void * symbol_ptr,void * a0,void * a1,void * a2)
```

Комментарий исходника

```
ELF -> Host: int(*)(void*, void*, void*)
```

<a id="sym-281721"></a>

## iree_elf_module_initialize_from_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/elf_module.h, строка 75 · prototype

```
iree_status_t iree_elf_module_initialize_from_memory(iree_const_byte_span_t raw_data,const iree_elf_import_table_t * import_table,iree_allocator_t host_allocator,iree_elf_module_t * out_module)
```

Комментарий исходника

```
Initializes an ELF module from the ELF |raw_data| in memory.
|raw_data| only needs to remain valid for the initialization of the module
and may be discarded afterward.

An optional |import_table| may be specified to provide a set of symbols that
the module may import. Strong imports will not be resolved from the host
system and initialization will fail if any are not present in the provided
table.

Upon return |out_module| is initialized and ready for use with any present
.init initialization functions having been executed. To release memory
allocated by the module during loading iree_elf_module_deinitialize must be
called to unload when it is safe (no more outstanding pointers into the
loaded module, etc).
```

<a id="sym-281722"></a>

## iree_elf_module_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/elf_module.h, строка 85 · prototype

```
void iree_elf_module_deinitialize(iree_elf_module_t * module)
```

Комментарий исходника

```
Deinitializes a |module|, releasing any allocated executable or data pages.
Invalidates all symbol pointers previous retrieved from the module and any
pointer to data that may have been in the module text or rwdata.

NOTE: .fini finalizers will not be executed.
```

<a id="sym-281723"></a>

## iree_elf_module_lookup_export

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/elf_module.h, строка 88 · prototype

```
iree_status_t iree_elf_module_lookup_export(iree_elf_module_t * module,const char * symbol_name,void ** out_export)
```

Комментарий исходника

```
Returns the host pointer of an exported symbol with the given |symbol_name|.
```

<a id="sym-281724"></a>

## iree_fatelf_select

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/fatelf.h, строка 87 · prototype

```
iree_status_t iree_fatelf_select(iree_const_byte_span_t file_data,iree_const_byte_span_t * out_elf_data)
```

Комментарий исходника

```
Scans |file_data| for a FatELF header and if present selects the matching ELF
for the current system if available.
Upon return |out_elf_data| will either be the entire file if no FatELF header
was found or just the bytes of the selected ELF.
```

<a id="sym-281725"></a>

## iree_memory_view_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/platform.h, строка 64 · prototype

```
iree_status_t iree_memory_view_reserve(iree_memory_view_flags_t flags,iree_host_size_t total_length,iree_allocator_t host_allocator,void ** out_base_address)
```

Комментарий исходника

```
Reserves a range of virtual address space in the host process.
The base alignment will be that of the page granularity as specified
(normal or large) in |flags| and |total_length| will be adjusted to match.

The resulting range at |out_base_address| will be uncommitted and
inaccessible on systems with memory protection. Pages within the range must
first be committed with iree_memory_view_commit_ranges and then may have
their access permissions changed with iree_memory_view_protect_ranges.

Implemented by VirtualAlloc+MEM_RESERVE/mmap+PROT_NONE.
```

<a id="sym-281726"></a>

## iree_memory_view_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/platform.h, строка 70 · prototype

```
void iree_memory_view_release(void * base_address,iree_host_size_t total_length,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Releases a range of virtual address
```

<a id="sym-281727"></a>

## iree_memory_view_commit_ranges

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/platform.h, строка 77 · prototype

```
iree_status_t iree_memory_view_commit_ranges(void * base_address,iree_host_size_t range_count,const iree_byte_range_t * ranges,iree_memory_access_t initial_access)
```

Комментарий исходника

```
Commits pages overlapping the byte ranges defined by |byte_ranges|.
Ranges will be adjusted to the page granularity of the view.

Implemented by VirtualAlloc+MEM_COMMIT/mmap+!PROT_NONE.
```

<a id="sym-281728"></a>

## iree_memory_view_protect_ranges

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/elf/platform.h, строка 87 · prototype

```
iree_status_t iree_memory_view_protect_ranges(void * base_address,iree_host_size_t range_count,const iree_byte_range_t * ranges,iree_memory_access_t new_access)
```

Комментарий исходника

```
Changes the access protection of view byte ranges defined by |byte_ranges|.
Ranges will be adjusted to the page granularity of the view.

Implemented by VirtualProtect/mprotect:
https://docs.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualprotect
https://man7.org/linux/man-pages/man2/mprotect.2.html
```

<a id="sym-281729"></a>

## iree_hal_executable_environment_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_environment.h, строка 27 · prototype

```
void iree_hal_executable_environment_initialize(iree_allocator_t temp_allocator,iree_hal_executable_environment_v0_t * out_environment)
```

Комментарий исходника

```
Initializes |out_environment| to the default empty environment.
No imports will be available unless overridden during loading.
|temp_allocator| may be used for temporary allocations during initialization.
```

<a id="sym-281730"></a>

## iree_hal_executable_infer_elf_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_format.h, строка 31 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_infer_elf_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format and size of an ELF or FatELF executable.
Returns format strings like "embedded-elf-x86_64" or "fatelf".

|executable_data| contains the executable binary data. If data_length is 0
the function will assume at least 4 bytes are readable for magic detection.
This is UNSAFE but required for compatibility with APIs that don't provide
size information.

|executable_format_capacity| is the buffer size for the format string.
|executable_format| receives the NUL-terminated format string.

|out_inferred_size| receives the inferred size of the executable in bytes.

Returns IREE_STATUS_OUT_OF_RANGE if the format string buffer is too small.
Returns IREE_STATUS_INCOMPATIBLE if the format is not ELF or FatELF.
```

<a id="sym-281731"></a>

## iree_hal_executable_infer_dll_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_format.h, строка 52 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_infer_dll_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format and size of a PE/DLL executable.
Detects Windows PE/DLL binaries and returns format strings like
"system-dll-x86_64".

|executable_data| contains the executable binary data. If data_length is 0,
the function will assume at least 2 bytes are readable for magic detection.
This is UNSAFE but required for compatibility with APIs that don't provide
size information.

|executable_format_capacity| is the buffer size for the format string.
|executable_format| receives the NUL-terminated format string.

|out_inferred_size| receives the inferred size of the executable in bytes.

Returns IREE_STATUS_OUT_OF_RANGE if the format string buffer is too small.
Returns IREE_STATUS_INCOMPATIBLE if the format is not PE/DLL.
```

<a id="sym-281732"></a>

## iree_hal_executable_infer_macho_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_format.h, строка 73 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_infer_macho_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format and size of a Mach-O executable.
Detects Mach-O binaries and returns format strings like
"system-dylib-x86_64".

|executable_data| contains the executable binary data. If data_length is 0,
the function will assume at least 4 bytes are readable for magic detection.
This is UNSAFE but required for compatibility with APIs that don't provide
size information.

|executable_format_capacity| is the buffer size for the format string.
|executable_format| receives the NUL-terminated format string.

|out_inferred_size| receives the inferred size of the executable in bytes.

Returns IREE_STATUS_OUT_OF_RANGE if the format string buffer is too small.
Returns IREE_STATUS_INCOMPATIBLE if the format is not Mach-O.
```

<a id="sym-281733"></a>

## iree_hal_executable_infer_wasm_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_format.h, строка 95 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_infer_wasm_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format and size of a WebAssembly module.
Detects WebAssembly modules and returns "wasm_32" for standard WASM or
"wasm_64" for modules using memory64 (64-bit memory addressing).

|executable_data| contains the executable binary data. If data_length is 0,
the function will assume at least 4 bytes are readable for magic detection.
This is UNSAFE but required for compatibility with APIs that don't provide
size information.

|executable_format_capacity| is the buffer size for the format string.
|executable_format| receives the NUL-terminated format string.

|out_inferred_size| receives the inferred size of the executable in bytes.
Size inference for WASM may return 0 if not fully implemented.

Returns IREE_STATUS_OUT_OF_RANGE if the format string buffer is too small.
Returns IREE_STATUS_INCOMPATIBLE if the format is not WebAssembly.
```

<a id="sym-281734"></a>

## iree_hal_executable_infer_system_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_format.h, строка 122 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_executable_infer_system_format(iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Infers the format and size of a system-native executable.

Detects the native format for the current platform:
- Windows: PE/DLL format ("system-dll-x86_64")
- macOS: Mach-O format ("system-dylib-x86_64")
- Emscripten: WebAssembly format ("wasm_32" or "wasm_64")
- Linux/Unix: ELF/FatELF format ("system-elf-x86_64")

|executable_data| contains the executable binary data. If data_length is 0,
the function will assume at least 4 bytes are readable for magic detection.
This is UNSAFE but required for compatibility with APIs that don't provide
size information.

|executable_format_capacity| is the buffer size for the format string.
|executable_format| receives the NUL-terminated format string.

|out_inferred_size| receives the inferred size of the executable in bytes.
A size of 0 may be returned if size calculation is not supported on the
current platform for the detected format.

Returns IREE_STATUS_OUT_OF_RANGE if the format string buffer is too small.
Returns IREE_STATUS_INCOMPATIBLE if the format cannot be detected.
```

<a id="sym-281735"></a>

## demo_executable_library_query

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_demo.h, строка 45 · prototype

```
const iree_hal_executable_library_header_t ** demo_executable_library_query(iree_hal_executable_library_version_t max_version,const iree_hal_executable_environment_v0_t * environment)
```

Комментарий исходника

```
Returns a simple demo library with the following structure:

Name: 'demo_library'

[0] 'dispatch_tile_a': matmul+div
push constants: 1 (dispatch_tile_a_constants_t)
bindings: 2
[0] = R
[1] = W

[1] 'dispatch_tile_b': conv2d[512x512]
push constants: 0
bindings: 0
```

<a id="sym-281736"></a>

## iree_hal_executable_library_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 16 · prototype

```
iree_status_t iree_hal_executable_library_verify(const iree_hal_executable_params_t * executable_params,const iree_hal_executable_library_v0_t * library)
```

Комментарий исходника

```
Verifies the |library| matches the |executable_params|.
```

<a id="sym-281737"></a>

## iree_hal_executable_library_initialize_imports

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 22 · prototype

```
iree_status_t iree_hal_executable_library_initialize_imports(iree_hal_executable_environment_v0_t * environment,const iree_hal_executable_import_provider_t import_provider,const iree_hal_executable_import_table_v0_t * import_table,iree_hal_executable_import_thunk_v0_t import_thunk,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Allocates and resolves import function and context storage on |environment|
using |import_provider|. All imports will be called through |import_thunk|.
```

<a id="sym-281738"></a>

## iree_hal_executable_library_deinitialize_imports

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 32 · prototype

```
void iree_hal_executable_library_deinitialize_imports(iree_hal_executable_environment_v0_t * environment,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Frees environment imports previously allocated with
iree_hal_executable_library_allocate_imports. Must only be called after all
existing references to the environment have been dropped.
```

<a id="sym-281739"></a>

## iree_hal_executable_library_export_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 37 · prototype

```
iree_host_size_t iree_hal_executable_library_export_count(const iree_hal_executable_library_v0_t * library)
```

Комментарий исходника

```
Returns the number of exports in the library.
```

<a id="sym-281740"></a>

## iree_hal_executable_library_export_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 41 · prototype

```
iree_status_t iree_hal_executable_library_export_info(const iree_hal_executable_library_v0_t * library,iree_hal_executable_export_ordinal_t export_ordinal,iree_hal_executable_export_info_t * out_info)
```

Комментарий исходника

```
Returns information about an export at the given ordinal.
```

<a id="sym-281741"></a>

## iree_hal_executable_library_export_parameters

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 47 · prototype

```
iree_status_t iree_hal_executable_library_export_parameters(const iree_hal_executable_library_v0_t * library,iree_hal_executable_export_ordinal_t export_ordinal,iree_host_size_t capacity,iree_hal_executable_export_parameter_t * out_parameters)
```

Комментарий исходника

```
Populates parameter information for an export.
```

<a id="sym-281742"></a>

## iree_hal_executable_library_lookup_export_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 54 · prototype

```
iree_status_t iree_hal_executable_library_lookup_export_by_name(const iree_hal_executable_library_v0_t * library,iree_string_view_t name,iree_hal_executable_export_ordinal_t * out_export_ordinal)
```

Комментарий исходника

```
Looks up an export ordinal by name.
```

<a id="sym-281743"></a>

## iree_hal_executable_library_call_hook_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 62 · prototype

```
IREE_ATTRIBUTE_WEAK void iree_hal_executable_library_call_hook_begin(iree_string_view_t executable_identifier,const iree_hal_executable_library_v0_t * library,iree_host_size_t ordinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-281744"></a>

## iree_hal_executable_library_call_hook_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 65 · prototype

```
IREE_ATTRIBUTE_WEAK void iree_hal_executable_library_call_hook_end(iree_string_view_t executable_identifier,const iree_hal_executable_library_v0_t * library,iree_host_size_t ordinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-281745"></a>

## iree_hal_executable_library_publish_source_files

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 94 · prototype

```
void iree_hal_executable_library_publish_source_files(const iree_hal_executable_library_v0_t * library)
```

[Разбор связанной реализации](symbols-0282.md#sym-281747)

Комментарий исходника

```
Publishes all source files in the library to the tracing provider, if any.
```

<a id="sym-281746"></a>

## iree_hal_executable_library_call_zone_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 97 · prototype

```
iree_zone_id_t iree_hal_executable_library_call_zone_begin(iree_string_view_t executable_identifier,const iree_hal_executable_library_v0_t * library,iree_host_size_t ordinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-281747"></a>

## iree_hal_executable_library_publish_source_files

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_library_util.h, строка 107 · function

```
void iree_hal_executable_library_publish_source_files(const iree_hal_executable_library_v0_t * library)
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-281748"></a>

## iree_hal_executable_import_provider_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 56 · function

```
iree_hal_executable_import_provider_t iree_hal_executable_import_provider_null(void)
```

AST · строки 56–59

```
57 Объявляет — iree_hal_executable_import_provider_t provider = {NULL, NULL};
58 Возвращает provider
```

<a id="sym-281749"></a>

## iree_hal_executable_import_provider_try_resolve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 77 · prototype

```
iree_status_t iree_hal_executable_import_provider_try_resolve(const iree_hal_executable_import_provider_t import_provider,iree_host_size_t count,const char * const * symbol_names,void ** out_fn_ptrs,void ** out_fn_contexts,iree_hal_executable_import_resolution_t * out_resolution)
```

Комментарий исходника

```
Resolves |count| imports given |symbol_names| and stores pointers to their
implementation in |out_fn_ptrs| and optional contexts in |out_fn_contexts|.

A symbol name starting with `?` indicates that the symbol is optional and is
allowed to be resolved to NULL. Such cases will always return OK but set the
IREE_HAL_EXECUTABLE_IMPORT_RESOLUTION_MISSING_OPTIONAL resolution bit.

Any already resolved function pointers will be skipped and left unmodified.
When there's only partial availability of required imports any available
ones will still be populated and NOT_FOUND will is returned. This allows for
looping over multiple providers to populate what they can and only fails out
if all providers return NOT_FOUND for a required import.

Symbol names must be sorted alphabetically so if we cared we could use this
information to more efficiently resolve the symbols from providers (O(n)
walk vs potential O(nlogn)/O(n^2)).
```

<a id="sym-281750"></a>

## iree_hal_executable_import_is_optional

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 84 · function

```
bool iree_hal_executable_import_is_optional(const char * symbol_name)
```

AST · строки 84–90

```
89 Возвращает symbol_name ? (symbol_name[0] == '?') : false
```

<a id="sym-281751"></a>

## iree_hal_executable_loader_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 116 · prototype

```
void iree_hal_executable_loader_initialize(const void * vtable,iree_hal_executable_import_provider_t import_provider,iree_hal_executable_loader_t * out_base_loader)
```

Комментарий исходника

```
Initializes the base iree_hal_executable_loader_t type.
Called by subclasses upon allocating their loader.
```

<a id="sym-281752"></a>

## iree_hal_executable_loader_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 121 · prototype

```
void iree_hal_executable_loader_retain(iree_hal_executable_loader_t * executable_loader)
```

Комментарий исходника

```
Retains the given |executable_loader| for the caller.
```

<a id="sym-281753"></a>

## iree_hal_executable_loader_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 125 · prototype

```
void iree_hal_executable_loader_release(iree_hal_executable_loader_t * executable_loader)
```

Комментарий исходника

```
Releases the given |executable_loader| from the caller.
```

<a id="sym-281754"></a>

## iree_hal_executable_loader_infer_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 144 · prototype

```
iree_status_t iree_hal_executable_loader_infer_format(iree_hal_executable_loader_t * executable_loader,iree_hal_executable_caching_mode_t caching_mode,iree_const_byte_span_t executable_data,iree_host_size_t executable_format_capacity,char * executable_format,iree_host_size_t * out_inferred_size)
```

Комментарий исходника

```
Attempts to infer the executable format from the given |executable_data|.
Returns the format string in |executable_format| and the inferred data size
in |out_inferred_size|. The inferred size indicates the size of valid data
following the |executable_data| base pointer and may be less than the
provided size.

If the size of the data is not know callers can pass the base pointer in
|executable_data| with a 0 size. The loader will attempt to discover how many
valid bytes follow the pointer _with no bounds check_. **THIS IS UNSAFE** as
the data could trivially say it's the entire rest of memory and then we'll be
wiring that for access. CUDA (and HIP) have a terrible API, though, and this
is required to support loading their modules. This should never be used if
the size is available (file length, etc).

Returns IREE_STATUS_INCOMPATIBLE if the format could not be recognized by the
loader.
```

<a id="sym-281755"></a>

## iree_hal_executable_loader_query_support

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 154 · prototype

```
bool iree_hal_executable_loader_query_support(iree_hal_executable_loader_t * executable_loader,iree_hal_executable_caching_mode_t caching_mode,iree_string_view_t executable_format)
```

Комментарий исходника

```
Returns true if the loader can load executables of the given
|executable_format|. Note that loading may still fail if the executable uses
features not available on the current host or runtime.
```

<a id="sym-281756"></a>

## iree_hal_query_any_executable_loader_support

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 162 · prototype

```
bool iree_hal_query_any_executable_loader_support(iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_hal_executable_caching_mode_t caching_mode,iree_string_view_t executable_format)
```

Комментарий исходника

```
Returns true if any loader in the list can load executables of the given
|executable_format|. Note that loading may still fail if the executable uses
features not available on the current host or runtime.
```

<a id="sym-281757"></a>

## iree_hal_executable_loader_try_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 180 · prototype

```
iree_status_t iree_hal_executable_loader_try_load(iree_hal_executable_loader_t * executable_loader,const iree_hal_executable_params_t * executable_params,iree_host_size_t worker_capacity,iree_hal_executable_t ** out_executable)
```

Комментарий исходника

```
Tries loading the executable data provided in the given format.
May fail even if the executable is valid if it requires features not
supported by the current host or runtime (such as available architectures,
imports, etc).

Depending on loader ability the caching_mode is used to enable certain
features such as instrumented profiling. Not all formats support these
features and cooperation of both the compiler producing the executables and
the runtime loader and system are required.

Returns IREE_STATUS_CANCELLED when the loader cannot load the file in the
given format. Returns IREE_STATUS_NOT_FOUND if the executable requested is
not registered with the loader.
```

<a id="sym-281758"></a>

## iree_hal_executable_loader_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 192 · prototype

```
iree_hal_executable_loader_vtable_t::iree_status_t(IREE_API_PTR * infer_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-281759"></a>

## iree_hal_executable_loader_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_loader.h, строка 204 · prototype

```
iree_hal_executable_loader_vtable_t::iree_status_t(IREE_API_PTR * try_load)
```

Реализация для этой записи пока не установлена.

<a id="sym-281760"></a>

## iree_hal_executable_plugin_allocator_malloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin.h, строка 300 · function

```
iree_hal_executable_plugin_status_t iree_hal_executable_plugin_allocator_malloc(iree_hal_executable_plugin_allocator_t allocator,iree_host_size_t byte_length,void ** inout_ptr)
```

AST · строки 300–307

```
303 Объявляет — iree_hal_executable_plugin_allocator_alloc_params_t params = {byte_length};
304 Возвращает allocator.ctl(allocator.self, IREE_HAL_EXECUTABLE_PLUGIN_ALLOCATOR_COMMAND_MALLOC, &params, inout_ptr)
```

<a id="sym-281761"></a>

## iree_hal_executable_plugin_allocator_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin.h, строка 310 · function

```
iree_hal_executable_plugin_status_t iree_hal_executable_plugin_allocator_free(iree_hal_executable_plugin_allocator_t allocator,void * ptr)
```

Возвращает результат allocator.ctl с аргументами allocator.self, IREE_HAL_EXECUTABLE_PLUGIN_ALLOCATOR_COMMAND_FREE, /*params=*/NULL, &ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–315

```
312 Возвращает allocator.ctl(allocator.self, IREE_HAL_EXECUTABLE_PLUGIN_ALLOCATOR_COMMAND_FREE, /*params=*/NULL, &ptr)
```

<a id="sym-281762"></a>

## iree_hal_executable_plugin_import_is_optional

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin.h, строка 354 · function

```
bool iree_hal_executable_plugin_import_is_optional(const char * symbol_name)
```

AST · строки 354–360

```
359 Возвращает symbol_name ? (symbol_name[0] == '?') : false
```

<a id="sym-281763"></a>

## iree_hal_executable_plugin_strcmp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin.h, строка 362 · function

```
int iree_hal_executable_plugin_strcmp(const char * lhs,const char * rhs)
```

AST · строки 362–372

```
364 Объявляет — unsigned char lhsc = 0;
365 Объявляет — unsigned char rhsc = 0;
366 Тело цикла — do
367   Записывает в lhsc значение (unsigned char)*lhs++
368   Записывает в rhsc значение (unsigned char)*rhs++
369   Если (lhsc == '\0')
369     Возвращает lhsc - rhsc
366 Условие продолжения — (lhsc == rhsc)
371 Возвращает lhsc - rhsc
```

<a id="sym-281764"></a>

## iree_hal_executable_plugin_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 51 · prototype

```
iree_status_t iree_hal_executable_plugin_initialize(const void * vtable,iree_hal_executable_plugin_features_t required_features,const iree_hal_executable_plugin_header_t ** header_ptr,iree_host_size_t param_count,const iree_string_pair_t * params,iree_hal_executable_plugin_resolve_thunk_t resolve_thunk,iree_allocator_t host_allocator,iree_hal_executable_plugin_t * out_base_plugin)
```

Комментарий исходника

```
Initializes the base iree_hal_executable_plugin_t type using the given
|header|. Called by subclasses upon allocating their storage.

|required_features| are those the plugin must declare/use in order to load.

If initialization fails it means the plugin could not be queried or was
incompatible and the caller must clean up any resources prior to returning.

|host_allocator| is passed to the plugin to service plugin allocations.
```

<a id="sym-281765"></a>

## iree_hal_executable_plugin_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 60 · prototype

```
void iree_hal_executable_plugin_retain(iree_hal_executable_plugin_t * plugin)
```

Комментарий исходника

```
Retains the given |plugin| for the caller.
```

<a id="sym-281766"></a>

## iree_hal_executable_plugin_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 63 · prototype

```
void iree_hal_executable_plugin_release(iree_hal_executable_plugin_t * plugin)
```

Комментарий исходника

```
Releases the given |plugin| from the caller.
```

<a id="sym-281767"></a>

## iree_hal_executable_plugin_provider

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 69 · prototype

```
iree_hal_executable_import_provider_t iree_hal_executable_plugin_provider(iree_hal_executable_plugin_t * plugin)
```

Комментарий исходника

```
Returns an import provider using the plugin to resolve imports.
Note that the provider reference does not keep the plugin alive and the
caller must ensure the plugin remains live for the duration of any provider
references.
```

<a id="sym-281768"></a>

## iree_hal_executable_plugin_manager_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 88 · prototype

```
iree_status_t iree_hal_executable_plugin_manager_create(iree_host_size_t capacity,iree_allocator_t host_allocator,iree_hal_executable_plugin_manager_t ** out_manager)
```

Комментарий исходника

```
Creates a new import manager with no registered providers.
Storage for |capacity| registered providers will be allocated.
```

<a id="sym-281769"></a>

## iree_hal_executable_plugin_manager_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 93 · prototype

```
void iree_hal_executable_plugin_manager_retain(iree_hal_executable_plugin_manager_t * manager)
```

Комментарий исходника

```
Retains the given |manager| for the caller.
```

<a id="sym-281770"></a>

## iree_hal_executable_plugin_manager_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 97 · prototype

```
void iree_hal_executable_plugin_manager_release(iree_hal_executable_plugin_manager_t * manager)
```

Комментарий исходника

```
Releases the given |manager| from the caller.
```

<a id="sym-281771"></a>

## iree_hal_executable_plugin_manager_register_provider

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 103 · prototype

```
iree_status_t iree_hal_executable_plugin_manager_register_provider(iree_hal_executable_plugin_manager_t * manager,iree_hal_executable_import_provider_t provider)
```

Комментарий исходника

```
Registers the unowned |provider| at the top of the scan order.
The caller must ensure the lifetime of the provider is longer than that of
the manager.
```

<a id="sym-281772"></a>

## iree_hal_executable_plugin_manager_register_plugin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 109 · prototype

```
iree_status_t iree_hal_executable_plugin_manager_register_plugin(iree_hal_executable_plugin_manager_t * manager,iree_hal_executable_plugin_t * plugin)
```

Комментарий исходника

```
Registers the |plugin| at the top of the scan order.
The plugin will be retained for the lifetime of the manager.
```

<a id="sym-281773"></a>

## iree_hal_executable_plugin_manager_provider

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/executable_plugin_manager.h, строка 118 · prototype

```
iree_hal_executable_import_provider_t iree_hal_executable_plugin_manager_provider(iree_hal_executable_plugin_manager_t * manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-281774"></a>

## iree_hal_inline_command_buffer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/inline_command_buffer.h, строка 20 · prototype

```
iree_host_size_t iree_hal_inline_command_buffer_size(iree_hal_command_buffer_mode_t mode,iree_host_size_t binding_capacity)
```

Комментарий исходника

```
Returns the size, in bytes, of an inline command buffer.
This can be used for arena/stack allocations along with
iree_hal_inline_command_buffer_initialize/iree_hal_inline_command_buffer_deinitialize.
```

<a id="sym-281775"></a>

## iree_hal_inline_command_buffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/inline_command_buffer.h, строка 31 · prototype

```
iree_status_t iree_hal_inline_command_buffer_initialize(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_allocator_t host_allocator,iree_byte_span_t storage,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Initializes an inline synchronous one-shot single-threaded command "buffer".
This is equivalent to iree_hal_inline_command_buffer_create but uses
caller-allocated |storage| (must be at least the capacity specified by
iree_hal_inline_command_buffer_size).

NOTE: this must only be used when the command buffer handle cannot escape
the caller: attempting to use the resulting command buffer as a ref object
is invalid.
```

<a id="sym-281776"></a>

## iree_hal_inline_command_buffer_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/inline_command_buffer.h, строка 40 · prototype

```
void iree_hal_inline_command_buffer_deinitialize(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Deinitializes an inline command buffer previously initialized with
iree_hal_inline_command_buffer_initialize.
```

<a id="sym-281777"></a>

## iree_hal_inline_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/inline_command_buffer.h, строка 52 · prototype

```
iree_status_t iree_hal_inline_command_buffer_create(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Creates an inline synchronous one-shot single-threaded command "buffer".
This is designed for ultra-low latency situations where we know the command
buffer is going to be submitted with no wait semaphores indicating that it
can begin execution immediately. No inter-command-buffer scheduling will be
performed and all barriers and events are ignored.

Executes all work on the calling thread synchronously (today).

Must have IREE_HAL_COMMAND_BUFFER_MODE_ALLOW_INLINE_EXECUTION set.
```

<a id="sym-281778"></a>

## iree_hal_inline_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/inline_command_buffer.h, строка 60 · prototype

```
bool iree_hal_inline_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is an inline command buffer.
```

<a id="sym-281779"></a>

## iree_hal_embedded_elf_loader_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/embedded_elf_loader.h, строка 27 · prototype

```
iree_status_t iree_hal_embedded_elf_loader_create(iree_hal_executable_plugin_manager_t * plugin_manager,iree_allocator_t host_allocator,iree_hal_executable_loader_t ** out_executable_loader)
```

Комментарий исходника

```
Creates an executable loader that can load minimally-featured ELF dynamic
libraries on any platform. This allows us to use a single file format across
all operating systems at the cost of some missing debugging/profiling
features.
```

<a id="sym-281780"></a>

## iree_hal_create_all_available_executable_loaders

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/registration/init.h, строка 44 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_create_all_available_executable_loaders(iree_hal_executable_plugin_manager_t * plugin_manager,iree_host_size_t capacity,iree_host_size_t * out_count,iree_hal_executable_loader_t ** loaders,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Queries and creates all linked in executable library loaders and retains them
in the |out_loaders| list. |out_count| contains the total number of loaders.
If there is not enough |capacity| to store all of the loaders
IREE_STATUS_OUT_OF_RANGE is returned and |out_count| is set to the required
capacity. Loaders are retained upon return and must be released by the
caller.

Default options are used to create the loaders. If customization is required
then callers should create the loaders themselves.

Usage:
iree_host_size_t count = 0;
iree_hal_executable_loader_t* loaders[8] = {NULL};
IREE_RETURN_IF_ERROR(iree_hal_create_all_available_executable_loaders(
plugin_manager,
IREE_ARRAYSIZE(loaders), &count, loaders,
host_allocator));
...
// use up to count loaders
...
for (iree_host_size_t i = 0; i < count; ++i) {
iree_hal_executable_loader_release(loaders[i]);
}
```

<a id="sym-281781"></a>

## iree_hal_create_executable_loader_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/registration/init.h, строка 51 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_create_executable_loader_by_name(iree_string_view_t name,iree_hal_executable_plugin_manager_t * plugin_manager,iree_allocator_t host_allocator,iree_hal_executable_loader_t ** out_executable_loader)
```

Комментарий исходника

```
Creates an executable loader with the given |name|.
|out_executable_loader| must be released by the caller.
```

<a id="sym-281782"></a>

## iree_hal_static_library_loader_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/static_library_loader.h, строка 36 · prototype

```
iree_status_t iree_hal_static_library_loader_create(iree_host_size_t library_count,const iree_hal_executable_library_query_fn_t * library_query_fns,iree_hal_executable_import_provider_t import_provider,iree_allocator_t host_allocator,iree_hal_executable_loader_t ** out_executable_loader)
```

Комментарий исходника

```
Creates a library loader that exposes the provided libraries to the HAL for
use as executables.

This loader will handle executable formats of 'static'. Version checks will
ensure that the IREE compiler-produced static library version is one that the
runtime can support.

The name defined on each library will be used to lookup the executables and
must match with the names used during compilation exactly. The
iree_hal_executable_params_t used to reference the executables will contain
the library name and be used to lookup the library in the list.

Multiple static library loaders can be registered in cases when several
independent sets of libraries are linked in however duplicate names both
within and across loaders will result in undefined behavior.
```

<a id="sym-281783"></a>

## iree_hal_system_library_loader_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/system_library_loader.h, строка 29 · prototype

```
iree_status_t iree_hal_system_library_loader_create(iree_hal_executable_plugin_manager_t * plugin_manager,iree_allocator_t host_allocator,iree_hal_executable_loader_t ** out_executable_loader)
```

Комментарий исходника

```
Creates an executable loader that can load files from platform-supported
dynamic libraries (such as .dylib on darwin, .so on linux, .dll on windows).

This uses the legacy "dylib"-style format that will be deleted soon and is
only a placeholder until the compiler can be switched to output
iree_hal_executable_library_t-compatible files.
```

<a id="sym-281784"></a>

## iree_hal_vmvx_module_loader_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/vmvx_module_loader.h, строка 37 · prototype

```
iree_status_t iree_hal_vmvx_module_loader_create(iree_vm_instance_t * instance,iree_host_size_t user_module_count,iree_vm_module_t ** user_modules,iree_allocator_t host_allocator,iree_hal_executable_loader_t ** out_executable_loader)
```

Комментарий исходника

```
Creates an executable loader that can load compiled IREE VM bytecode modules
using the VMVX module. |instance| will be used for all loaded contexts.

Users may optionally provide additional VM modules that will be linked into
the context after the VMVX module such that it can be referenced and before
the generated bytecode modules such that they can be used to resolve imports.
Modules are retained for the lifetime of the loader and may be instantiated
in many contexts. Modules must be thread-safe and ideally have no thread
synchronization requirements.

Compiled VMVX programs that use the user-provided modules are encouraged to
use optional imports so that they can still function when the specialized
user modules are not available. It's also encouraged to create abstract
modules to avoid combinatorial explosions in required modules: prefer to have
modules focused around operations instead of implementations (no `avx512` and
`arm-sve` modules, etc).
```

<a id="sym-281785"></a>

## iree_hal_vmvx_module_loader_create_isolated

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/loaders/vmvx_module_loader.h, строка 44 · prototype

```
iree_status_t iree_hal_vmvx_module_loader_create_isolated(iree_host_size_t user_module_count,iree_vm_module_t ** user_modules,iree_allocator_t host_allocator,iree_hal_executable_loader_t ** out_executable_loader)
```

Комментарий исходника

```
Creates an executable loader that can load compiled IREE VM bytecode modules
using the VMVX module. Uses an isolated VM instance.
```

<a id="sym-281786"></a>

## iree_hal_local_executable_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable.h, строка 35 · prototype

```
iree_hal_local_executable_vtable_t::iree_status_t(IREE_API_PTR * issue_call)
```

Реализация для этой записи пока не установлена.

<a id="sym-281787"></a>

## iree_hal_local_executable_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable.h, строка 43 · prototype

```
void iree_hal_local_executable_initialize(const iree_hal_local_executable_vtable_t * vtable,iree_allocator_t host_allocator,iree_hal_local_executable_t * out_base_executable)
```

Комментарий исходника

```
Initializes the local executable base type.
```

<a id="sym-281788"></a>

## iree_hal_local_executable_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable.h, строка 48 · prototype

```
void iree_hal_local_executable_deinitialize(iree_hal_local_executable_t * base_executable)
```

Реализация для этой записи пока не установлена.

<a id="sym-281789"></a>

## iree_hal_local_executable_cast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable.h, строка 51 · prototype

```
iree_hal_local_executable_t * iree_hal_local_executable_cast(iree_hal_executable_t * base_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281790"></a>

## iree_hal_local_executable_issue_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable.h, строка 54 · prototype

```
iree_status_t iree_hal_local_executable_issue_call(iree_hal_local_executable_t * executable,iree_host_size_t ordinal,const iree_hal_executable_dispatch_state_v0_t * dispatch_state,const iree_hal_executable_workgroup_state_v0_t * workgroup_state,uint32_t worker_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-281791"></a>

## iree_hal_local_executable_issue_dispatch_inline

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable.h, строка 60 · prototype

```
iree_status_t iree_hal_local_executable_issue_dispatch_inline(iree_hal_local_executable_t * executable,iree_host_size_t ordinal,const iree_hal_executable_dispatch_state_v0_t * dispatch_state,uint32_t processor_id,iree_byte_span_t local_memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-281792"></a>

## iree_hal_local_executable_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/local_executable_cache.h, строка 26 · prototype

```
iree_status_t iree_hal_local_executable_cache_create(iree_string_view_t identifier,iree_host_size_t worker_capacity,iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_allocator_t host_allocator,iree_hal_executable_cache_t ** out_executable_cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-281793"></a>

## iree_hal_embedded_elf_executable_plugin_load_from_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/embedded_elf_plugin.h, строка 30 · prototype

```
iree_status_t iree_hal_embedded_elf_executable_plugin_load_from_memory(iree_const_byte_span_t buffer,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_executable_plugin_t ** out_plugin)
```

Комментарий исходника

```
Loads a standalone embedded ELF executable import plugin from the given
in-memory |buffer|. The plugin will be loaded and verified for compatibility.
Only ELFs compiled for portable deployment and declaring the
IREE_HAL_EXECUTABLE_PLUGIN_FEATURE_STANDALONE feature are supported.

Optionally key-value parameters may be provided to the plugin on
initialization. They strings referenced need only exist during creation and
plugins will clone any they need to retain.

|host_allocator| will be used to create the plugin wrapper and be passed to
the plugin to service all additional allocation requests it may have. It must
remain valid for the lifetime of the plugin.
```

<a id="sym-281794"></a>

## iree_hal_embedded_elf_executable_plugin_load_from_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/embedded_elf_plugin.h, строка 39 · prototype

```
iree_status_t iree_hal_embedded_elf_executable_plugin_load_from_file(iree_string_view_t path,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_executable_plugin_t ** out_plugin)
```

Комментарий исходника

```
Loads a standalone embedded ELF executable import plugin from the given
file |path|. See iree_hal_embedded_elf_executable_plugin_load_from_memory
for more information.
```

<a id="sym-281795"></a>

## iree_hal_executable_plugin_manager_create_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/registration/init.h, строка 23 · prototype

```
iree_status_t iree_hal_executable_plugin_manager_create_from_flags(iree_allocator_t host_allocator,iree_hal_executable_plugin_manager_t ** out_manager)
```

Комментарий исходника

```
Creates a plugin manager and registers all plugins in the
--executable_plugin= flag list. Fails if any declared plugin cannot be
loaded or is unsupported in this runtime configuration.  The plugins will be
appended to the registry; import resolution happens in reverse registration
order such that the last plugin registered will be scanned first.
```

<a id="sym-281796"></a>

## iree_hal_register_executable_plugins_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/registration/init.h, строка 32 · prototype

```
iree_status_t iree_hal_register_executable_plugins_from_flags(iree_hal_executable_plugin_manager_t * manager,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Registers all plugins in the --executable_plugin= flag list. Fails if any
declared plugin cannot be loaded or is unsupported in this runtime
configuration. The plugins will be appended to the registry; import
resolution happens in reverse registration order such that the last plugin
registered will be scanned first.
```

<a id="sym-281797"></a>

## iree_hal_register_executable_plugin_from_spec

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/registration/init.h, строка 39 · prototype

```
iree_status_t iree_hal_register_executable_plugin_from_spec(iree_hal_executable_plugin_manager_t * manager,iree_string_view_t spec,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Registers a plugin with the given |spec| matching the flag value of
--executable_plugin=. This allows for binding layers to load plugins
programmatically using the same style the flag uses.
```

<a id="sym-281798"></a>

## iree_hal_static_executable_plugin_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/static_plugin.h, строка 28 · prototype

```
iree_status_t iree_hal_static_executable_plugin_create(iree_hal_executable_plugin_query_fn_t query_fn,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_executable_plugin_t ** out_plugin)
```

Комментарий исходника

```
Creates a statically-declared executable import plugin available from the
given |query_fn|. The plugin will be loaded and verified for compatibility.

Optionally key-value parameters may be provided to the plugin on
initialization. They strings referenced need only exist during creation and
plugins will clone any they need to retain.

|host_allocator| will be used to create the plugin wrapper and be passed to
the plugin to service all additional allocation requests it may have. It must
remain valid for the lifetime of the plugin.
```

<a id="sym-281799"></a>

## iree_hal_system_library_executable_plugin_load_from_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/system_library_plugin.h, строка 31 · prototype

```
iree_status_t iree_hal_system_library_executable_plugin_load_from_memory(iree_string_view_t identifier,iree_const_byte_span_t buffer,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_executable_plugin_t ** out_plugin)
```

Комментарий исходника

```
Loads a system dynamic library executable import plugin from the given
in-memory |buffer|. The plugin will be loaded and verified for compatibility.
The system-provided loader will be used and symbols may be resolved outside
of the plugin mechanism. Plugins may use TLS, create threads, use their own
allocators (but shouldn't!) and have other massively side-effecting behavior.

Optionally key-value parameters may be provided to the plugin on
initialization. They strings referenced need only exist during creation and
plugins will clone any they need to retain.

|host_allocator| will be used to create the plugin wrapper and be passed to
the plugin to service all additional allocation requests it may have. It must
remain valid for the lifetime of the plugin.
```

<a id="sym-281800"></a>

## iree_hal_system_library_executable_plugin_load_from_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/local/plugins/system_library_plugin.h, строка 39 · prototype

```
iree_status_t iree_hal_system_library_executable_plugin_load_from_file(const char * path,iree_host_size_t param_count,const iree_string_pair_t * params,iree_allocator_t host_allocator,iree_hal_executable_plugin_t ** out_plugin)
```

Комментарий исходника

```
Loads a system dynamic library executable import plugin from the given
file |path|. See iree_hal_system_library_executable_plugin_load_from_memory
for more information.
```

<a id="sym-281801"></a>

## iree_hal_resource_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/resource.h, строка 68 · function

```
void iree_hal_resource_initialize(const void * vtable,iree_hal_resource_t * out_resource)
```

AST · строки 68–72

```
70 Вызывает iree_atomic_ref_count_init(&out_resource->ref_count)
71 Записывает в out_resource->vtable значение vtable
```

<a id="sym-281802"></a>

## iree_hal_resource_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/resource.h, строка 75 · function

```
void iree_hal_resource_retain(const void * any_resource)
```

AST · строки 75–80

```
76 Объявляет — iree_hal_resource_t* resource = (iree_hal_resource_t*)any_resource;
77 Если (IREE_LIKELY(resource))
78   Вызывает iree_atomic_ref_count_inc(&resource->ref_count)
```

<a id="sym-281803"></a>

## iree_hal_resource_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/resource.h, строка 86 · function

```
void iree_hal_resource_release(const void * any_resource)
```

AST · строки 86–92

```
87 Объявляет — iree_hal_resource_t* resource = (iree_hal_resource_t*)any_resource;
88 Если (IREE_LIKELY(resource) && iree_atomic_ref_count_dec(&resource->ref_count) == 1)
90   Вызывает ((iree_hal_resource_vtable_t*)resource->vtable)->destroy(resource)
```

<a id="sym-281804"></a>

## iree_hal_resource_is

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/resource.h, строка 99 · function

```
bool iree_hal_resource_is(const void * resource,const void * vtable)
```

AST · строки 99–103

```
101 Возвращает resource ? ((const iree_hal_resource_t*)resource)->vtable == vtable : false
```

<a id="sym-281805"></a>

## iree_hal_status_as_semaphore_failure

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 116 · function

```
uint64_t iree_hal_status_as_semaphore_failure(iree_status_t status)
```

AST · строки 116–120

```
118 Возвращает IREE_HAL_SEMAPHORE_FAILURE_VALUE_STATUS_BIT | ((uint64_t)(uintptr_t)status)
```

<a id="sym-281806"></a>

## iree_hal_semaphore_failure_as_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 126 · function

```
iree_status_t iree_hal_semaphore_failure_as_status(uint64_t value)
```

AST · строки 126–147

```
128 Если (value >= IREE_HAL_SEMAPHORE_FAILURE_VALUE)
129   Если (value & IREE_HAL_SEMAPHORE_FAILURE_VALUE_STATUS_BIT)
139     Возвращает iree_status_clone( (iree_status_t)(intptr_t)(((int64_t)value << 1) >> 1))
141   Иначе
142     Возвращает iree_status_from_code(IREE_STATUS_INTERNAL)
144 Иначе
145   Возвращает iree_ok_status()
```

<a id="sym-281807"></a>

## iree_hal_semaphore_failure_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 150 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree_hal_semaphore_failure_free(uint64_t value)
```

AST · строки 150–155

```
152 Если (value & IREE_HAL_SEMAPHORE_FAILURE_VALUE_STATUS_BIT)
153   Вызывает iree_status_free((iree_status_t)(intptr_t)(((int64_t)value << 1) >> 1))
```

<a id="sym-281808"></a>

## iree_hal_semaphore_compatibility_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 207 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_compatibility_parse(iree_string_view_t value,iree_hal_semaphore_compatibility_t * out_value)
```

Комментарий исходника

```
Parses a semaphore compatibility bitfield from a string.
See iree_bitfield_parse for usage.
```

<a id="sym-281809"></a>

## iree_hal_semaphore_compatibility_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 212 · prototype

```
IREE_API_EXPORT iree_string_view_t iree_hal_semaphore_compatibility_format(iree_hal_semaphore_compatibility_t value,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Formats a semaphore compatibility bitfield as a string.
See iree_bitfield_format for usage.
```

<a id="sym-281810"></a>

## iree_hal_semaphore_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 341 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_create(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,uint64_t initial_value,iree_hal_semaphore_flags_t flags,iree_hal_semaphore_t ** out_semaphore)
```

Комментарий исходника

```
Creates a semaphore that can be used with command queues owned by this
device. To use the semaphores with other devices or instances they must
first be exported.

By default the |queue_affinity| is a hint to the implementation of which
queues on the |device| will signal or wait on the semaphore. If
IREE_HAL_SEMAPHORE_FLAG_DEVICE_LOCAL is specified the |queue_affinity| will
indicate the semaphore is _only_ signaled or waited on those specific queues.
```

<a id="sym-281811"></a>

## iree_hal_semaphore_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 347 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_retain(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Retains the given |semaphore| for the caller.
```

<a id="sym-281812"></a>

## iree_hal_semaphore_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 350 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_release(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Releases the given |semaphore| from the caller.
```

<a id="sym-281813"></a>

## iree_hal_semaphore_query

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 364 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_query(iree_hal_semaphore_t * semaphore,uint64_t * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281814"></a>

## iree_hal_semaphore_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 369 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_signal(iree_hal_semaphore_t * semaphore,uint64_t new_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281815"></a>

## iree_hal_semaphore_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 375 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_fail(iree_hal_semaphore_t * semaphore,iree_status_t status)
```

Комментарий исходника

```
Signals the |semaphore| with a failure. The |status| will be returned from
iree_hal_semaphore_query and iree_hal_semaphore_signal for the lifetime
of the semaphore. Ownership of the status transfers to the semaphore and
callers must clone it if they wish to retain it.
```

<a id="sym-281816"></a>

## iree_hal_semaphore_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 392 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_wait(iree_hal_semaphore_t * semaphore,uint64_t value,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281817"></a>

## iree_hal_semaphore_await

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 398 · prototype

```
IREE_API_EXPORT iree_wait_source_t iree_hal_semaphore_await(iree_hal_semaphore_t * semaphore,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-281818"></a>

## iree_hal_semaphore_import_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 410 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_import_timepoint(iree_hal_semaphore_t * semaphore,uint64_t value,iree_hal_queue_affinity_t queue_affinity,iree_hal_external_timepoint_t external_timepoint)
```

Комментарий исходника

```
Imports a timepoint at |value| on the |semaphore| timeline from an external
timepoint object. Always prefer iree_hal_semaphore_import and
iree_hal_semaphore_export when supported to avoid additional timepoint
tracking overhead and churn on the returned timepoint objects.
See the iree_hal_external_timepoint_type_t enum for more information.
```

<a id="sym-281819"></a>

## iree_hal_semaphore_export_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 420 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_export_timepoint(iree_hal_semaphore_t * semaphore,uint64_t value,iree_hal_queue_affinity_t queue_affinity,iree_hal_external_timepoint_type_t requested_type,iree_hal_external_timepoint_flags_t requested_flags,iree_hal_external_timepoint_t * IREE_RESTRICT out_external_timepoint)
```

Комментарий исходника

```
Exports a timepoint at |value| on the |semaphore| timeline as an external
timepoint object. Always prefer iree_hal_semaphore_import and
iree_hal_semaphore_export when supported to avoid additional timepoint
tracking overhead and churn on the returned timepoint objects.
See the iree_hal_external_timepoint_type_t enum for more information.
```

<a id="sym-281820"></a>

## iree_hal_semaphore_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 442 · function

```
iree_hal_semaphore_list_t iree_hal_semaphore_list_empty(void)
```

AST · строки 442–445

```
443 Объявляет — iree_hal_semaphore_list_t list = {0};
444 Возвращает list
```

<a id="sym-281821"></a>

## iree_hal_semaphore_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 448 · function

```
bool iree_hal_semaphore_list_is_empty(iree_hal_semaphore_list_t semaphore_list)
```

Результат определяет оператор == для левого операнда semaphore_list.count и правого операнда 0.

AST · строки 448–451

```
450 Возвращает semaphore_list.count == 0
```

<a id="sym-281822"></a>

## iree_hal_semaphore_list_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 454 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_list_retain(iree_hal_semaphore_list_t semaphore_list)
```

Комментарий исходника

```
Retains each semaphore in the semaphore list.
```

<a id="sym-281823"></a>

## iree_hal_semaphore_list_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 458 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_list_release(iree_hal_semaphore_list_t semaphore_list)
```

Комментарий исходника

```
Releases each semaphore in the semaphore list.
```

<a id="sym-281824"></a>

## iree_hal_semaphore_list_poll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 463 · prototype

```
IREE_API_EXPORT bool iree_hal_semaphore_list_poll(iree_hal_semaphore_list_t semaphore_list)
```

Комментарий исходника

```
Returns true if all semaphores in the list have reached the specified payload
values and false otherwise (or if any have failed).
```

<a id="sym-281825"></a>

## iree_hal_semaphore_list_signal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 468 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_list_signal(iree_hal_semaphore_list_t semaphore_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-281826"></a>

## iree_hal_semaphore_list_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 473 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_list_fail(iree_hal_semaphore_list_t semaphore_list,iree_status_t signal_status)
```

Комментарий исходника

```
Signals each semaphore in |semaphore_list| to indicate failure with
|signal_status|.
Takes ownership of |signal_status|.
```

<a id="sym-281827"></a>

## iree_hal_semaphore_list_wait

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 494 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_semaphore_list_wait(iree_hal_semaphore_list_t semaphore_list,iree_timeout_t timeout,iree_hal_wait_flags_t flags)
```

Комментарий исходника

```
Blocks the caller until all semaphore timepoints are reached or the |timeout|
elapses.

Returns success if the wait is successful and all semaphores reached their
timepoints successfully.

Returns IREE_STATUS_DEADLINE_EXCEEDED if the |timeout| elapses without all
timepoints being reached. If an asynchronous failure occurred on any timeline
this will return the failure status that was set immediately.

Returns IREE_STATUS_ABORTED if one or more semaphores has failed. Callers can
use iree_hal_semaphore_query to get the status from each.

NOTE: this is not the most optimal way to wait on semaphores; if at all
possible use a single wait on a single semaphore to avoid additional
overheads in multiplexing fences across device implementations. This list
wait should be used to perform a join that will propagate failures from any
semaphore used in timepoints.
```

<a id="sym-281828"></a>

## iree_hal_semaphore_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 505 · prototype

```
iree_hal_semaphore_vtable_t::iree_status_t(IREE_API_PTR * query)
```

Реализация для этой записи пока не установлена.

<a id="sym-281829"></a>

## iree_hal_semaphore_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 507 · prototype

```
iree_hal_semaphore_vtable_t::iree_status_t(IREE_API_PTR * signal)
```

Реализация для этой записи пока не установлена.

<a id="sym-281830"></a>

## iree_hal_semaphore_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 512 · prototype

```
iree_hal_semaphore_vtable_t::iree_status_t(IREE_API_PTR * wait)
```

Реализация для этой записи пока не установлена.

<a id="sym-281831"></a>

## iree_hal_semaphore_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 516 · prototype

```
iree_hal_semaphore_vtable_t::iree_status_t(IREE_API_PTR * import_timepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-281832"></a>

## iree_hal_semaphore_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 520 · prototype

```
iree_hal_semaphore_vtable_t::iree_status_t(IREE_API_PTR * export_timepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-281833"></a>

## IREE_HAL_ASSERT_VTABLE_LAYOUT

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 527 · prototype

```
IREE_HAL_ASSERT_VTABLE_LAYOUT(iree_hal_semaphore_vtable_t)
```

[Одноимённые определения макроса](macros.md#macro-698)

<a id="sym-281834"></a>

## iree_hal_semaphore_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 529 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_destroy(iree_hal_semaphore_t * semaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-281835"></a>

## iree_hal_semaphore_list_erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/semaphore.h, строка 534 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_list_erase(iree_hal_semaphore_list_t * semaphore_list,iree_host_size_t i)
```

Комментарий исходника

```
Erases the i-th semaphore from the list in-place with O(1).
Expects that the index |i| is in bounds.
```

<a id="sym-281836"></a>

## iree_hal_parse_shape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 23 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_parse_shape(iree_string_view_t value,iree_host_size_t shape_capacity,iree_host_size_t * out_shape_rank,iree_hal_dim_t * out_shape)
```

Комментарий исходника

```
Parses a serialized set of shape dimensions using the canonical shape format
(the same as produced by iree_hal_format_shape).
```

<a id="sym-281837"></a>

## iree_hal_format_shape

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 31 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_format_shape(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-281838"></a>

## iree_hal_append_shape_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 36 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_append_shape_string(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_string_builder_t * string_builder)
```

Комментарий исходника

```
Appends shape dimensions to |string_builder| in a `4x5x6` format.
```

<a id="sym-281839"></a>

## iree_hal_parse_element_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 43 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_parse_element_type(iree_string_view_t value,iree_hal_element_type_t * out_element_type)
```

Комментарий исходника

```
Parses a serialized iree_hal_element_type_t and sets |out_element_type| if
it is valid. The format is the same as produced by
iree_hal_format_element_type.
```

<a id="sym-281840"></a>

## iree_hal_format_element_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 52 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_format_element_type(iree_hal_element_type_t element_type,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Converts an iree_hal_element_type_t enum value to a canonical string
representation, like `IREE_HAL_ELEMENT_TYPE_FLOAT_16` to `f16`.
|buffer_capacity| defines the size of |buffer| in bytes and
|out_buffer_length| will return the string length in characters.

Follows the standard API string formatting rules. See iree/base/api.h.
```

<a id="sym-281841"></a>

## iree_hal_append_element_type_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 58 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_append_element_type_string(iree_hal_element_type_t element_type,iree_string_builder_t * string_builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-281842"></a>

## iree_hal_parse_shape_and_element_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 64 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_parse_shape_and_element_type(iree_string_view_t value,iree_host_size_t shape_capacity,iree_host_size_t * out_shape_rank,iree_hal_dim_t * out_shape,iree_hal_element_type_t * out_element_type)
```

Комментарий исходника

```
Parses a shape and type from a `[shape]x[type]` string |value|.
Behaves the same as calling iree_hal_parse_shape and
iree_hal_parse_element_type. Ignores any trailing `=`.
```

<a id="sym-281843"></a>

## iree_hal_append_shape_and_element_type_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 70 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_append_shape_and_element_type_string(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_string_builder_t * string_builder)
```

Комментарий исходника

```
Appends shape dimensions and element type to |string_builder| as `4x5xf32`.
```

<a id="sym-281844"></a>

## iree_hal_parse_element

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 79 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_parse_element(iree_string_view_t data_str,iree_hal_element_type_t element_type,iree_byte_span_t data_ptr)
```

Комментарий исходника

```
Parses a serialized element of |element_type| to its in-memory form.
|data_ptr| must be at least large enough to contain the bytes of the element.
For example, "1.2" of type IREE_HAL_ELEMENT_TYPE_FLOAT32 will write the 4
byte float value of 1.2 to |data_ptr|.
```

<a id="sym-281845"></a>

## iree_hal_format_element

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 91 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_format_element(iree_const_byte_span_t data,iree_hal_element_type_t element_type,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Converts a single element of |element_type| to a string.

|buffer_capacity| defines the size of |buffer| in bytes and
|out_buffer_length| will return the string length in characters. Returns
IREE_STATUS_OUT_OF_RANGE if the buffer capacity is insufficient to hold the
formatted elements and |out_buffer_length| will contain the required size.

Follows the standard API string formatting rules. See iree/base/api.h.
```

<a id="sym-281846"></a>

## iree_hal_parse_buffer_elements

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 101 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_parse_buffer_elements(iree_string_view_t data_str,iree_hal_element_type_t element_type,iree_byte_span_t data_ptr)
```

Комментарий исходника

```
Parses a serialized set of elements of the given |element_type|.
The resulting parsed data is written to |data_ptr|, which must be at least
large enough to contain the parsed elements. The format is the same as
produced by iree_hal_format_buffer_elements. Supports additional inputs of
empty to denote a 0 fill and a single element to denote a splat.
```

<a id="sym-281847"></a>

## iree_hal_format_buffer_elements

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/string_util.h, строка 118 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_format_buffer_elements(iree_const_byte_span_t data,iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_host_size_t max_element_count,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Converts a shaped buffer of |element_type| elements to a string.
This will include []'s to denote each dimension, for example for a shape of
2x3 the elements will be formatted as `[1 2 3][4 5 6]`.

|max_element_count| can be used to limit the total number of elements printed
when the count may be large. Elided elements will be replaced with `...`.

|buffer_capacity| defines the size of |buffer| in bytes and
|out_buffer_length| will return the string length in characters. Returns
IREE_STATUS_OUT_OF_RANGE if the buffer capacity is insufficient to hold the
formatted elements and |out_buffer_length| will contain the required size.

Follows the standard API string formatting rules. See iree/base/api.h.
```

<a id="sym-281848"></a>

## iree_hal_mock_device_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/testing/mock_device.h, строка 42 · prototype

```
void iree_hal_mock_device_options_initialize(iree_hal_mock_device_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| with safe defaults (empty identifier, zeroed
capabilities).
```

<a id="sym-281849"></a>

## iree_hal_mock_device_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/testing/mock_device.h, строка 48 · prototype

```
iree_status_t iree_hal_mock_device_create(const iree_hal_mock_device_options_t * options,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a mock HAL device with the given |options|.
The identifier string is copied into the device's own storage.
|out_device| must be released by the caller (see iree_hal_device_release).
```

<a id="sym-281850"></a>

## iree_hal_topology_edge_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 95 · function

```
iree_hal_topology_edge_t iree_hal_topology_edge_empty(void)
```

AST · строки 95–98

```
96 Объявляет — iree_hal_topology_edge_t edge = {0, 0};
97 Возвращает edge
```

<a id="sym-281851"></a>

## iree_hal_topology_edge_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 101 · function

```
bool iree_hal_topology_edge_is_empty(iree_hal_topology_edge_t edge)
```

AST · строки 101–104

```
103 Возвращает edge.lo == 0 && edge.hi == 0
```

<a id="sym-281852"></a>

## iree_hal_resource_origin_undefined

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 245 · function

```
iree_hal_resource_origin_t iree_hal_resource_origin_undefined(void)
```

AST · строки 245–252

```
247 Объявляет — iree_hal_resource_origin_t origin = { /*.self_edge=*/0, /*.topology_index=*/IREE_HAL_TOPOLOGY_DEVICE_ORDINAL_INVALID, };
251 Возвращает origin
```

<a id="sym-281853"></a>

## iree_hal_topology_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 293 · function

```
iree_hal_topology_t iree_hal_topology_empty(void)
```

AST · строки 293–296

```
294 Объявляет — iree_hal_topology_t topology = {0};
295 Возвращает topology
```

<a id="sym-281854"></a>

## iree_hal_topology_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 299 · function

```
bool iree_hal_topology_is_empty(const iree_hal_topology_t * topology)
```

Результат определяет оператор == для левого операнда topology->device_count и правого операнда 0.

AST · строки 299–302

```
301 Возвращает topology->device_count == 0
```

<a id="sym-281855"></a>

## iree_hal_topology_device_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 305 · function

```
uint32_t iree_hal_topology_device_count(const iree_hal_topology_t * topology)
```

AST · строки 305–308

```
307 Возвращает topology->device_count
```

<a id="sym-281856"></a>

## iree_hal_topology_query_edge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 312 · function

```
iree_hal_topology_edge_t iree_hal_topology_query_edge(const iree_hal_topology_t * topology,uint32_t src_ordinal,uint32_t dst_ordinal)
```

AST · строки 312–323

```
315 Вызывает IREE_ASSERT_LT(src_ordinal, topology->device_count)
316 Вызывает IREE_ASSERT_LT(dst_ordinal, topology->device_count)
317 Если (src_ordinal >= topology->device_count || dst_ordinal >= topology->device_count)
319   Объявляет — iree_hal_topology_edge_t empty = {0, 0};
320   Возвращает empty
322 Возвращает topology->edges[src_ordinal * topology->device_count + dst_ordinal]
```

<a id="sym-281857"></a>

## iree_hal_topology_edge_wait_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 345 · function

```
iree_hal_topology_interop_mode_t iree_hal_topology_edge_wait_mode(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 345–348

```
347 Возвращает (word >> 0) & 0x3ull
```

<a id="sym-281858"></a>

## iree_hal_topology_edge_signal_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 363 · function

```
iree_hal_topology_interop_mode_t iree_hal_topology_edge_signal_mode(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 363–366

```
365 Возвращает (word >> 2) & 0x3ull
```

<a id="sym-281859"></a>

## iree_hal_topology_edge_buffer_read_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 381 · function

```
iree_hal_topology_interop_mode_t iree_hal_topology_edge_buffer_read_mode(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 381–384

```
383 Возвращает (word >> 4) & 0x3ull
```

<a id="sym-281860"></a>

## iree_hal_topology_edge_buffer_write_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 398 · function

```
iree_hal_topology_interop_mode_t iree_hal_topology_edge_buffer_write_mode(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 398–401

```
400 Возвращает (word >> 6) & 0x3ull
```

<a id="sym-281861"></a>

## iree_hal_topology_edge_capability_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 422 · function

```
iree_hal_topology_capability_t iree_hal_topology_edge_capability_flags(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 422–425

```
424 Возвращает (word >> 8) & 0xFFFFull
```

<a id="sym-281862"></a>

## iree_hal_topology_edge_wait_cost

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 440 · function

```
uint8_t iree_hal_topology_edge_wait_cost(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 440–443

```
442 Возвращает (word >> 24) & 0xFull
```

<a id="sym-281863"></a>

## iree_hal_topology_edge_signal_cost

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 458 · function

```
uint8_t iree_hal_topology_edge_signal_cost(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 458–461

```
460 Возвращает (word >> 28) & 0xFull
```

<a id="sym-281864"></a>

## iree_hal_topology_edge_copy_cost

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 476 · function

```
uint8_t iree_hal_topology_edge_copy_cost(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 476–479

```
478 Возвращает (word >> 32) & 0xFull
```

<a id="sym-281865"></a>

## iree_hal_topology_edge_latency_class

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 494 · function

```
uint8_t iree_hal_topology_edge_latency_class(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 494–497

```
496 Возвращает (word >> 36) & 0xFull
```

<a id="sym-281866"></a>

## iree_hal_topology_edge_numa_distance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 513 · function

```
uint8_t iree_hal_topology_edge_numa_distance(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 513–516

```
515 Возвращает (word >> 40) & 0xFull
```

<a id="sym-281867"></a>

## iree_hal_topology_edge_link_class

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 534 · function

```
iree_hal_topology_link_class_t iree_hal_topology_edge_link_class(iree_hal_topology_edge_scheduling_word_t word)
```

AST · строки 534–537

```
536 Возвращает (word >> 44) & 0x7ull
```

<a id="sym-281868"></a>

## iree_hal_topology_edge_semaphore_import_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 555 · function

```
iree_hal_topology_handle_type_t iree_hal_topology_edge_semaphore_import_types(iree_hal_topology_edge_interop_word_t word)
```

AST · строки 555–558

```
557 Возвращает (word >> 0) & 0xFFull
```

<a id="sym-281869"></a>

## iree_hal_topology_edge_semaphore_export_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 567 · function

```
iree_hal_topology_handle_type_t iree_hal_topology_edge_semaphore_export_types(iree_hal_topology_edge_interop_word_t word)
```

AST · строки 567–570

```
569 Возвращает (word >> 8) & 0xFFull
```

<a id="sym-281870"></a>

## iree_hal_topology_edge_buffer_import_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 581 · function

```
iree_hal_topology_handle_type_t iree_hal_topology_edge_buffer_import_types(iree_hal_topology_edge_interop_word_t word)
```

AST · строки 581–584

```
583 Возвращает (word >> 16) & 0xFFull
```

<a id="sym-281871"></a>

## iree_hal_topology_edge_buffer_export_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 593 · function

```
iree_hal_topology_handle_type_t iree_hal_topology_edge_buffer_export_types(iree_hal_topology_edge_interop_word_t word)
```

AST · строки 593–596

```
595 Возвращает (word >> 24) & 0xFFull
```

<a id="sym-281872"></a>

## iree_hal_topology_edge_from_capabilities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 614 · prototype

```
IREE_API_EXPORT iree_hal_topology_edge_t iree_hal_topology_edge_from_capabilities(const iree_hal_device_capabilities_t * src_caps,const iree_hal_device_capabilities_t * dst_caps,iree_string_view_t src_driver_name,iree_string_view_t dst_driver_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-281873"></a>

## iree_hal_topology_edge_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 625 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_topology_edge_format(iree_hal_topology_edge_t edge,iree_string_builder_t * builder)
```

Комментарий исходника

```
Formats a topology edge as a human-readable string for debugging.
Example: "wait=NATIVE signal=IMPORT read=COPY write=NONE link=PCIE cost=3"
```

<a id="sym-281874"></a>

## iree_hal_topology_dump_matrix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology.h, строка 630 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_topology_dump_matrix(const iree_hal_topology_t * topology,iree_string_builder_t * builder)
```

Комментарий исходника

```
Dumps the topology matrix to a string builder for debugging.
Shows a matrix view with simplified edge representations.
```

<a id="sym-281875"></a>

## iree_hal_topology_edge_set_wait_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 79 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_wait_mode(iree_hal_topology_edge_scheduling_word_t word,iree_hal_topology_interop_mode_t mode)
```

AST · строки 79–87

```
82 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_WAIT_MODE_MASK << IREE_HAL_TOPOLOGY_EDGE_WAIT_MODE_SHIFT)
84 Обновляет word операцией |= с ((uint64_t)mode & IREE_HAL_TOPOLOGY_EDGE_WAIT_MODE_MASK) << IREE_HAL_TOPOLOGY_EDGE_WAIT_MODE_SHIFT
86 Возвращает word
```

<a id="sym-281876"></a>

## iree_hal_topology_edge_set_signal_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 91 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_signal_mode(iree_hal_topology_edge_scheduling_word_t word,iree_hal_topology_interop_mode_t mode)
```

AST · строки 91–99

```
94 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_SIGNAL_MODE_MASK << IREE_HAL_TOPOLOGY_EDGE_SIGNAL_MODE_SHIFT)
96 Обновляет word операцией |= с ((uint64_t)mode & IREE_HAL_TOPOLOGY_EDGE_SIGNAL_MODE_MASK) << IREE_HAL_TOPOLOGY_EDGE_SIGNAL_MODE_SHIFT
98 Возвращает word
```

<a id="sym-281877"></a>

## iree_hal_topology_edge_set_buffer_read_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 103 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_buffer_read_mode(iree_hal_topology_edge_scheduling_word_t word,iree_hal_topology_interop_mode_t mode)
```

AST · строки 103–111

```
106 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_BUFFER_READ_MODE_MASK << IREE_HAL_TOPOLOGY_EDGE_BUFFER_READ_MODE_SHIFT)
108 Обновляет word операцией |= с ((uint64_t)mode & IREE_HAL_TOPOLOGY_EDGE_BUFFER_READ_MODE_MASK) << IREE_HAL_TOPOLOGY_EDGE_BUFFER_READ_MODE_SHIFT
110 Возвращает word
```

<a id="sym-281878"></a>

## iree_hal_topology_edge_set_buffer_write_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 115 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_buffer_write_mode(iree_hal_topology_edge_scheduling_word_t word,iree_hal_topology_interop_mode_t mode)
```

AST · строки 115–123

```
118 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_BUFFER_WRITE_MODE_MASK << IREE_HAL_TOPOLOGY_EDGE_BUFFER_WRITE_MODE_SHIFT)
120 Обновляет word операцией |= с ((uint64_t)mode & IREE_HAL_TOPOLOGY_EDGE_BUFFER_WRITE_MODE_MASK) << IREE_HAL_TOPOLOGY_EDGE_BUFFER_WRITE_MODE_SHIFT
122 Возвращает word
```

<a id="sym-281879"></a>

## iree_hal_topology_edge_set_capability_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 127 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_capability_flags(iree_hal_topology_edge_scheduling_word_t word,iree_hal_topology_capability_t flags)
```

AST · строки 127–135

```
130 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_CAPABILITY_FLAGS_MASK << IREE_HAL_TOPOLOGY_EDGE_CAPABILITY_FLAGS_SHIFT)
132 Обновляет word операцией |= с ((uint64_t)flags & IREE_HAL_TOPOLOGY_EDGE_CAPABILITY_FLAGS_MASK) << IREE_HAL_TOPOLOGY_EDGE_CAPABILITY_FLAGS_SHIFT
134 Возвращает word
```

<a id="sym-281880"></a>

## iree_hal_topology_edge_set_wait_cost

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 139 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_wait_cost(iree_hal_topology_edge_scheduling_word_t word,uint8_t cost)
```

AST · строки 139–147

```
141 Записывает в cost значение iree_min(cost, 15)
142 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_WAIT_COST_MASK << IREE_HAL_TOPOLOGY_EDGE_WAIT_COST_SHIFT)
144 Обновляет word операцией |= с ((uint64_t)cost & IREE_HAL_TOPOLOGY_EDGE_WAIT_COST_MASK) << IREE_HAL_TOPOLOGY_EDGE_WAIT_COST_SHIFT
146 Возвращает word
```

<a id="sym-281881"></a>

## iree_hal_topology_edge_set_signal_cost

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 151 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_signal_cost(iree_hal_topology_edge_scheduling_word_t word,uint8_t cost)
```

AST · строки 151–159

```
153 Записывает в cost значение iree_min(cost, 15)
154 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_SIGNAL_COST_MASK << IREE_HAL_TOPOLOGY_EDGE_SIGNAL_COST_SHIFT)
156 Обновляет word операцией |= с ((uint64_t)cost & IREE_HAL_TOPOLOGY_EDGE_SIGNAL_COST_MASK) << IREE_HAL_TOPOLOGY_EDGE_SIGNAL_COST_SHIFT
158 Возвращает word
```

<a id="sym-281882"></a>

## iree_hal_topology_edge_set_copy_cost

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 163 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_copy_cost(iree_hal_topology_edge_scheduling_word_t word,uint8_t cost)
```

AST · строки 163–171

```
165 Записывает в cost значение iree_min(cost, 15)
166 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_COPY_COST_MASK << IREE_HAL_TOPOLOGY_EDGE_COPY_COST_SHIFT)
168 Обновляет word операцией |= с ((uint64_t)cost & IREE_HAL_TOPOLOGY_EDGE_COPY_COST_MASK) << IREE_HAL_TOPOLOGY_EDGE_COPY_COST_SHIFT
170 Возвращает word
```

<a id="sym-281883"></a>

## iree_hal_topology_edge_set_latency_class

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 175 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_latency_class(iree_hal_topology_edge_scheduling_word_t word,uint8_t latency_class)
```

AST · строки 175–183

```
177 Записывает в latency_class значение iree_min(latency_class, 15)
178 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_LATENCY_CLASS_MASK << IREE_HAL_TOPOLOGY_EDGE_LATENCY_CLASS_SHIFT)
180 Обновляет word операцией |= с ((uint64_t)latency_class & IREE_HAL_TOPOLOGY_EDGE_LATENCY_CLASS_MASK) << IREE_HAL_TOPOLOGY_EDGE_LATENCY_CLASS_SHIFT
182 Возвращает word
```

<a id="sym-281884"></a>

## iree_hal_topology_edge_set_numa_distance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 187 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_numa_distance(iree_hal_topology_edge_scheduling_word_t word,uint8_t distance)
```

AST · строки 187–195

```
189 Записывает в distance значение iree_min(distance, 15)
190 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_NUMA_DISTANCE_MASK << IREE_HAL_TOPOLOGY_EDGE_NUMA_DISTANCE_SHIFT)
192 Обновляет word операцией |= с ((uint64_t)distance & IREE_HAL_TOPOLOGY_EDGE_NUMA_DISTANCE_MASK) << IREE_HAL_TOPOLOGY_EDGE_NUMA_DISTANCE_SHIFT
194 Возвращает word
```

<a id="sym-281885"></a>

## iree_hal_topology_edge_set_link_class

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 199 · function

```
iree_hal_topology_edge_scheduling_word_t iree_hal_topology_edge_set_link_class(iree_hal_topology_edge_scheduling_word_t word,iree_hal_topology_link_class_t link_class)
```

AST · строки 199–207

```
202 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_LINK_CLASS_MASK << IREE_HAL_TOPOLOGY_EDGE_LINK_CLASS_SHIFT)
204 Обновляет word операцией |= с ((uint64_t)link_class & IREE_HAL_TOPOLOGY_EDGE_LINK_CLASS_MASK) << IREE_HAL_TOPOLOGY_EDGE_LINK_CLASS_SHIFT
206 Возвращает word
```

<a id="sym-281886"></a>

## iree_hal_topology_edge_set_semaphore_import_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 215 · function

```
iree_hal_topology_edge_interop_word_t iree_hal_topology_edge_set_semaphore_import_types(iree_hal_topology_edge_interop_word_t word,iree_hal_topology_handle_type_t types)
```

AST · строки 215–223

```
218 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_IMPORT_TYPES_MASK << IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_IMPORT_TYPES_SHIFT)
220 Обновляет word операцией |= с ((uint64_t)types & IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_IMPORT_TYPES_MASK) << IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_IMPORT_TYPES_SHIFT
222 Возвращает word
```

<a id="sym-281887"></a>

## iree_hal_topology_edge_set_semaphore_export_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 227 · function

```
iree_hal_topology_edge_interop_word_t iree_hal_topology_edge_set_semaphore_export_types(iree_hal_topology_edge_interop_word_t word,iree_hal_topology_handle_type_t types)
```

AST · строки 227–235

```
230 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_EXPORT_TYPES_MASK << IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_EXPORT_TYPES_SHIFT)
232 Обновляет word операцией |= с ((uint64_t)types & IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_EXPORT_TYPES_MASK) << IREE_HAL_TOPOLOGY_EDGE_SEMAPHORE_EXPORT_TYPES_SHIFT
234 Возвращает word
```

<a id="sym-281888"></a>

## iree_hal_topology_edge_set_buffer_import_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 239 · function

```
iree_hal_topology_edge_interop_word_t iree_hal_topology_edge_set_buffer_import_types(iree_hal_topology_edge_interop_word_t word,iree_hal_topology_handle_type_t types)
```

AST · строки 239–247

```
242 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_BUFFER_IMPORT_TYPES_MASK << IREE_HAL_TOPOLOGY_EDGE_BUFFER_IMPORT_TYPES_SHIFT)
244 Обновляет word операцией |= с ((uint64_t)types & IREE_HAL_TOPOLOGY_EDGE_BUFFER_IMPORT_TYPES_MASK) << IREE_HAL_TOPOLOGY_EDGE_BUFFER_IMPORT_TYPES_SHIFT
246 Возвращает word
```

<a id="sym-281889"></a>

## iree_hal_topology_edge_set_buffer_export_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 251 · function

```
iree_hal_topology_edge_interop_word_t iree_hal_topology_edge_set_buffer_export_types(iree_hal_topology_edge_interop_word_t word,iree_hal_topology_handle_type_t types)
```

AST · строки 251–259

```
254 Обновляет word операцией &= с ~(IREE_HAL_TOPOLOGY_EDGE_BUFFER_EXPORT_TYPES_MASK << IREE_HAL_TOPOLOGY_EDGE_BUFFER_EXPORT_TYPES_SHIFT)
256 Обновляет word операцией |= с ((uint64_t)types & IREE_HAL_TOPOLOGY_EDGE_BUFFER_EXPORT_TYPES_MASK) << IREE_HAL_TOPOLOGY_EDGE_BUFFER_EXPORT_TYPES_SHIFT
258 Возвращает word
```

<a id="sym-281890"></a>

## iree_hal_topology_edge_make_self

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 303 · prototype

```
IREE_API_EXPORT iree_hal_topology_edge_t iree_hal_topology_edge_make_self(void)
```

Комментарий исходника

```
Returns an optimal self-edge for a device.
Self-edges represent a device's relationship with itself and should
have all optimal settings (native access, zero cost, etc.).
```

<a id="sym-281891"></a>

## iree_hal_topology_edge_make_cross_driver

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 309 · prototype

```
IREE_API_EXPORT iree_hal_topology_edge_t iree_hal_topology_edge_make_cross_driver(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-281892"></a>

## iree_hal_topology_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 318 · prototype

```
IREE_API_EXPORT void iree_hal_topology_builder_initialize(iree_hal_topology_builder_t * builder,uint32_t device_count)
```

Комментарий исходника

```
Initializes a topology builder for the specified number of devices.
The builder should be stack-allocated and initialized before use.
Self-edges are automatically initialized to optimal values.
```

<a id="sym-281893"></a>

## iree_hal_topology_builder_set_edge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 323 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_topology_builder_set_edge(iree_hal_topology_builder_t * builder,uint32_t src_ordinal,uint32_t dst_ordinal,iree_hal_topology_edge_t edge)
```

Комментарий исходника

```
Sets the edge from src_ordinal to dst_ordinal.
Self-edges (src == dst) must use iree_hal_topology_edge_make_self().
```

<a id="sym-281894"></a>

## iree_hal_topology_builder_set_numa_node

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 328 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_topology_builder_set_numa_node(iree_hal_topology_builder_t * builder,uint32_t device_ordinal,uint8_t numa_node)
```

Комментарий исходника

```
Sets the NUMA node for a device.
```

<a id="sym-281895"></a>

## iree_hal_topology_builder_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/topology_builder.h, строка 336 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_topology_builder_finalize(iree_hal_topology_builder_t * builder,iree_hal_topology_t * out_topology)
```

Комментарий исходника

```
Builds the immutable topology into |out_topology|.
The topology is copied from the builder's embedded topology.
The builder can be reused or discarded after this call.
Returns an error if validation fails (missing edges, invalid symmetry, etc.).
```

<a id="sym-281896"></a>

## iree_hal_configure_allocator_from_spec

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/allocators.h, строка 29 · prototype

```
iree_status_t iree_hal_configure_allocator_from_spec(iree_string_view_t spec,iree_hal_device_t * device,iree_hal_allocator_t * base_allocator,iree_hal_allocator_t ** out_wrapped_allocator)
```

Комментарий исходника

```
Parses a single allocator specification value and wraps |base_allocator|.
The available allocators is based on the build configuration.

Examples:
some_allocator
some_allocator:key=value
some_allocator:key=value,key=value
```

<a id="sym-281897"></a>

## iree_hal_configure_allocator_from_specs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/allocators.h, строка 40 · prototype

```
iree_status_t iree_hal_configure_allocator_from_specs(iree_host_size_t spec_count,const iree_string_view_t * specs,iree_hal_device_t * device)
```

Комментарий исходника

```
Configures a |device| allocator based on the allocator |specs|.
This will wrap the underlying device allocator in zero or more configurable
allocator shims.

WARNING: not thread-safe and must only be called immediately after device
creation.
```

<a id="sym-281898"></a>

## iree_hal_caching_allocator_pool_params_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/caching_allocator.h, строка 55 · prototype

```
void iree_hal_caching_allocator_pool_params_initialize(iree_hal_allocator_memory_heap_t heap,iree_hal_caching_allocator_pool_params_t * out_params)
```

Комментарий исходника

```
Initializes |out_params| to the default values using |heap| for storage.
```

<a id="sym-281899"></a>

## iree_hal_caching_allocator_create_unbounded

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/caching_allocator.h, строка 72 · prototype

```
iree_status_t iree_hal_caching_allocator_create_unbounded(iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates an allocator that caches allocations using |device_allocator| for
serving requests.

All allocations will be cached until the allocator is trimmed and in highly
dynamic programs this can easily exceed available memory. Prefer using
explicit pools per heap with maximum sizes for safer behavior and better
tuning (limit caching to expensive heaps, etc).

Buffer import and export and other operations that the caching allocator
cannot service will be directed to the underlying |device_allocator|.

Thread-safe: internal synchronization of caching allocator data structures
allows multiple threads to allocate and free buffers.
```

<a id="sym-281900"></a>

## iree_hal_caching_allocator_create_with_pools

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/caching_allocator.h, строка 87 · prototype

```
iree_status_t iree_hal_caching_allocator_create_with_pools(iree_host_size_t pool_count,const iree_hal_caching_allocator_pool_params_t * pool_params,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates an allocator that caches allocations using |device_allocator| for
serving requests. Each caching allocator can have one or more pools backed by
different underlying allocator heaps. Any allocation requests that cannot be
serviced by the defined pools will route down to the underlying allocator.

Allocations from a pool over the max_allocation_size will be routed to the
|device_allocator| directly as will buffer import and export and other
operations that the caching allocator cannot service.

Thread-safe: internal synchronization of caching allocator data structures
allows multiple threads to allocate and free buffers.
```

<a id="sym-281901"></a>

## iree_hal_caching_allocator_create_from_spec

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/caching_allocator.h, строка 108 · prototype

```
iree_status_t iree_hal_caching_allocator_create_from_spec(iree_string_view_t config_pairs,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a caching allocator with the given key-value |config_pairs|.
When no |config_pairs| are provided the caching allocator will be created as
unbounded, retaining all allocations of all sizes in all heaps. If pairs are
provided then each specifies a pool in the allocator that maps to a heap
based on the heap key as parsed by iree_hal_select_heap. Multiple pools may
share the same heap but with different limits, for example allowing at most
one device local allocation greater than 100MB to be retained while 10 less
than 100MB can be retained. Wildcards can be used to indicate max values or
defaults.

Expected form:
heap_key=max_allocation_size;max_allocation_capacity;max_free_allocation_count
Example:
device_local=1gib;1gib;8
host_local=*;*;32
```

<a id="sym-281902"></a>

## iree_hal_collective_batch_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/collective_batch.h, строка 70 · prototype

```
IREE_API_EXPORT void iree_hal_collective_batch_initialize(iree_arena_allocator_t * arena,iree_hal_resource_set_t * resource_set,iree_hal_collective_batch_t * out_batch)
```

Комментарий исходника

```
Initializes |out_batch| for use using |arena| for any transient allocations
required. All resources used will be inserted into |resource_set|.
```

<a id="sym-281903"></a>

## iree_hal_collective_batch_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/collective_batch.h, строка 75 · prototype

```
IREE_API_EXPORT void iree_hal_collective_batch_deinitialize(iree_hal_collective_batch_t * batch)
```

Комментарий исходника

```
Deinitializes |batch| and releases any allocated memory.
```

<a id="sym-281904"></a>

## iree_hal_collective_batch_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/collective_batch.h, строка 79 · prototype

```
IREE_API_EXPORT bool iree_hal_collective_batch_is_empty(const iree_hal_collective_batch_t * batch)
```

Комментарий исходника

```
Returns true if the batch is empty.
```

<a id="sym-281905"></a>

## iree_hal_collective_batch_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/collective_batch.h, строка 84 · prototype

```
IREE_API_EXPORT void iree_hal_collective_batch_clear(iree_hal_collective_batch_t * batch)
```

Комментарий исходника

```
Clears the collective batch and discards batches while reusing the same
storage. Expects that the arena remains valid.
```

<a id="sym-281906"></a>

## iree_hal_collective_batch_append

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/collective_batch.h, строка 89 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_collective_batch_append(iree_hal_collective_batch_t * batch,iree_hal_channel_t * channel,iree_hal_collective_op_t op,uint32_t param,iree_hal_buffer_binding_t send_binding,iree_hal_buffer_binding_t recv_binding,iree_device_size_t element_count)
```

Комментарий исходника

```
Appends a collective operation to the batch.
Referenced resources will be retained.
```

<a id="sym-281907"></a>

## iree_hal_debug_allocator_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/debug_allocator.h, строка 25 · prototype

```
iree_status_t iree_hal_debug_allocator_create(iree_hal_device_t * device,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_hal_allocator_t ** out_allocator)
```

Комментарий исходника

```
Creates a debug allocator intercepting all |device_allocator| allocations.
If needed |device| will be used for scheduling work.
```

<a id="sym-281908"></a>

## iree_hal_deferred_command_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_command_buffer.h, строка 44 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_deferred_command_buffer_create(iree_hal_allocator_t * device_allocator,iree_hal_command_buffer_mode_t mode,iree_hal_command_category_t command_categories,iree_hal_queue_affinity_t queue_affinity,iree_host_size_t binding_capacity,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_command_buffer_t ** out_command_buffer)
```

Комментарий исходника

```
Records an in-memory command buffer that can be replayed against a target
command buffer at a later time.

Argument arrays (like push constants) and host buffers (like the source
buffer in iree_hal_command_buffer_update_buffer) that usually live on the
stack will be cloned. All resources used will be referenced until the command
buffer is reset or released.

|block_pool| will be used to allocate the underlying storage and the blocks
will be retained until the command buffer is reset or released, or if
IREE_HAL_COMMAND_BUFFER_MODE_ONE_SHOT is set after the first time the command
buffer is replayed. The block size of the pool can be whatever the caller
wants with the caveat being that smaller sizes may result in more oversized
allocations from the system. 16KB, 32KB, and 64KB are reasonable starting
points based on system availability.
NOTE: the |block_pool| must remain live for the lifetime of the command
buffers that use it.

After recording iree_hal_deferred_command_buffer_apply can be used to replay
the sequence of commands against a target command buffer implementation.
The command buffer can be replayed multiple times.
```

<a id="sym-281909"></a>

## iree_hal_deferred_command_buffer_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_command_buffer.h, строка 52 · prototype

```
IREE_API_EXPORT bool iree_hal_deferred_command_buffer_isa(iree_hal_command_buffer_t * command_buffer)
```

Комментарий исходника

```
Returns true if |command_buffer| is a deferred command buffer.
```

<a id="sym-281910"></a>

## iree_hal_deferred_command_buffer_apply

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_command_buffer.h, строка 59 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_deferred_command_buffer_apply(iree_hal_command_buffer_t * command_buffer,iree_hal_command_buffer_t * target_command_buffer,iree_hal_buffer_binding_table_t binding_table)
```

Комментарий исходника

```
Replays a recorded |command_buffer| against a |target_command_buffer|.
If the command buffer was recorded in one-shot mode it will be reset upon
return. The provided |binding_table| will be used for indirect bindings
referenced in the command buffer.
```

<a id="sym-281911"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 44 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * bind_to_thread)
```

Комментарий исходника

```
Binds the device work queue to a thread. May be simultaneously
bound to multiple threads.
```

<a id="sym-281912"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 48 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * create_native_event)
```

Комментарий исходника

```
Creates a native device event.
```

<a id="sym-281913"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 53 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * wait_native_event)
```

Комментарий исходника

```
Waits on a native device event.
```

<a id="sym-281914"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 58 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * record_native_event)
```

Комментарий исходника

```
Records a native device event.
```

<a id="sym-281915"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 63 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * synchronize_native_event)
```

Комментарий исходника

```
Synchronizes the thread on a native device event.
```

<a id="sym-281916"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 68 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * destroy_native_event)
```

Комментарий исходника

```
Destroys a native device event.
```

<a id="sym-281917"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 73 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * semaphore_acquire_timepoint_device_signal_native_event)
```

Комментарий исходника

```
Acquires a native device event for the given timepoint.
```

<a id="sym-281918"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 80 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * device_wait_on_host_event)
```

Комментарий исходника

```
Get the device to wait on the event associated wit the host event.
```

<a id="sym-281919"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_hal_deferred_work_queue_native_event_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 96 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_hal_deferred_work_queue_native_event_t(IREE_API_PTR * native_event_from_wait_event)
```

Комментарий исходника

```
Returns a device-side event from the given host/device event.
```

<a id="sym-281920"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 103 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * create_stream_command_buffer)
```

Комментарий исходника

```
Creates a command buffer to be used to record a submitted
iree_hal_deferred_command_buffer.
```

<a id="sym-281921"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 109 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * submit_command_buffer)
```

Комментарий исходника

```
Submits a command buffer to the device.
```

<a id="sym-281922"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 118 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * async_alloc)
```

Комментарий исходника

```
Asynchronously allocates a pointer and assigns it to the given buffer.

This is optional, and is only required to be valid if
iree_hal_deferred_work_queue_enqueue_alloc is ever called on the work
queue.
```

<a id="sym-281923"></a>

## iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 127 · prototype

```
iree_hal_deferred_work_queue_device_interface_vtable_t::iree_status_t(IREE_API_PTR * async_dealloc)
```

Комментарий исходника

```
Asynchronously frees a buffer.

This is optional, and is only required to be valid if
iree_hal_deferred_work_queue_enqueue_dealloc is ever called on the work
queue.
```

<a id="sym-281924"></a>

## iree_hal_deferred_work_queue_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 132 · prototype

```
iree_status_t iree_hal_deferred_work_queue_create(iree_hal_deferred_work_queue_device_interface_t * symbols,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_deferred_work_queue_t ** out_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-281925"></a>

## iree_hal_deferred_work_queue_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 137 · prototype

```
void iree_hal_deferred_work_queue_destroy(iree_hal_deferred_work_queue_t * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-281926"></a>

## iree_hal_deferred_work_queue_enqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 145 · prototype

```
iree_status_t iree_hal_deferred_work_queue_enqueue(iree_hal_deferred_work_queue_t * deferred_work_queue,iree_hal_deferred_work_queue_cleanup_callback_t cleanup_callback,void * callback_userdata,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_host_size_t command_buffer_count,iree_hal_command_buffer_t * const * command_buffers,iree_hal_buffer_binding_table_t const * binding_tables)
```

Комментарий исходника

```
Enqueues command buffer submissions into the work queue to be executed
once all semaphores have been satisfied.
```

<a id="sym-281927"></a>

## iree_hal_deferred_work_queue_enqueue_alloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 157 · prototype

```
iree_status_t iree_hal_deferred_work_queue_enqueue_alloc(iree_hal_deferred_work_queue_t * deferred_work_queue,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Enqueues allocations into the work queue to be executed
once all semaphores have been satisfied.
```

<a id="sym-281928"></a>

## iree_hal_deferred_work_queue_enqueue_dealloc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 165 · prototype

```
iree_status_t iree_hal_deferred_work_queue_enqueue_dealloc(iree_hal_deferred_work_queue_t * deferred_work_queue,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * buffer)
```

Комментарий исходника

```
Enqueues deallocations into the work queue to be executed
once all semaphores have been satisfied.
```

<a id="sym-281929"></a>

## iree_hal_deferred_work_queue_issue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/deferred_work_queue.h, строка 173 · prototype

```
iree_status_t iree_hal_deferred_work_queue_issue(iree_hal_deferred_work_queue_t * deferred_work_queue)
```

Комментарий исходника

```
Attempts to advance the work queue by processing using
the current thread, rather than the worker thread.
```

<a id="sym-281930"></a>

## iree_hal_debug_verify_export_def

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/executable_debug_info.h, строка 23 · prototype

```
iree_status_t iree_hal_debug_verify_export_def(iree_hal_debug_ExportDef_table_t export_def)
```

Комментарий исходника

```
Verifies per-export debug info is valid.
Executables using debug info must call this as part of their verification.
```

<a id="sym-281931"></a>

## iree_hal_debug_calculate_export_info_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/executable_debug_info.h, строка 36 · prototype

```
iree_host_size_t iree_hal_debug_calculate_export_info_size(iree_hal_debug_ExportDef_table_t export_def)
```

Комментарий исходника

```
Returns the size in bytes required to store a copy of the export debug info.
Callers should allocate this amount of memory to populate with
iree_hal_debug_copy_export_info.
```

<a id="sym-281932"></a>

## iree_hal_debug_copy_export_info

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/executable_debug_info.h, строка 44 · prototype

```
iree_host_size_t iree_hal_debug_copy_export_info(iree_hal_debug_ExportDef_table_t export_def,iree_hal_debug_export_info_t * out_info)
```

Комментарий исходника

```
Clones the given export flatbuffer data into a heap structure allocated with
at least the size as calculated by iree_hal_debug_calculate_export_info_size.
The storage is valid until freed by the caller and decoupled from the
Flatbuffer storage. Returns the size copied (matching
iree_hal_debug_calculate_export_info_size).
```

<a id="sym-281933"></a>

## iree_hal_debug_publish_source_files

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/executable_debug_info.h, строка 51 · prototype

```
void iree_hal_debug_publish_source_files(iree_hal_debug_SourceFileDef_vec_t source_files_vec)
```

Комментарий исходника

```
Publishes the given source files to any attached debug/trace providers.
This must be called prior to emitting any debug/trace events that reference
the files that are contained within.
```

<a id="sym-281934"></a>

## iree_hal_read_executable_flatbuffer_header

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/executable_header.h, строка 22 · prototype

```
iree_status_t iree_hal_read_executable_flatbuffer_header(iree_const_byte_span_t executable_data,bool unsafe_infer_size,const char file_identifier[4],iree_const_byte_span_t * out_flatbuffer_data)
```

Комментарий исходника

```
Reads a iree_flatbuffer_file_header_t from |executable_data| and returns the
contained flatbuffer data range in |out_flatbuffer_data|. If the total size
of the executable data is unavailable the |unsafe_infer_size| flag allows for
parsing without validation of file extents and the returned flatbuffer data
will be sized to the range of valid bytes.
```

<a id="sym-281935"></a>

## iree_hal_fd_file_from_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/fd_file.h, строка 26 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_fd_file_from_handle(iree_hal_memory_access_t access,iree_io_file_handle_t * handle,iree_allocator_t host_allocator,iree_hal_file_t ** out_file)
```

Комментарий исходника

```
Creates a file backed by |handle| on disk.
Only supports file handles of IREE_IO_FILE_HANDLE_TYPE_FD.
File handles are stateless and each host file opened from one may see
different versions of the file depending on the platform and file type.
```

<a id="sym-281936"></a>

## iree_hal_file_cache_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_cache.h, строка 26 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_file_cache_create(iree_allocator_t host_allocator,iree_hal_file_cache_t ** out_file_cache)
```

Комментарий исходника

```
Creates a new empty file cache.
```

<a id="sym-281937"></a>

## iree_hal_file_cache_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_cache.h, строка 30 · prototype

```
IREE_API_EXPORT void iree_hal_file_cache_retain(iree_hal_file_cache_t * file_cache)
```

Комментарий исходника

```
Retains the given |file_cache| for the caller.
```

<a id="sym-281938"></a>

## iree_hal_file_cache_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_cache.h, строка 34 · prototype

```
IREE_API_EXPORT void iree_hal_file_cache_release(iree_hal_file_cache_t * file_cache)
```

Комментарий исходника

```
Releases the given |file_cache| from the caller.
```

<a id="sym-281939"></a>

## iree_hal_file_cache_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_cache.h, строка 41 · prototype

```
IREE_API_EXPORT void iree_hal_file_cache_trim(iree_hal_file_cache_t * file_cache)
```

Комментарий исходника

```
Drops all cached file references.
Note that resources may not be returned to the system immediately as others
may still retain them. Avoid trimming in such cases as it can easily lead
to multiple open files pointing at the same underlying resources.
```

<a id="sym-281940"></a>

## iree_hal_file_cache_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_cache.h, строка 48 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_file_cache_lookup(iree_hal_file_cache_t * file_cache,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,iree_hal_memory_access_t access,iree_io_file_handle_t * handle,iree_hal_external_file_flags_t flags,iree_hal_file_t ** out_file)
```

Комментарий исходника

```
Looks up the file |handle| for use on |device| with any of the queues
specified with |queue_affinity| and returns it retained in |out_file|.
If the file has not been used on the device yet it will be imported and
cached until the cache is trimmed.
```

<a id="sym-281941"></a>

## iree_hal_file_from_handle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_registry.h, строка 25 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_file_from_handle(iree_hal_allocator_t * device_allocator,iree_hal_queue_affinity_t queue_affinity,iree_hal_memory_access_t access,iree_io_file_handle_t * handle,iree_allocator_t host_allocator,iree_hal_file_t ** out_file)
```

Комментарий исходника

```
Creates a file backed by |handle| using a common host implementation.
Supported file handle types are determined based on compile configuration.

Some implementations - such as for IREE_IO_FILE_HANDLE_TYPE_HOST_ALLOCATION -
will try to import the backing storage directly into a usable staging buffer
using |device_allocator| and available |queue_affinity|. Otherwise the
file is allowed to be used with any device or queue as it is host-only.
```

<a id="sym-281942"></a>

## iree_hal_device_queue_read_streaming

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_transfer.h, строка 58 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_read_streaming(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_file_t * source_file,uint64_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,iree_hal_read_flags_t flags,iree_hal_file_transfer_options_t options)
```

Комментарий исходника

```
EXPERIMENTAL: eventually we'll focus this only on emulating support where
otherwise unavailable. For now no HAL targets support files and all use this.

Performs a streaming read of |source_file| into |target_buffer| using
host-based staging buffers. This implementation may require staging buffers
in which case |options.chunk_size| specifies the maximum size in bytes of
each chunk and |options.chunk_count| specifies how many chunks will be
allocated at once.

The provided |options.loop| is used for any asynchronous host operations
performed as part of the transfer.

Only files that support synchronous I/O are supported. Callers must use
iree_hal_file_supports_synchronous_io and route asynchronous files to native
implementations.
```

<a id="sym-281943"></a>

## iree_hal_device_queue_write_streaming

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/file_transfer.h, строка 82 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_write_streaming(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,iree_hal_file_t * target_file,uint64_t target_offset,iree_device_size_t length,iree_hal_write_flags_t flags,iree_hal_file_transfer_options_t options)
```

Комментарий исходника

```
EXPERIMENTAL: eventually we'll focus this only on emulating support where
otherwise unavailable. For now no HAL targets support files and all use this.

Performs a streaming write of |source_buffer| into |target_file| using
host-based staging buffers. This implementation may require staging buffers
in which case |options.chunk_size| specifies the maximum size in bytes of
each chunk and |options.chunk_count| specifies how many chunks will be
allocated at once.

The provided |options.loop| is used for any asynchronous host operations
performed as part of the transfer.

Only files that support synchronous I/O are supported. Callers must use
iree_hal_file_supports_synchronous_io and route asynchronous files to native
implementations.
```

<a id="sym-281944"></a>

## iree_hal_mpi_library_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/libmpi.h, строка 68 · prototype

```
iree_status_t iree_hal_mpi_library_load(iree_allocator_t host_allocator,iree_dynamic_library_t ** out_library,iree_hal_mpi_dynamic_symbols_t * out_syms)
```

Комментарий исходника

```
Dynamically loads the MPI library and sets up the symbol table.
|out_library| must be released by the caller with
iree_dynamic_library_release. |out_syms| is only valid as long as the
library is live.
```

<a id="sym-281945"></a>

## iree_hal_mpi_result_to_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/libmpi.h, строка 84 · prototype

```
iree_status_t iree_hal_mpi_result_to_status(iree_hal_mpi_dynamic_symbols_t * syms,int result,const char * file,uint32_t line)
```

Комментарий исходника

```
Converts an MPI_Status result to an iree_status_t.
```

<a id="sym-281946"></a>

## iree_hal_memory_file_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/memory_file.h, строка 26 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_memory_file_wrap(iree_hal_allocator_t * device_allocator,iree_hal_queue_affinity_t queue_affinity,iree_hal_memory_access_t access,iree_io_file_handle_t * handle,iree_allocator_t host_allocator,iree_hal_file_t ** out_file)
```

Комментарий исходника

```
Creates a file backed by |handle| without copying the data.
Only supports file handles of IREE_IO_FILE_HANDLE_TYPE_HOST_ALLOCATION.
If the memory can be imported into a usable staging buffer |device_allocator|
will be used to do so.
```

<a id="sym-281947"></a>

## iree_hal_mpi_is_configured

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/mpi_channel_provider.h, строка 22 · prototype

```
IREE_API_EXPORT bool iree_hal_mpi_is_configured(void)
```

Комментарий исходника

```
Returns true if MPI support has been configured by the user and should be
used. This checks for required MPI environment variables that are set
when running under mpirun.
```

<a id="sym-281948"></a>

## iree_hal_mpi_channel_provider_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/mpi_channel_provider.h, строка 29 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_mpi_channel_provider_create(iree_allocator_t host_allocator,iree_hal_channel_provider_t ** out_channel_provider)
```

Комментарий исходника

```
Creates an MPI-based collective channel provider.
On creation the provider will initialize MPI with MPI_Init and on destruction
will finalize MPI with MPI_Finalize after which time MPI can never be used in
the process again. Users should create one provider and share it across all
devices used within the process.
```

<a id="sym-281949"></a>

## iree_hal_mpi_channel_provider_isa

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/mpi_channel_provider.h, строка 34 · prototype

```
IREE_API_EXPORT bool iree_hal_mpi_channel_provider_isa(iree_hal_channel_provider_t * channel_provider)
```

Комментарий исходника

```
Returns true if |channel_provider| is an MPI channel provider.
```

<a id="sym-281950"></a>

## iree_hal_mpi_channel_provider_symbols

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/mpi_channel_provider.h, строка 40 · prototype

```
IREE_API_EXPORT iree_hal_mpi_dynamic_symbols_t * iree_hal_mpi_channel_provider_symbols(iree_hal_channel_provider_t * channel_provider)
```

Реализация для этой записи пока не установлена.

<a id="sym-281951"></a>

## iree_hal_platform_query_numa_node_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 39 · prototype

```
iree_host_size_t iree_hal_platform_query_numa_node_count(void)
```

Комментарий исходника

```
Returns the total number of NUMA nodes in the system.
Returns 1 if NUMA information is unavailable (single-node system).
```

<a id="sym-281952"></a>

## iree_hal_platform_query_numa_distance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 49 · prototype

```
iree_status_t iree_hal_platform_query_numa_distance(uint8_t node_a,uint8_t node_b,uint8_t * out_distance)
```

Комментарий исходника

```
Queries the NUMA distance between two nodes.
NUMA distance is a relative cost metric where:
- 10 = same node (local)
- 20 = one hop away (typical cross-socket on 2-socket systems)
- 30+ = multiple hops (NUMA domains, cross-chassis)

Returns IREE_STATUS_OUT_OF_RANGE if node_a or node_b >= node count.
Returns a default distance of 10 if NUMA information is unavailable.
```

<a id="sym-281953"></a>

## iree_hal_platform_make_pcie_bdf

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 82 · function

```
iree_hal_platform_pcie_bdf_t iree_hal_platform_make_pcie_bdf(uint16_t domain,uint8_t bus,uint8_t device,uint8_t function)
```

AST · строки 82–88

```
84 Возвращает (iree_hal_platform_pcie_bdf_t)(((uint32_t)domain << 16) | ((uint32_t)bus << 8) | ((uint32_t)device << 3) | (uint32_t)function)
```

<a id="sym-281954"></a>

## iree_hal_platform_pcie_bdf_domain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 91 · function

```
uint16_t iree_hal_platform_pcie_bdf_domain(iree_hal_platform_pcie_bdf_t bdf)
```

AST · строки 91–94

```
93 Возвращает (uint16_t)((bdf >> 16) & 0xFFFF)
```

<a id="sym-281955"></a>

## iree_hal_platform_pcie_bdf_bus

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 97 · function

```
uint8_t iree_hal_platform_pcie_bdf_bus(iree_hal_platform_pcie_bdf_t bdf)
```

AST · строки 97–100

```
99 Возвращает (uint8_t)((bdf >> 8) & 0xFF)
```

<a id="sym-281956"></a>

## iree_hal_platform_pcie_bdf_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 103 · function

```
uint8_t iree_hal_platform_pcie_bdf_device(iree_hal_platform_pcie_bdf_t bdf)
```

AST · строки 103–106

```
105 Возвращает (uint8_t)((bdf >> 3) & 0x1F)
```

<a id="sym-281957"></a>

## iree_hal_platform_pcie_bdf_function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 109 · function

```
uint8_t iree_hal_platform_pcie_bdf_function(iree_hal_platform_pcie_bdf_t bdf)
```

AST · строки 109–112

```
111 Возвращает (uint8_t)(bdf & 0x07)
```

<a id="sym-281958"></a>

## iree_hal_platform_query_pcie_same_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 121 · prototype

```
bool iree_hal_platform_query_pcie_same_root(iree_hal_platform_pcie_bdf_t bdf_a,iree_hal_platform_pcie_bdf_t bdf_b)
```

Комментарий исходника

```
Queries whether two PCIe devices share the same root complex.
Devices under the same root complex can typically communicate with lower
latency and higher bandwidth than devices across different root complexes.

Returns true if both devices are under the same root complex.
Returns false if they are under different root complexes or if PCIe topology
information is unavailable.
```

<a id="sym-281959"></a>

## iree_hal_platform_query_pcie_bdf_from_path

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/platform_topology.h, строка 133 · prototype

```
iree_status_t iree_hal_platform_query_pcie_bdf_from_path(const char * device_path,iree_hal_platform_pcie_bdf_t * out_bdf)
```

Комментарий исходника

```
Queries the PCIe BDF for a device from a platform-specific path.
Platform-specific path formats:
- Linux: sysfs path like "/sys/class/kfd/kfd/topology/nodes/1"
- Windows: device instance path
- macOS: IORegistry path

Returns IREE_STATUS_NOT_FOUND if the device path doesn't exist or doesn't
correspond to a PCIe device.
Returns IREE_STATUS_UNIMPLEMENTED on platforms without PCIe topology support.
```

<a id="sym-281960"></a>

## iree_hal_device_queue_emulated_fill

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/queue_emulation.h, строка 21 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_emulated_fill(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,const void * pattern,iree_host_size_t pattern_length,iree_hal_fill_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281961"></a>

## iree_hal_device_queue_emulated_update

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/queue_emulation.h, строка 29 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_emulated_update(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,const void * source_buffer,iree_host_size_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,iree_hal_update_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281962"></a>

## iree_hal_device_queue_emulated_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/queue_emulation.h, строка 37 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_emulated_copy(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length,iree_hal_copy_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281963"></a>

## iree_hal_device_queue_emulated_dispatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/queue_emulation.h, строка 45 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_emulated_dispatch(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_executable_t * executable,iree_hal_executable_export_ordinal_t export_ordinal,const iree_hal_dispatch_config_t config,iree_const_byte_span_t constants,const iree_hal_buffer_ref_list_t bindings,iree_hal_dispatch_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281964"></a>

## iree_hal_device_queue_emulated_host_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/queue_host_call_emulation.h, строка 22 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_device_queue_emulated_host_call(iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_host_call_t call,const uint64_t args[4],iree_hal_host_call_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-281965"></a>

## iree_hal_resource_set_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/resource_set.h, строка 110 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_resource_set_allocate(iree_arena_block_pool_t * block_pool,iree_hal_resource_set_t ** out_set)
```

Комментарий исходника

```
Allocates a new resource from the given |block_pool|.
Resources can be inserted and are retained until the set is freed.
```

<a id="sym-281966"></a>

## iree_hal_resource_set_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/resource_set.h, строка 116 · prototype

```
IREE_API_EXPORT void iree_hal_resource_set_free(iree_hal_resource_set_t * set)
```

Комментарий исходника

```
Frees a resource set and releases all inserted resources.
The |set| itself will be returned back to the block pool it was allocated
from.
```

<a id="sym-281967"></a>

## iree_hal_resource_set_freeze

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/resource_set.h, строка 121 · prototype

```
IREE_API_EXPORT void iree_hal_resource_set_freeze(iree_hal_resource_set_t * set)
```

Комментарий исходника

```
Freezes the resource set to indicate that it is not expected to change until
it is freed. This only impacts debugging/ASAN and doesn't otherwise prevent
insertion.
```

<a id="sym-281968"></a>

## iree_hal_resource_set_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/resource_set.h, строка 127 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_resource_set_insert(iree_hal_resource_set_t * set,iree_host_size_t count,const void * resources)
```

Реализация для этой записи пока не установлена.

<a id="sym-281969"></a>

## iree_hal_resource_set_insert_strided

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/resource_set.h, строка 148 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_resource_set_insert_strided(iree_hal_resource_set_t * set,iree_host_size_t count,const void * data,iree_host_size_t offset,iree_host_size_t stride)
```

Комментарий исходника

```
Inserts zero or more resources into the set from a user-defined data
structure. Each resource will be retained for at least the lifetime of the
set. Entries will be ignored if NULL.

|elements| should point to the first element of the data structure array,
|offset| to the iree_hal_resource_t* pointer within it, and |stride| should
be the bytes between that and the subsequent data structure entry. For
example, a dense list of resource pointers would have an offset of 0 and a
stride of sizeof(iree_hal_resource_t*).

Example:
struct my_struct_t {
int something;
iree_hal_resource_t* resource;
} structs[5];
iree_hal_resource_set_insert_strided(set, 5, structs,
offsetof(my_struct_t, resource),
sizeof(my_struct_t));
```

<a id="sym-281970"></a>

## iree_hal_semaphore_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 105 · prototype

```
iree_hal_semaphore_timepoint_list_t timepoint_list iree_hal_semaphore_t::IREE_GUARDED_BY(timepoint_mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

<a id="sym-281971"></a>

## iree_hal_semaphore_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 109 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_initialize(const iree_hal_semaphore_vtable_t * vtable,iree_hal_semaphore_t * out_semaphore)
```

Комментарий исходника

```
Initializes the base |out_semaphore| resource.
```

<a id="sym-281972"></a>

## iree_hal_semaphore_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 115 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_deinitialize(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Deinitializes the |semaphore|.
Because timepoints retain their semaphore the timepoint list is known empty.
```

<a id="sym-281973"></a>

## iree_hal_semaphore_acquire_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 138 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_acquire_timepoint(iree_hal_semaphore_t * semaphore,uint64_t minimum_value,iree_timeout_t timeout,iree_hal_semaphore_callback_t callback,iree_hal_semaphore_timepoint_t * out_timepoint)
```

Комментарий исходника

```
Acquires a timepoint on the semaphore timeline that issues the given
|callback| when the semaphore payload reaches or exceeds |minimum_value|. The
callback may be made from a random external thread and must avoid recursive
locks (such as managing timepoints).

The caller provides storage in |out_timepoint| and it must remain valid until
either the callback is made or the timepoint is cancelled via
iree_hal_semaphore_cancel_timepoint.

If the timepoint has already been reached the callback _may_ be issued prior
to the function returning. If the |timeout| has already been reached then the
callback _may_ be issued with IREE_STATUS_DEADLINE_EXCEEDED.

NOTE: this behavior is due to racy multi-threaded behavior and not a
guarantee of the API: if there's only ever a single thread then acquiring a
timepoint that has been satisfied will *NOT* callback here.
iree_hal_semaphore_poll can be used to force a flush of any resolved
timepoints on-demand.

Must not be called from a timepoint callback.
```

<a id="sym-281974"></a>

## iree_hal_semaphore_cancel_timepoint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 152 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_cancel_timepoint(iree_hal_semaphore_t * semaphore,iree_hal_semaphore_timepoint_t * timepoint)
```

Комментарий исходника

```
Cancels a |timepoint| and prevents any future callbacks.
The timepoint is only considered cancelled once execution returns
to the caller; due to races it's possible for a callback to be made with
a different status code while releasing.

Only the owner of the timepoint (whatever is listening for the callback)
should use this as otherwise the program may become desynchronized.

Must not be called from a timepoint callback.
```

<a id="sym-281975"></a>

## iree_hal_semaphore_notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 162 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_notify(iree_hal_semaphore_t * semaphore,uint64_t new_value,iree_status_code_t new_status_code)
```

Комментарий исходника

```
Used by implementations to notify when a new timepoint is reached.
Implementations must call this when they observe changes.
Calling this incorrectly will result in undefined behavior.

Must not be called from a timepoint callback.
Must not be called with a semaphore lock held as notifications may
re-entrantly use the semaphore.
```

<a id="sym-281976"></a>

## iree_hal_semaphore_poll

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/semaphore_base.h, строка 174 · prototype

```
IREE_API_EXPORT void iree_hal_semaphore_poll(iree_hal_semaphore_t * semaphore)
```

Комментарий исходника

```
Polls timepoints and issues callbacks for those already resolved.
This polling is performed internally on user calls such as signal and wait
but can be made more frequently to reduce latency in cases where users are
not making calls frequently enough. Implementations should always prefer to
notify directly with iree_hal_semaphore_notify to avoid additional
synchronization overheads.

Must not be called from a timepoint callback.
```

<a id="sym-281977"></a>

## iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 78 · prototype

```
iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t(IREE_API_PTR * synchronize_native_event)
```

Комментарий исходника

```
Causes the CPU to wait on the |event| to complete.
```

<a id="sym-281978"></a>

## iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 82 · prototype

```
iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t(IREE_API_PTR * create_native_event)
```

Комментарий исходника

```
Returns a new native event to be used for timing.
```

<a id="sym-281979"></a>

## iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 86 · prototype

```
iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t(IREE_API_PTR * query_native_event)
```

Комментарий исходника

```
Returns iree_status_ok if the event is completed.
```

<a id="sym-281980"></a>

## iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 102 · prototype

```
iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t(IREE_API_PTR * record_native_event)
```

Комментарий исходника

```
Records the native event into the stream associated
with the device.
```

<a id="sym-281981"></a>

## iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 106 · prototype

```
iree_hal_stream_tracing_device_interface_vtable_t::iree_status_t(IREE_API_PTR * add_graph_event_record_node)
```

Комментарий исходника

```
Adds a record of the native event into the given graph.
```

<a id="sym-281982"></a>

## iree_hal_stream_tracing_context_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 121 · prototype

```
iree_status_t iree_hal_stream_tracing_context_allocate(iree_hal_stream_tracing_device_interface_t * interface,iree_string_view_t queue_name,iree_hal_stream_tracing_verbosity_t stream_tracing_verbosity,iree_arena_block_pool_t * block_pool,iree_allocator_t host_allocator,iree_hal_stream_tracing_context_t ** out_context)
```

Комментарий исходника

```
Allocates a tracing context for the given |interface|.
Each context must only be used with the interface it was
created for.
The tracing context takes ownership of the interface,
and the interface's destroy method will be called
when cleanup is required.
```

<a id="sym-281983"></a>

## iree_hal_stream_tracing_context_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 130 · prototype

```
void iree_hal_stream_tracing_context_free(iree_hal_stream_tracing_context_t * context)
```

Комментарий исходника

```
Frees a tracing context and all associated resources.
All submissions using the resources must be completed prior to calling.
```

<a id="sym-281984"></a>

## iree_hal_stream_tracing_context_collect

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 136 · prototype

```
iree_status_t iree_hal_stream_tracing_context_collect(iree_hal_stream_tracing_context_t * context)
```

Комментарий исходника

```
Collects in-flight timestamp queries from the stream and feeds them to tracy.
Must be called frequently (every submission, etc) to drain the backlog;
tracing may start failing if the internal ringbuffer is exceeded.
```

<a id="sym-281985"></a>

## iree_hal_stream_tracing_notify_submitted

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 140 · prototype

```
void iree_hal_stream_tracing_notify_submitted(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list)
```

Комментарий исходника

```
Notifies that the given list of events has been dispatched on to the gpu.
```

<a id="sym-281986"></a>

## iree_hal_stream_tracing_context_collect_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 151 · prototype

```
iree_status_t iree_hal_stream_tracing_context_collect_list(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_t * event_list_head)
```

Комментарий исходника

```
Manually collects the events for a specified event list.
Callers must free the `events` to release them back into the context.

Use this instead of `iree_hal_stream_tracing_notify_submitted` if
you don't want the stream tracing to manually handle manually
handle collecting events, (because it may cause more blocking than
you would prefer)
```

<a id="sym-281987"></a>

## iree_hal_stream_tracing_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 156 · prototype

```
void iree_hal_stream_tracing_free(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list)
```

Комментарий исходника

```
Frees the events and returns them back into the tracing context.
```

<a id="sym-281988"></a>

## iree_hal_stream_tracing_zone_begin_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 164 · prototype

```
void iree_hal_stream_tracing_zone_begin_impl(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list,iree_hal_stream_tracing_verbosity_t verbosity,const iree_tracing_location_t * src_loc)
```

Комментарий исходника

```
Begins a normal zone derived on the calling |src_loc|.
Must be perfectly nested and paired with a corresponding zone end.
```

<a id="sym-281989"></a>

## iree_hal_stream_tracing_zone_begin_external_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 172 · prototype

```
void iree_hal_stream_tracing_zone_begin_external_impl(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list,iree_hal_stream_tracing_verbosity_t verbosity,const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Комментарий исходника

```
Begins an external zone using the given source information.
The provided strings will be copied into the tracy buffer.
```

<a id="sym-281990"></a>

## iree_hal_graph_tracing_zone_begin_external_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 179 · prototype

```
void iree_hal_graph_tracing_zone_begin_external_impl(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list,iree_hal_stream_tracing_native_graph_node_t * out_node,iree_hal_stream_tracing_native_graph_t graph,iree_hal_stream_tracing_verbosity_t verbosity,iree_hal_stream_tracing_native_graph_node_t * dependency_nodes,size_t dependency_nodes_count,const char * file_name,size_t file_name_length,uint32_t line,const char * function_name,size_t function_name_length,const char * name,size_t name_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-281991"></a>

## iree_hal_stream_tracing_zone_end_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 190 · prototype

```
void iree_hal_stream_tracing_zone_end_impl(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list,iree_hal_stream_tracing_verbosity_t verbosity)
```

Реализация для этой записи пока не установлена.

<a id="sym-281992"></a>

## iree_hal_graph_tracing_zone_end_impl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/hal/utils/stream_tracing.h, строка 194 · prototype

```
void iree_hal_graph_tracing_zone_end_impl(iree_hal_stream_tracing_context_t * context,iree_hal_stream_tracing_context_event_list_t * event_list,iree_hal_stream_tracing_native_graph_node_t * out_node,iree_hal_stream_tracing_native_graph_t graph,iree_hal_stream_tracing_verbosity_t verbosity,iree_hal_stream_tracing_native_graph_node_t * dependency_nodes,size_t dependency_nodes_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-281993"></a>

## iree_io_file_contents_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_contents.h, строка 42 · prototype

```
IREE_API_EXPORT void iree_io_file_contents_free(iree_io_file_contents_t * contents)
```

Комментарий исходника

```
Frees the file contents using the original buffer allocator.
```

<a id="sym-281994"></a>

## iree_io_file_contents_deallocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_contents.h, строка 53 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_io_file_contents_deallocator(iree_io_file_contents_t * contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-281995"></a>

## iree_io_file_contents_read_stdin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_contents.h, строка 63 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_contents_read_stdin(iree_allocator_t host_allocator,iree_io_file_contents_t ** out_contents)
```

Комментарий исходника

```
Reads the contents of stdin until EOF into memory.
The contents will specify up until EOF and the allocation will have a
trailing NUL to allow use as a C-string (assuming the contents themselves
don't contain NUL).

Returns the contents of the file in |out_contents|.
|host_allocator| is used to allocate the memory and the caller must use
iree_io_file_contents_free to release the memory.
```

<a id="sym-281996"></a>

## iree_io_file_contents_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_contents.h, строка 72 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_contents_read(iree_string_view_t path,iree_allocator_t host_allocator,iree_io_file_contents_t ** out_contents)
```

Комментарий исходника

```
Reads file contents into memory as a clone.
The underlying file may change or be deleted after the read completes.

Returns the cloned contents of the file in |out_contents|.
|host_allocator| is used to allocate the memory and the caller must use
iree_io_file_contents_free to release the memory.
```

<a id="sym-281997"></a>

## iree_io_file_contents_map

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_contents.h, строка 83 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_contents_map(iree_string_view_t path,iree_io_file_access_t access,iree_allocator_t host_allocator,iree_io_file_contents_t ** out_contents)
```

Комментарий исходника

```
Maps file contents into memory for the specified access.
The file must remain valid for the lifetime of the mapping. Changes in file
size will not be respected.

Returns the mapped contents of the file in |out_contents|.
|host_allocator| is used to allocate the memory and the caller must use
iree_io_file_contents_free to release the memory.
```

<a id="sym-281998"></a>

## iree_io_file_contents_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_contents.h, строка 90 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_contents_write(iree_string_view_t path,iree_const_byte_span_t contents,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Synchronously writes a byte buffer into a file.
|host_allocator| may be used for transient memory during the write operation.
Existing contents are overwritten.
```

<a id="sym-281999"></a>

## iree_io_file_handle_release_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 88 · function

```
iree_io_file_handle_release_callback_t iree_io_file_handle_release_callback_null(void)
```

AST · строки 88–91

```
89 Объявляет — iree_io_file_handle_release_callback_t callback = {NULL, NULL};
90 Возвращает callback
```

<a id="sym-282000"></a>

## iree_io_file_handle_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 103 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_wrap(iree_io_file_access_t allowed_access,iree_io_file_handle_primitive_t handle_primitive,iree_io_file_handle_release_callback_t release_callback,iree_allocator_t host_allocator,iree_io_file_handle_t ** out_handle)
```

Комментарий исходника

```
Wraps a platform file primitive |handle_primitive| in a reference-counted
file handle. |allowed_access| declares which operations are allowed on the
handle and may be more restrictive than the underlying platform primitive.
The optional provided |release_callback| will be issued when the last
reference to the handle is released.
```

