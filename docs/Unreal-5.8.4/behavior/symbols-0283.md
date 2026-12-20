# Записи 282001–283000

[По модулям](README.md) · [Предыдущий том](symbols-0282.md) · [Следующий том](symbols-0284.md)

<a id="sym-282001"></a>

## iree_io_file_handle_wrap_host_allocation

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 114 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_wrap_host_allocation(iree_io_file_access_t allowed_access,iree_byte_span_t host_allocation,iree_io_file_handle_release_callback_t release_callback,iree_allocator_t host_allocator,iree_io_file_handle_t ** out_handle)
```

Комментарий исходника

```
Wraps a |host_allocation| in a reference-counted file handle.
|allowed_access| declares which operations are allowed on the handle and may
be more restrictive than the underlying memory protection.
The optional provided |release_callback| will be issued when the last
reference to the handle is released.
```

<a id="sym-282002"></a>

## iree_io_file_handle_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 120 · prototype

```
IREE_API_EXPORT void iree_io_file_handle_retain(iree_io_file_handle_t * handle)
```

Комментарий исходника

```
Retains the file |handle| for the caller.
```

<a id="sym-282003"></a>

## iree_io_file_handle_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 124 · prototype

```
IREE_API_EXPORT void iree_io_file_handle_release(iree_io_file_handle_t * handle)
```

Комментарий исходника

```
Releases the file |handle| and releases the underlying platform primitive if
the caller held the last owning reference.
```

<a id="sym-282004"></a>

## iree_io_file_handle_access

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 130 · prototype

```
IREE_API_EXPORT iree_io_file_access_t iree_io_file_handle_access(const iree_io_file_handle_t * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-282005"></a>

## iree_io_file_handle_primitive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 137 · prototype

```
IREE_API_EXPORT iree_io_file_handle_primitive_t iree_io_file_handle_primitive(const iree_io_file_handle_t * handle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-0283.md#sym-282006) · [строка 151](symbols-0283.md#sym-282007)

<a id="sym-282006"></a>

## iree_io_file_handle_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 140 · function

```
iree_io_file_handle_type_t iree_io_file_handle_type(const iree_io_file_handle_t * handle)
```

AST · строки 140–143

```
142 Возвращает iree_io_file_handle_primitive(handle).type
```

<a id="sym-282007"></a>

## iree_io_file_handle_value

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 149 · function

```
iree_io_file_handle_primitive_value_t iree_io_file_handle_value(const iree_io_file_handle_t * handle)
```

AST · строки 149–152

```
151 Возвращает iree_io_file_handle_primitive(handle).value
```

<a id="sym-282008"></a>

## iree_io_file_handle_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 156 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_flush(iree_io_file_handle_t * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-282009"></a>

## iree_io_file_handle_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 200 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_create(iree_io_file_mode_t mode,iree_string_view_t path,uint64_t initial_size,iree_allocator_t host_allocator,iree_io_file_handle_t ** out_handle)
```

Комментарий исходника

```
Creates a new platform file at |path| for usage as defined by |mode|.
The file will be extended to |initial_size| upon creation.
Returns IREE_STATUS_ALREADY_EXISTS if the file already exists.
Returns IREE_STATUS_PERMISSION_DENIED if the file cannot be created.
```

<a id="sym-282010"></a>

## iree_io_file_handle_open

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 207 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_open(iree_io_file_mode_t mode,iree_string_view_t path,iree_allocator_t host_allocator,iree_io_file_handle_t ** out_handle)
```

Комментарий исходника

```
Opens an existing platform file at |path| for usage as defined by |mode|.
Returns IREE_STATUS_NOT_FOUND if the file does not exist.
Returns IREE_STATUS_PERMISSION_DENIED if the specified |mode| is disallowed.
```

<a id="sym-282011"></a>

## iree_io_file_handle_open_fd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 213 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_open_fd(iree_io_file_mode_t mode,int fd,iree_allocator_t host_allocator,iree_io_file_handle_t ** out_handle)
```

Комментарий исходника

```
Duplicates an existing platform fd that was already opened as |mode|
Returns IREE_STATUS_INVALID_ARGUMENT if the fd was not valid.
```

<a id="sym-282012"></a>

## iree_io_file_handle_preload

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 221 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_handle_preload(iree_io_file_mode_t mode,iree_string_view_t path,iree_allocator_t host_allocator,iree_io_file_handle_t ** out_handle)
```

Комментарий исходника

```
Opens an existing platform file at |path| and preloads the entire contents
into wired memory. This is equivalent to opening the file, mapping it for
read access, allocating a buffer of the entire file size, reading into it,
and then wrapping the buffer with iree_io_file_handle_wrap_host_allocation.
```

<a id="sym-282013"></a>

## iree_io_file_map_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 295 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_file_map_view(iree_io_file_handle_t * handle,iree_io_file_access_t access,uint64_t offset,iree_host_size_t length,iree_io_file_mapping_flags_t flags,iree_allocator_t host_allocator,iree_io_file_mapping_t ** out_mapping)
```

Комментарий исходника

```
Maps a view of a file into host-accessible memory.
The provided file |handle| is retained for the lifetime of the view.
To map the entire file specify a range of [0, IREE_HOST_SIZE_MAX].

If the provided file |handle| is already available for use as a host pointer
it is returned directly.
```

<a id="sym-282014"></a>

## iree_io_file_mapping_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 303 · prototype

```
IREE_API_EXPORT void iree_io_file_mapping_retain(iree_io_file_mapping_t * mapping)
```

Комментарий исходника

```
Retains the file |mapping| for the caller. The backing file handle will be
retained as well.
```

<a id="sym-282015"></a>

## iree_io_file_mapping_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 309 · prototype

```
IREE_API_EXPORT void iree_io_file_mapping_release(iree_io_file_mapping_t * mapping)
```

Комментарий исходника

```
Releases the file |mapping| and its reference to the backing file handle.
If the mapping was the last remaining retainer of the handle it will be
closed.
```

<a id="sym-282016"></a>

## iree_io_file_mapping_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 314 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_io_file_mapping_length(const iree_io_file_mapping_t * mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-282017"></a>

## iree_io_file_mapping_contents_ro

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 319 · prototype

```
IREE_API_EXPORT iree_const_byte_span_t iree_io_file_mapping_contents_ro(const iree_io_file_mapping_t * mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-282018"></a>

## iree_io_file_mapping_contents_rw

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/file_handle.h, строка 324 · prototype

```
IREE_API_EXPORT iree_byte_span_t iree_io_file_mapping_contents_rw(iree_io_file_mapping_t * mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-282019"></a>

## iree_io_parse_gguf_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/gguf/gguf_parser.h, строка 25 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parse_gguf_index(iree_io_file_handle_t * file_handle,iree_io_parameter_index_t * index,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Parses a .gguf file and merges its contained resources into |index|.

Specification:
https://github.com/ggerganov/ggml/blob/master/docs/gguf.md

The provided |host_allocator| may be used for allocations during parsing and
is allowed to be an arena.
```

<a id="sym-282020"></a>

## iree_io_parameter_archive_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 48 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_archive_builder_initialize(iree_allocator_t host_allocator,iree_io_parameter_archive_builder_t * out_builder)
```

Комментарий исходника

```
Initializes a new parameter builder in |out_builder| for use.
iree_io_parameter_archive_builder_deinitialize must be called to drop any
resources retained while building.
```

<a id="sym-282021"></a>

## iree_io_parameter_archive_builder_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 53 · prototype

```
IREE_API_EXPORT void iree_io_parameter_archive_builder_deinitialize(iree_io_parameter_archive_builder_t * builder)
```

Комментарий исходника

```
Deinitializes |builder| and drops all resources.
```

<a id="sym-282022"></a>

## iree_io_parameter_archive_builder_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 57 · prototype

```
IREE_API_EXPORT bool iree_io_parameter_archive_builder_is_empty(const iree_io_parameter_archive_builder_t * builder)
```

Комментарий исходника

```
Returns true if no parameters have been added to the archive.
```

<a id="sym-282023"></a>

## iree_io_parameter_archive_builder_header_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 64 · prototype

```
IREE_API_EXPORT iree_io_physical_size_t iree_io_parameter_archive_builder_header_size(const iree_io_parameter_archive_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282024"></a>

## iree_io_parameter_archive_builder_total_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 71 · prototype

```
IREE_API_EXPORT iree_io_physical_size_t iree_io_parameter_archive_builder_total_size(const iree_io_parameter_archive_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282025"></a>

## iree_io_parameter_archive_builder_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 79 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_archive_builder_write(const iree_io_parameter_archive_builder_t * builder,iree_io_file_handle_t * file_handle,iree_io_physical_offset_t file_offset,iree_io_stream_t * stream,iree_io_parameter_index_t * target_index)
```

Комментарий исходника

```
Writes the parameter archive to the given |file_handle|. The file must have
at least enough storage to fit iree_io_parameter_archive_builder_total_size.
The archive will be written starting at the given |file_offset|.
If an optional |target_index| is provided entries for all parameters will be
appended to the index referencing the given |file_handle|.
```

<a id="sym-282026"></a>

## iree_io_parameter_archive_builder_add_splat_entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 88 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_archive_builder_add_splat_entry(iree_io_parameter_archive_builder_t * builder,iree_string_view_t name,iree_const_byte_span_t metadata,const void * pattern,uint8_t pattern_length,iree_io_physical_size_t data_length)
```

Комментарий исходника

```
Adds a new splat entry to |builder|.
Splat entries have no physical storage and exist only in the header.
|pattern| and |metadata| (if provided) are copied prior to returning.
|pattern_length| must be <= 16 (enough for complex<f64>).
```

<a id="sym-282027"></a>

## iree_io_parameter_archive_builder_add_data_entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 97 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_archive_builder_add_data_entry(iree_io_parameter_archive_builder_t * builder,iree_string_view_t name,iree_const_byte_span_t metadata,iree_io_physical_size_t minimum_alignment,iree_io_physical_size_t data_length)
```

Комментарий исходника

```
Adds a new data entry to |builder|.
|metadata| (if provided) is copied prior to returning.
Physical storage will be allocated for |data_length| and it will be aligned
to at least |minimum_alignment|.
```

<a id="sym-282028"></a>

## iree_io_build_parameter_archive

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_builder.h, строка 124 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_build_parameter_archive(iree_io_parameter_index_t * source_index,iree_io_parameter_index_t * target_index,iree_io_parameter_archive_file_open_callback_t target_file_open,iree_io_physical_offset_t target_file_offset,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Builds a parameter archive from the given |source_index| and returns a new
index in |target_index| referencing the new archive file.
The total size of the archive will be calculated and the provided
|target_file_open| callback will be used to acquire a handle to a writeable
file with enough capacity to fit the whole archive. All parameter contents
will be written and flushed to the file prior to returning.
```

<a id="sym-282029"></a>

## iree_io_parse_irpa_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/irpa/irpa_parser.h, строка 22 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parse_irpa_index(iree_io_file_handle_t * file_handle,iree_io_parameter_index_t * index,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Parses an IREE archive file and merges its contained resources into |index|.

The provided |host_allocator| may be used for allocations during parsing and
is allowed to be an arena.
```

<a id="sym-282030"></a>

## iree_io_parse_file_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/parser_registry.h, строка 25 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parse_file_index(iree_string_view_t path,iree_io_file_handle_t * file_handle,iree_io_parameter_index_t * index,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Parses a parameter file index in the opened |file_handle|.
|path| is used for logging and file format identification. It may either be
the original file path of |file_handle| or an extension (such as `irpa`).
Upon return any parameters in the file are appended to the |index|.

The provided |host_allocator| may be used for allocations during parsing and
is allowed to be an arena.
```

<a id="sym-282031"></a>

## iree_io_parse_safetensors_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/formats/safetensors/safetensors_parser.h, строка 37 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parse_safetensors_index(iree_io_file_handle_t * file_handle,iree_io_parameter_index_t * index,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Parses a .safetensors file and merges its contained resources into |index|.

Documentation: https://github.com/huggingface/safetensors
This is a very basic archive file with some issues (no alignment, etc) but
at least doesn't require Python pickle decoding (just JSON). The major reason
to use this is if sourcing from a Hugging Face model that has its weights
already in the safetensors format.

WARNING: this implementation has not been thoroughly tested or verified as
safe or correct. Use with caution only on trusted inputs. Tip: don't embed
other file formats within your file format and call it "safe" as it's only
going to be as safe as the implementations of the other file formats you
embed. In this case a full JSON parser is required and must be safe and we
don't take that dependency for a testing tool. Users wanting to productionize
this should implement their own safetensors parser or use the rust one with
all the fun that entails.

The provided |host_allocator| may be used for allocations during parsing and
is allowed to be an arena.
```

<a id="sym-282032"></a>

## iree_io_memory_stream_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/memory_stream.h, строка 24 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_memory_stream_wrap(iree_io_stream_mode_t mode,iree_byte_span_t contents,iree_io_stream_release_callback_t release_callback,iree_allocator_t host_allocator,iree_io_stream_t ** out_stream)
```

Комментарий исходника

```
Wraps a fixed-size host memory allocation |contents| in a stream.
|release_callback| can be used to receive a callback when the stream is
destroyed and the reference to the contents is no longer required.
```

<a id="sym-282033"></a>

## iree_io_parameter_index_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 81 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_create(iree_allocator_t host_allocator,iree_io_parameter_index_t ** out_index)
```

Комментарий исходника

```
Creates an empty file index.
```

<a id="sym-282034"></a>

## iree_io_parameter_index_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 85 · prototype

```
IREE_API_EXPORT void iree_io_parameter_index_retain(iree_io_parameter_index_t * index)
```

Комментарий исходника

```
Retains the given |index| for the caller.
```

<a id="sym-282035"></a>

## iree_io_parameter_index_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 89 · prototype

```
IREE_API_EXPORT void iree_io_parameter_index_release(iree_io_parameter_index_t * index)
```

Комментарий исходника

```
Releases the given |index| from the caller.
```

<a id="sym-282036"></a>

## iree_io_parameter_index_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 96 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_io_parameter_index_count(iree_io_parameter_index_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-282037"></a>

## iree_io_parameter_index_reserve

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 100 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_reserve(iree_io_parameter_index_t * index,iree_host_size_t new_capacity)
```

Комментарий исходника

```
Reserves storage for at least |new_capacity| entries in the index.
Ignored if storage capacity is already sufficient.
```

<a id="sym-282038"></a>

## iree_io_parameter_index_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 108 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_add(iree_io_parameter_index_t * index,const iree_io_parameter_index_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-282039"></a>

## iree_io_parameter_index_get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 113 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_get(iree_io_parameter_index_t * index,iree_host_size_t i,const iree_io_parameter_index_entry_t ** out_entry)
```

Комментарий исходника

```
Returns the entry at index |i| in [0, iree_io_parameter_index_count).
The returned |out_entry| is valid for the lifetime of the index.
```

<a id="sym-282040"></a>

## iree_io_parameter_index_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 119 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_lookup(iree_io_parameter_index_t * index,iree_string_view_t key,const iree_io_parameter_index_entry_t ** out_entry)
```

Комментарий исходника

```
Performs a file entry lookup of |key| in the index and returns it.
The returned |out_entry| is valid for the lifetime of the index.
```

<a id="sym-282041"></a>

## iree_io_parameter_index_dump

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 125 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_dump(iree_string_view_t scope,iree_io_parameter_index_t * index,iree_string_builder_t * builder)
```

Комментарий исходника

```
Formats a textual dump of the parameter |index| to |builder|.
An optional |scope| name can be provided to include in the dump.
```

<a id="sym-282042"></a>

## iree_io_parameter_index_fprint

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index.h, строка 131 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_fprint(FILE * file,iree_string_view_t scope,iree_io_parameter_index_t * index)
```

Комментарий исходника

```
Writes a textual dump of the parameter |index| to |file|.
An optional |scope| name can be provided to include in the dump.
```

<a id="sym-282043"></a>

## iree_io_parameter_index_provider_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_index_provider.h, строка 33 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_index_provider_create(iree_string_view_t scope,iree_io_parameter_index_t * index,iree_host_size_t max_concurrent_operations,iree_allocator_t host_allocator,iree_io_parameter_provider_t ** out_provider)
```

Комментарий исходника

```
Creates a parameter provider serving from the provided |index|.
As parameters are operated on their files will be registered with the devices
they are used on and cached for future requests.

|max_concurrent_operations| can be used to limit how many file operations as
part of a gather or scatter are allowed to be in-flight at a time. A lower
number can reduce system resource requirements during the operation (less
transient memory required, etc) while increasing latency (lower I/O
utilization).
```

<a id="sym-282044"></a>

## iree_io_parameter_provider_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 60 · prototype

```
IREE_API_EXPORT void iree_io_parameter_provider_retain(iree_io_parameter_provider_t * provider)
```

Комментарий исходника

```
Retains the given |provider| for the caller.
```

<a id="sym-282045"></a>

## iree_io_parameter_provider_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 64 · prototype

```
IREE_API_EXPORT void iree_io_parameter_provider_release(iree_io_parameter_provider_t * provider)
```

Комментарий исходника

```
Releases the given |provider| from the caller.
```

<a id="sym-282046"></a>

## iree_io_parameter_provider_notify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 70 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_provider_notify(iree_io_parameter_provider_t * provider,iree_io_parameter_provider_signal_t signal)
```

Реализация для этой записи пока не установлена.

<a id="sym-282047"></a>

## iree_io_parameter_provider_query_support

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 74 · prototype

```
IREE_API_EXPORT bool iree_io_parameter_provider_query_support(iree_io_parameter_provider_t * provider,iree_string_view_t scope)
```

Комментарий исходника

```
Returns true if the given |scope| is supported by |provider|.
```

<a id="sym-282048"></a>

## iree_io_parameter_provider_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 117 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_provider_load(iree_io_parameter_provider_t * provider,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_string_view_t source_scope,iree_hal_buffer_params_t target_params,iree_host_size_t count,iree_io_parameter_enumerator_t enumerator,iree_io_parameter_emitter_t emitter)
```

Комментарий исходника

```
Loads zero or more spans from |provider| into buffers for use on |device|.
The |enumerator| defines the source keys in |source_scope| and the offset and
length in the resulting buffer of each span. Multiple spans may reference the
same source parameter but behavior is undefined if multiple span target
ranges overlap. The provided |target_emitter| will be called for each
parameter and pass back the buffer backing the parameter (possibly a
subspan of a larger shared allocation).

If the implementation is able to meet the expected |target_params| with an
existing buffer it may be returned without a new allocation. If access allows
implementations are allowed to return mapped memory that may be shared by
other users within the same process or across processes.

Implementations that have no optimized load/import path can implement this
with a series of iree_hal_device_queue_alloca and
iree_io_parameter_provider_gather ops. Note that in such a case multiple
results may have the same underlying storage buffer.

Returns IREE_STATUS_NOT_FOUND if any parameter is not found.
```

<a id="sym-282049"></a>

## iree_io_parameter_provider_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 131 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_provider_read(iree_io_parameter_provider_t * provider,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_string_view_t source_scope,iree_string_view_t source_key,uint64_t source_offset,iree_hal_buffer_t * target_buffer,iree_device_size_t target_offset,iree_device_size_t length)
```

Комментарий исходника

```
Reads a parameter from |provider| for use on |device|.
|source_scope| and |source_key| define the parameter to be read into
|target_buffer| at |target_offset|.

Returns IREE_STATUS_NOT_FOUND if the parameter is not found.
```

<a id="sym-282050"></a>

## iree_io_parameter_provider_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 145 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_provider_write(iree_io_parameter_provider_t * provider,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * source_buffer,iree_device_size_t source_offset,iree_string_view_t target_scope,iree_string_view_t target_key,uint64_t target_offset,iree_device_size_t length)
```

Комментарий исходника

```
Writes a parameter to |provider| from |device|.
The parameter data is sourced from |source_buffer| at |source_offset| and
|target_scope| and |target_key| define which parameter is being written.

Returns IREE_STATUS_NOT_FOUND if the parameter is not found.
```

<a id="sym-282051"></a>

## iree_io_parameter_provider_gather

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 161 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_provider_gather(iree_io_parameter_provider_t * provider,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_string_view_t source_scope,iree_hal_buffer_t * target_buffer,iree_host_size_t count,iree_io_parameter_enumerator_t enumerator)
```

Комментарий исходника

```
Gathers zero or more spans from |provider| into the given |target_buffer|.
The |enumerator| defines the source keys in |source_scope| and the offset and
length in the |target_buffer| of each span. Multiple spans may reference the
same source parameter but behavior is undefined if multiple span target
ranges overlap.

Returns IREE_STATUS_NOT_FOUND if any parameter is not found.
```

<a id="sym-282052"></a>

## iree_io_parameter_provider_scatter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 176 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameter_provider_scatter(iree_io_parameter_provider_t * provider,iree_hal_device_t * device,iree_hal_queue_affinity_t queue_affinity,const iree_hal_semaphore_list_t wait_semaphore_list,const iree_hal_semaphore_list_t signal_semaphore_list,iree_hal_buffer_t * source_buffer,iree_string_view_t target_scope,iree_host_size_t count,iree_io_parameter_enumerator_t enumerator)
```

Комментарий исходника

```
Scatters zero or more spans to |provider| from the given |source_buffer|.
The |enumerator| defines the target keys in |target_scope| and the offset and
length in the |source_buffer| of each span to scatter. Multiple spans may
reference source ranges that overlap but behavior is undefined if multiple
spans share the same target parameter.

Returns IREE_STATUS_NOT_FOUND if any parameter is not found.
```

<a id="sym-282053"></a>

## iree_io_parameter_provider_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 192 · prototype

```
iree_io_parameter_provider_vtable_t::iree_status_t(IREE_API_PTR * notify)
```

Реализация для этой записи пока не установлена.

<a id="sym-282054"></a>

## iree_io_parameter_provider_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 199 · prototype

```
iree_io_parameter_provider_vtable_t::iree_status_t(IREE_API_PTR * load)
```

Реализация для этой записи пока не установлена.

<a id="sym-282055"></a>

## iree_io_parameter_provider_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 208 · prototype

```
iree_io_parameter_provider_vtable_t::iree_status_t(IREE_API_PTR * gather)
```

Реализация для этой записи пока не установлена.

<a id="sym-282056"></a>

## iree_io_parameter_provider_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/parameter_provider.h, строка 216 · prototype

```
iree_io_parameter_provider_vtable_t::iree_status_t(IREE_API_PTR * scatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-282057"></a>

## iree_io_scope_map_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/scope_map.h, строка 31 · prototype

```
IREE_API_EXPORT void iree_io_scope_map_initialize(iree_allocator_t host_allocator,iree_io_scope_map_t * out_scope_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-282058"></a>

## iree_io_scope_map_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/scope_map.h, строка 34 · prototype

```
IREE_API_EXPORT void iree_io_scope_map_deinitialize(iree_io_scope_map_t * scope_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-282059"></a>

## iree_io_scope_map_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/scope_map.h, строка 37 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_scope_map_lookup(iree_io_scope_map_t * scope_map,iree_string_view_t scope,iree_io_parameter_index_t ** out_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-282060"></a>

## iree_io_scope_map_dump

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/scope_map.h, строка 41 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_scope_map_dump(iree_io_scope_map_t * scope_map,iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282061"></a>

## iree_io_stdio_stream_wrap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stdio_stream.h, строка 45 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stdio_stream_wrap(iree_io_stream_mode_t mode,FILE * handle,bool owns_handle,iree_allocator_t host_allocator,iree_io_stream_t ** out_stream)
```

Комментарий исходника

```
Wraps an existing stdio |handle|. If |owns_handle| is true then the
file will be closed when the stream is destroyed.
```

<a id="sym-282062"></a>

## iree_io_stdio_stream_open

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stdio_stream.h, строка 50 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stdio_stream_open(iree_io_stdio_stream_mode_t mode,iree_string_view_t path,iree_allocator_t host_allocator,iree_io_stream_t ** out_stream)
```

Комментарий исходника

```
Opens a file at |path| using fopen with the mode determined by |mode|.
```

<a id="sym-282063"></a>

## iree_io_stdio_stream_open_fd

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stdio_stream.h, строка 57 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stdio_stream_open_fd(iree_io_stdio_stream_mode_t mode,int fd,iree_allocator_t host_allocator,iree_io_stream_t ** out_stream)
```

Комментарий исходника

```
Opens a file descriptor |fd| using fdopen with the mode determined by |mode|.
The file descriptor is duplicated and seeking the stream will not be visible
with any other users of the file descriptor.
```

<a id="sym-282064"></a>

## iree_io_stream_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 67 · prototype

```
IREE_API_EXPORT void iree_io_stream_retain(iree_io_stream_t * stream)
```

Комментарий исходника

```
Retains the given |stream| for the caller.
```

<a id="sym-282065"></a>

## iree_io_stream_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 70 · prototype

```
IREE_API_EXPORT void iree_io_stream_release(iree_io_stream_t * stream)
```

Комментарий исходника

```
Releases the given |stream| from the caller.
```

<a id="sym-282066"></a>

## iree_io_stream_mode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 74 · prototype

```
IREE_API_EXPORT iree_io_stream_mode_t iree_io_stream_mode(const iree_io_stream_t * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-282067"></a>

## iree_io_stream_offset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 78 · prototype

```
IREE_API_EXPORT iree_io_stream_pos_t iree_io_stream_offset(iree_io_stream_t * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-282068"></a>

## iree_io_stream_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 82 · prototype

```
IREE_API_EXPORT iree_io_stream_pos_t iree_io_stream_length(iree_io_stream_t * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-282069"></a>

## iree_io_stream_is_eos

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 86 · prototype

```
IREE_API_EXPORT bool iree_io_stream_is_eos(iree_io_stream_t * stream)
```

Комментарий исходника

```
Returns true if |stream| is positioned at the end of the stream.
When at the end of stream reads will fail and writes will append.
```

<a id="sym-282070"></a>

## iree_io_stream_seek

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 91 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_seek(iree_io_stream_t * stream,iree_io_stream_seek_mode_t seek_mode,iree_io_stream_pos_t seek_offset)
```

Комментарий исходника

```
Seeks within |stream| to |seek_offset| based on the given |seek_mode|.
If IREE_IO_STREAM_MODE_SEEKABLE is not set then only forward relative seeks
are supported.
```

<a id="sym-282071"></a>

## iree_io_stream_seek_to_alignment

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 100 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_seek_to_alignment(iree_io_stream_t * stream,iree_io_stream_pos_t alignment)
```

Комментарий исходника

```
Seeks within |stream| to the next offset with the specified |alignment|.
The alignment is expected to be a power-of-two value.
No-op if the stream offset is already aligned. Valid even if
IREE_IO_STREAM_MODE_SEEKABLE is not set as this only performs a forward
relative seek.
```

<a id="sym-282072"></a>

## iree_io_stream_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 109 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_read(iree_io_stream_t * stream,iree_host_size_t buffer_capacity,void * buffer,iree_host_size_t * out_buffer_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-282073"></a>

## iree_io_stream_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 115 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_write(iree_io_stream_t * stream,iree_host_size_t buffer_length,const void * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-282074"></a>

## iree_io_stream_write_char

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 121 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_write_char(iree_io_stream_t * stream,char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-282075"></a>

## iree_io_stream_write_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 126 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_write_string(iree_io_stream_t * stream,iree_string_view_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-282076"></a>

## iree_io_stream_fill

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 131 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_fill(iree_io_stream_t * stream,iree_io_stream_pos_t count,const void * pattern,iree_host_size_t pattern_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-282077"></a>

## iree_io_stream_map_read

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 140 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_map_read(iree_io_stream_t * stream,iree_host_size_t length,iree_const_byte_span_t * out_span)
```

Реализация для этой записи пока не установлена.

<a id="sym-282078"></a>

## iree_io_stream_map_write

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 149 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_map_write(iree_io_stream_t * stream,iree_host_size_t length,iree_byte_span_t * out_span)
```

Реализация для этой записи пока не установлена.

<a id="sym-282079"></a>

## iree_io_stream_copy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 155 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_copy(iree_io_stream_t * source_stream,iree_io_stream_t * target_stream,iree_io_stream_pos_t length)
```

Комментарий исходника

```
Copies |length| bytes from |source_stream| to |target_stream|.
Requires |source_stream| have IREE_IO_STREAM_MODE_READABLE and
|target_stream| have IREE_IO_STREAM_MODE_WRITABLE.
```

<a id="sym-282080"></a>

## iree_io_stream_release_callback_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 177 · function

```
iree_io_stream_release_callback_t iree_io_stream_release_callback_null(void)
```

AST · строки 177–180

```
178 Объявляет — iree_io_stream_release_callback_t callback = {NULL, NULL};
179 Возвращает callback
```

<a id="sym-282081"></a>

## iree_io_stream_open

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 190 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_open(iree_io_stream_mode_t mode,iree_io_file_handle_t * file_handle,uint64_t file_offset,iree_allocator_t host_allocator,iree_io_stream_t ** out_stream)
```

Комментарий исходника

```
Opens a stream from the given |file_handle| at the absolute |file_offset|.
The returned stream will retain the file until it is released.
```

<a id="sym-282082"></a>

## iree_io_stream_write_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 198 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_stream_write_file(iree_io_stream_t * stream,iree_io_file_handle_t * source_file_handle,uint64_t source_file_offset,iree_io_stream_pos_t length,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Writes up to |length| bytes of |source_file_handle| starting at offset
|source_file_offset| to the target |stream|. |host_allocator| may be used
for transient allocations required during file I/O.
```

<a id="sym-282083"></a>

## iree_io_stream_vtable_t::iree_io_stream_pos_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 210 · prototype

```
iree_io_stream_vtable_t::iree_io_stream_pos_t(IREE_API_PTR * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-282084"></a>

## iree_io_stream_vtable_t::iree_io_stream_pos_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 211 · prototype

```
iree_io_stream_vtable_t::iree_io_stream_pos_t(IREE_API_PTR * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-282085"></a>

## iree_io_stream_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 212 · prototype

```
iree_io_stream_vtable_t::iree_status_t(IREE_API_PTR * seek)
```

Реализация для этой записи пока не установлена.

<a id="sym-282086"></a>

## iree_io_stream_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 215 · prototype

```
iree_io_stream_vtable_t::iree_status_t(IREE_API_PTR * read)
```

Реализация для этой записи пока не установлена.

<a id="sym-282087"></a>

## iree_io_stream_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 219 · prototype

```
iree_io_stream_vtable_t::iree_status_t(IREE_API_PTR * write)
```

Реализация для этой записи пока не установлена.

<a id="sym-282088"></a>

## iree_io_stream_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 222 · prototype

```
iree_io_stream_vtable_t::iree_status_t(IREE_API_PTR * fill)
```

Реализация для этой записи пока не установлена.

<a id="sym-282089"></a>

## iree_io_stream_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 226 · prototype

```
iree_io_stream_vtable_t::iree_status_t(IREE_API_PTR * map_read)
```

Реализация для этой записи пока не установлена.

<a id="sym-282090"></a>

## iree_io_stream_vtable_t::iree_status_t

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 229 · prototype

```
iree_io_stream_vtable_t::iree_status_t(IREE_API_PTR * map_write)
```

Реализация для этой записи пока не установлена.

<a id="sym-282091"></a>

## iree_io_stream_destroy

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/stream.h, строка 240 · prototype

```
IREE_API_EXPORT void iree_io_stream_destroy(iree_io_stream_t * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-282092"></a>

## iree_io_vec_stream_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/vec_stream.h, строка 26 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_vec_stream_create(iree_io_stream_mode_t mode,iree_host_size_t block_size,iree_allocator_t host_allocator,iree_io_stream_t ** out_stream)
```

Комментарий исходника

```
Creates an in-memory stream that grows as data is written.
Blocks of |block_size| (16-byte aligned) are allocated each time growth is
required and writes will be split to fit into blocks. To retrieve the data
from the stream use iree_io_vec_stream_enumerate_blocks or seek and read it
back.
```

<a id="sym-282093"></a>

## iree_io_vec_stream_enumerate_blocks

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/io/vec_stream.h, строка 36 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_vec_stream_enumerate_blocks(iree_io_stream_t * stream,iree_io_vec_stream_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Issues |callback| for each block of data in the stream.
```

<a id="sym-282094"></a>

## iree_check_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/check/module.h, строка 20 · prototype

```
iree_status_t iree_check_module_create(iree_vm_instance_t * instance,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates a native custom module.
```

<a id="sym-282095"></a>

## iree_hal_module_debug_sink_null

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/debugging.h, строка 54 · prototype

```
IREE_API_EXPORT iree_hal_module_debug_sink_t iree_hal_module_debug_sink_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282096"></a>

## iree_hal_module_debug_sink_stdio

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/debugging.h, строка 60 · prototype

```
IREE_API_EXPORT iree_hal_module_debug_sink_t iree_hal_module_debug_sink_stdio(FILE * file)
```

[Одноимённые определения макроса](macros.md#macro-2307)

<a id="sym-282097"></a>

## iree_hal_inline_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/inline/module.h, строка 31 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_inline_module_create(iree_vm_instance_t * instance,iree_hal_inline_module_flags_t flags,iree_hal_module_debug_sink_t debug_sink,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates the inline HAL module for local execution.
This provides ABI compatibility with the full HAL implementation in a much
smaller footprint. The given |device_allocator| will be used for buffer
allocations.
```

<a id="sym-282098"></a>

## iree_hal_loader_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/loader/module.h, строка 28 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_loader_module_create(iree_vm_instance_t * instance,iree_hal_loader_module_flags_t flags,iree_host_size_t loader_count,iree_hal_executable_loader_t ** loaders,iree_allocator_t host_allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates the dynamic HAL executable loader module for local execution.
```

<a id="sym-282099"></a>

## iree_hal_module_device_policy_default

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/module.h, строка 53 · prototype

```
IREE_API_EXPORT iree_hal_module_device_policy_t iree_hal_module_device_policy_default(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282100"></a>

## iree_hal_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/module.h, строка 70 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_create(iree_vm_instance_t * instance,iree_hal_module_device_policy_t device_policy,iree_hal_device_group_t * device_group,iree_hal_module_flags_t flags,iree_hal_module_debug_sink_t debug_sink,iree_allocator_t host_allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates the HAL module initialized to use the devices in |device_group|.
Each context using this module will share the devices and have compatible
allocations. The module retains the device group for its lifetime.
```

<a id="sym-282101"></a>

## iree_hal_module_state_device_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/module.h, строка 78 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_hal_module_state_device_count(iree_vm_module_state_t * module_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-282102"></a>

## iree_hal_module_state_device_get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/module.h, строка 83 · prototype

```
IREE_API_EXPORT iree_hal_device_t * iree_hal_module_state_device_get(iree_vm_module_state_t * module_state,iree_host_size_t index)
```

Комментарий исходника

```
Returns the device at |index| currently in use by the HAL module.
Returns NULL if no device has been initialized yet or the index is out of
bounds.
```

<a id="sym-282103"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 16 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_allocator,iree_hal_allocator_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282104"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 17 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_buffer,iree_hal_buffer_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282105"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 18 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_buffer_view,iree_hal_buffer_view_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282106"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 19 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_channel,iree_hal_channel_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282107"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 20 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_command_buffer,iree_hal_command_buffer_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282108"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 22 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_device,iree_hal_device_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282109"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 23 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_event,iree_hal_event_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282110"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 24 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_executable,iree_hal_executable_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282111"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 25 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_executable_cache,iree_hal_executable_cache_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282112"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 27 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_fence,iree_hal_fence_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282113"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 28 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_file,iree_hal_file_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282114"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 29 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_hal_semaphore,iree_hal_semaphore_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282115"></a>

## iree_hal_module_register_inline_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 37 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_register_inline_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282116"></a>

## iree_hal_module_register_loader_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 41 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_register_loader_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282117"></a>

## iree_hal_module_register_all_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 47 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_register_all_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282118"></a>

## iree_hal_module_resolve_inline_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 51 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_resolve_inline_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282119"></a>

## iree_hal_module_resolve_loader_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 55 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_resolve_loader_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282120"></a>

## iree_hal_module_resolve_all_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 61 · prototype

```
IREE_API_EXPORT iree_status_t iree_hal_module_resolve_all_types(iree_vm_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282121"></a>

## iree_vm_list_get_buffer_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 65 · prototype

```
IREE_API_EXPORT iree_hal_buffer_t * iree_vm_list_get_buffer_assign(const iree_vm_list_t * list,iree_host_size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-282122"></a>

## iree_vm_list_get_buffer_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 67 · prototype

```
IREE_API_EXPORT iree_hal_buffer_t * iree_vm_list_get_buffer_retain(const iree_vm_list_t * list,iree_host_size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-282123"></a>

## iree_vm_list_set_buffer_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 69 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_buffer_retain(iree_vm_list_t * list,iree_host_size_t i,iree_hal_buffer_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-282124"></a>

## iree_vm_list_get_buffer_view_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 72 · prototype

```
IREE_API_EXPORT iree_hal_buffer_view_t * iree_vm_list_get_buffer_view_assign(const iree_vm_list_t * list,iree_host_size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-282125"></a>

## iree_vm_list_get_buffer_view_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 74 · prototype

```
IREE_API_EXPORT iree_hal_buffer_view_t * iree_vm_list_get_buffer_view_retain(const iree_vm_list_t * list,iree_host_size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-282126"></a>

## iree_vm_list_set_buffer_view_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 76 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_buffer_view_retain(iree_vm_list_t * list,iree_host_size_t i,iree_hal_buffer_view_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-282127"></a>

## iree_vm_list_get_fence_assign

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 79 · prototype

```
IREE_API_EXPORT iree_hal_fence_t * iree_vm_list_get_fence_assign(const iree_vm_list_t * list,iree_host_size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-282128"></a>

## iree_vm_list_get_fence_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 81 · prototype

```
IREE_API_EXPORT iree_hal_fence_t * iree_vm_list_get_fence_retain(const iree_vm_list_t * list,iree_host_size_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-282129"></a>

## iree_vm_list_set_fence_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/types.h, строка 83 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_list_set_fence_retain(iree_vm_list_t * list,iree_host_size_t i,iree_hal_fence_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-282130"></a>

## iree_hal_modules_buffer_assert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/utils/buffer_diagnostics.h, строка 21 · prototype

```
iree_status_t iree_hal_modules_buffer_assert(iree_vm_ref_t buffer_ref,iree_vm_ref_t message_ref,iree_device_size_t minimum_length,iree_hal_memory_type_t required_memory_types,iree_hal_buffer_usage_t required_buffer_usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-282131"></a>

## iree_hal_modules_buffer_view_assert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/hal/utils/buffer_diagnostics.h, строка 31 · prototype

```
iree_status_t iree_hal_modules_buffer_view_assert(iree_vm_ref_t buffer_view_ref,iree_vm_ref_t message_ref,iree_hal_element_type_t expected_element_type,iree_hal_encoding_type_t expected_encoding_type,iree_host_size_t expected_shape_rank,const iree_hal_dim_t * expected_shape_dims)
```

Реализация для этой записи пока не установлена.

<a id="sym-282132"></a>

## iree_io_parameters_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/io/parameters/module.h, строка 21 · prototype

```
IREE_API_EXPORT iree_status_t iree_io_parameters_module_create(iree_vm_instance_t * instance,iree_host_size_t provider_count,iree_io_parameter_provider_t * const * providers,iree_allocator_t host_allocator,iree_vm_module_t ** IREE_RESTRICT out_module)
```

Комментарий исходника

```
Creates a module for accessing parameters via a set of |providers|.
The providers are retained for the lifetime of the module.
```

<a id="sym-282133"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 45 · prototype

```
DECLARE_UKERNEL_BINARY_2D(addf,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282134"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 46 · prototype

```
DECLARE_UKERNEL_BINARY_2D(addi,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282135"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 47 · prototype

```
DECLARE_UKERNEL_BINARY_2D(andi,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282136"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 48 · prototype

```
DECLARE_UKERNEL_BINARY_2D(divf,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282137"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 49 · prototype

```
DECLARE_UKERNEL_BINARY_2D(divsi,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282138"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 50 · prototype

```
DECLARE_UKERNEL_BINARY_2D(divui,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282139"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 51 · prototype

```
DECLARE_UKERNEL_BINARY_2D(mulf,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282140"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 52 · prototype

```
DECLARE_UKERNEL_BINARY_2D(muli,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282141"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 53 · prototype

```
DECLARE_UKERNEL_BINARY_2D(ori,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282142"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 54 · prototype

```
DECLARE_UKERNEL_BINARY_2D(shli,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282143"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 55 · prototype

```
DECLARE_UKERNEL_BINARY_2D(shrsi,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282144"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 56 · prototype

```
DECLARE_UKERNEL_BINARY_2D(shrui,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282145"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 57 · prototype

```
DECLARE_UKERNEL_BINARY_2D(subf,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282146"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 58 · prototype

```
DECLARE_UKERNEL_BINARY_2D(subi,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282147"></a>

## DECLARE_UKERNEL_BINARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 59 · prototype

```
DECLARE_UKERNEL_BINARY_2D(xori,iree_uk_uint32_t,x32b)
```

[Одноимённые определения макроса](macros.md#macro-382)

<a id="sym-282148"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 87 · prototype

```
DECLARE_UKERNEL_UNARY_2D(absf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282149"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 88 · prototype

```
DECLARE_UKERNEL_UNARY_2D(ceilf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282150"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 89 · prototype

```
DECLARE_UKERNEL_UNARY_2D(ctlz,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282151"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 90 · prototype

```
DECLARE_UKERNEL_UNARY_2D(expf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282152"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 91 · prototype

```
DECLARE_UKERNEL_UNARY_2D(floorf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282153"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 92 · prototype

```
DECLARE_UKERNEL_UNARY_2D(logf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282154"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 93 · prototype

```
DECLARE_UKERNEL_UNARY_2D(negf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282155"></a>

## DECLARE_UKERNEL_UNARY_2D

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/elementwise.h, строка 94 · prototype

```
DECLARE_UKERNEL_UNARY_2D(rsqrtf,iree_uk_uint32_t,x32u)
```

[Одноимённые определения макроса](macros.md#macro-383)

<a id="sym-282156"></a>

## iree_vmvx_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/module.h, строка 20 · prototype

```
IREE_API_EXPORT iree_status_t iree_vmvx_module_create(iree_vm_instance_t * instance,iree_allocator_t host_allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates the VMVX module with a default configuration.
```

<a id="sym-282157"></a>

## iree_vmvx_module_state_update_workgroup_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/modules/vmvx/module.h, строка 25 · prototype

```
IREE_API_EXPORT void iree_vmvx_module_state_update_workgroup_state(iree_vm_module_state_t * module_state,uint32_t processor_id)
```

Комментарий исходника

```
Updates the context-local state of the module.
```

<a id="sym-282158"></a>

## iree_runtime_call_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 54 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_call_initialize(iree_runtime_session_t * session,iree_vm_function_t function,iree_runtime_call_t * out_call)
```

Комментарий исходника

```
Initializes call state for a call to |function| within |session|.
```

<a id="sym-282159"></a>

## iree_runtime_call_initialize_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 67 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_call_initialize_by_name(iree_runtime_session_t * session,iree_string_view_t full_name,iree_runtime_call_t * out_call)
```

Комментарий исходника

```
Initializes call state for a call to |full_name| within |session|.

The function name matches the original MLIR module and function symbols.
Example:
module @foo {
func.func @bar()
}
The full name of '@bar' is 'foo.bar'.
By default modules have the name 'module'.
```

<a id="sym-282160"></a>

## iree_runtime_call_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 72 · prototype

```
IREE_API_EXPORT void iree_runtime_call_deinitialize(iree_runtime_call_t * call)
```

Комментарий исходника

```
Deinitializes a call by releasing its input and output lists.
```

<a id="sym-282161"></a>

## iree_runtime_call_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 76 · prototype

```
IREE_API_EXPORT void iree_runtime_call_reset(iree_runtime_call_t * call)
```

Комментарий исходника

```
Resets the input and output lists back to 0-length in preparation for
construction of another call.
```

<a id="sym-282162"></a>

## iree_runtime_call_inputs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 81 · prototype

```
IREE_API_EXPORT iree_vm_list_t * iree_runtime_call_inputs(const iree_runtime_call_t * call)
```

Комментарий исходника

```
Returns an initially-empty variant list for passing in function inputs.
The list must be fully populated based on the required arguments of the
function.
```

<a id="sym-282163"></a>

## iree_runtime_call_outputs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 86 · prototype

```
IREE_API_EXPORT iree_vm_list_t * iree_runtime_call_outputs(const iree_runtime_call_t * call)
```

Комментарий исходника

```
Returns an initially-empty variant list for passing in function outputs or
for reading back the results of a call.
```

<a id="sym-282164"></a>

## iree_runtime_call_invoke

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 92 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_call_invoke(iree_runtime_call_t * call,iree_runtime_call_flags_t flags)
```

Комментарий исходника

```
Synchronously invokes the call and returns the status.
The inputs list will remain unchanged to allow for subsequent reuse and the
output list will be populated with the results of the call.
```

<a id="sym-282165"></a>

## iree_runtime_call_inputs_push_back_buffer_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 106 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_call_inputs_push_back_buffer_view(iree_runtime_call_t * call,iree_hal_buffer_view_t * buffer_view)
```

Комментарий исходника

```
Pushes |buffer_view| to the call inputs list.
The value will be retained by the list.
```

<a id="sym-282166"></a>

## iree_runtime_call_outputs_pop_front_buffer_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/call.h, строка 111 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_call_outputs_pop_front_buffer_view(iree_runtime_call_t * call,iree_hal_buffer_view_t ** out_buffer_view)
```

Комментарий исходника

```
Pops a buffer view from the front of the call outputs list.
Ownership of the buffer view transfers to the caller.
```

<a id="sym-282167"></a>

## iree_runtime_instance_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 64 · prototype

```
IREE_API_EXPORT void iree_runtime_instance_options_initialize(iree_runtime_instance_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to its default values.
```

<a id="sym-282168"></a>

## iree_runtime_instance_options_use_all_available_drivers

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 72 · prototype

```
IREE_API_EXPORT void iree_runtime_instance_options_use_all_available_drivers(iree_runtime_instance_options_t * options)
```

Комментарий исходника

```
Sets the instance to use all available drivers registered in the current
binary. This allows for control over driver selection from the build system
using the IREE_HAL_DRIVER_* CMake options.
Sessions may query for the driver listing and select one(s) that are
appropriate.
```

<a id="sym-282169"></a>

## iree_runtime_instance_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 86 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_instance_create(const iree_runtime_instance_options_t * options,iree_allocator_t host_allocator,iree_runtime_instance_t ** out_instance)
```

Комментарий исходника

```
Creates a new instance with the given |options|.
Instances should be shared with as many sessions in an application as is
reasonable to ensure that resources are tracked properly and threads are
managed correctly.

|host_allocator| will be used to allocate the instance and any associated
resources. |out_instance| must be released by the caller.
```

<a id="sym-282170"></a>

## iree_runtime_instance_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 91 · prototype

```
IREE_API_EXPORT void iree_runtime_instance_retain(iree_runtime_instance_t * instance)
```

Комментарий исходника

```
Retains the given |instance| for the caller.
```

<a id="sym-282171"></a>

## iree_runtime_instance_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 95 · prototype

```
IREE_API_EXPORT void iree_runtime_instance_release(iree_runtime_instance_t * instance)
```

Комментарий исходника

```
Releases the given |instance| from the caller.
```

<a id="sym-282172"></a>

## iree_runtime_instance_host_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 102 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_runtime_instance_host_allocator(const iree_runtime_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282173"></a>

## iree_runtime_instance_vm_instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 105 · prototype

```
IREE_API_EXPORT iree_vm_instance_t * iree_runtime_instance_vm_instance(const iree_runtime_instance_t * instance)
```

Комментарий исходника

```
Returns the VM instance shared by all sessions using the runtime instance.
```

<a id="sym-282174"></a>

## iree_runtime_instance_driver_registry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 112 · prototype

```
IREE_API_EXPORT iree_hal_driver_registry_t * iree_runtime_instance_driver_registry(const iree_runtime_instance_t * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-282175"></a>

## iree_runtime_instance_try_create_default_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/instance.h, строка 115 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_instance_try_create_default_device(iree_runtime_instance_t * instance,iree_string_view_t driver_name,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
TODO(#5724): remove this once user modules query devices themselves.
```

<a id="sym-282176"></a>

## iree_runtime_session_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 67 · prototype

```
IREE_API_EXPORT void iree_runtime_session_options_initialize(iree_runtime_session_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to its default values.
```

<a id="sym-282177"></a>

## iree_runtime_session_create_with_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 86 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_create_with_device(iree_runtime_instance_t * instance,const iree_runtime_session_options_t * options,iree_hal_device_t * device,iree_allocator_t host_allocator,iree_runtime_session_t ** out_session)
```

Комментарий исходника

```
Creates a new session forced to use the given |device|.
This bypasses any device enumeration performed by the loaded modules but
the loaded modules will still verify that the device matches their
requirements.

A base set of modules may be added by the runtime during creation based on
|options| and users may load additional modules - such as the one containing
their user code - by using the iree_vm_context_t provided by
iree_runtime_session_context.

|host_allocator| will be used to allocate the session and any associated
resources. |out_session| must be released by the caller.
```

<a id="sym-282178"></a>

## iree_runtime_session_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 92 · prototype

```
IREE_API_EXPORT void iree_runtime_session_retain(iree_runtime_session_t * session)
```

Комментарий исходника

```
Retains the given |session| for the caller.
```

<a id="sym-282179"></a>

## iree_runtime_session_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 96 · prototype

```
IREE_API_EXPORT void iree_runtime_session_release(iree_runtime_session_t * session)
```

Комментарий исходника

```
Releases the given |session| from the caller.
```

<a id="sym-282180"></a>

## iree_runtime_session_host_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 103 · prototype

```
IREE_API_EXPORT iree_allocator_t iree_runtime_session_host_allocator(const iree_runtime_session_t * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-282181"></a>

## iree_runtime_session_instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 106 · prototype

```
IREE_API_EXPORT iree_runtime_instance_t * iree_runtime_session_instance(const iree_runtime_session_t * session)
```

Комментарий исходника

```
Returns the instance the session uses for shared resources.
```

<a id="sym-282182"></a>

## iree_runtime_session_context

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 112 · prototype

```
IREE_API_EXPORT iree_vm_context_t * iree_runtime_session_context(const iree_runtime_session_t * session)
```

Комментарий исходника

```
Returns the VM context used to load and link modules.
The context can be used to perform additional reflection over the loaded
modules or load additional modules (if supported).
```

<a id="sym-282183"></a>

## iree_runtime_session_device

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 121 · prototype

```
IREE_API_EXPORT iree_hal_device_t * iree_runtime_session_device(const iree_runtime_session_t * session)
```

Комментарий исходника

```
Returns the HAL device being used for execution.

NOTE: this device will not be available until initialized by a user module
and will return NULL if queried prior.

NOTE: this API does not support multiple devices.
```

<a id="sym-282184"></a>

## iree_runtime_session_device_allocator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 132 · prototype

```
IREE_API_EXPORT iree_hal_allocator_t * iree_runtime_session_device_allocator(const iree_runtime_session_t * session)
```

Комментарий исходника

```
Returns the device allocator used to allocate compatible buffers.
Buffers from other allocators may not be compatible and require importing
prior to being usable by the session.

NOTE: this device allocator will not be available until initialized by a
user module and will return NULL if queried prior.

NOTE: this API does not support multiple devices.
```

<a id="sym-282185"></a>

## iree_runtime_session_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 140 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_trim(iree_runtime_session_t * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-282186"></a>

## iree_runtime_session_append_module

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 147 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_append_module(iree_runtime_session_t * session,iree_vm_module_t * module)
```

Комментарий исходника

```
Appends the given |module| to the context.
The module will be retained by the context.

NOTE: only valid if the context is not yet frozen; see
iree_vm_context_freeze for more information.
```

<a id="sym-282187"></a>

## iree_runtime_session_append_bytecode_module_from_memory

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 164 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_append_bytecode_module_from_memory(iree_runtime_session_t * session,iree_const_byte_span_t flatbuffer_data,iree_allocator_t flatbuffer_allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-282188"></a>

## iree_runtime_session_append_bytecode_module_from_file

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 173 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_append_bytecode_module_from_file(iree_runtime_session_t * session,const char * file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-282189"></a>

## iree_runtime_session_append_bytecode_module_from_stdin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 181 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_append_bytecode_module_from_stdin(iree_runtime_session_t * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-282190"></a>

## iree_runtime_session_lookup_function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 195 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_lookup_function(const iree_runtime_session_t * session,iree_string_view_t full_name,iree_vm_function_t * out_function)
```

Комментарий исходника

```
Sets |out_function| to an exported function with the fully-qualified name
of |full_name| or returns IREE_STATUS_NOT_FOUND. The function reference is
valid for the lifetime of |session|.

The function name matches the original MLIR module and function symbols.
Example:
module @foo {
func.func @bar()
}
The full name of '@bar' is 'foo.bar'.
By default modules have the name 'module'.
```

<a id="sym-282191"></a>

## iree_runtime_session_call

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 211 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_call(iree_runtime_session_t * session,const iree_vm_function_t * function,iree_vm_list_t * input_list,iree_vm_list_t * output_list)
```

Комментарий исходника

```
Synchronously issues a generic function call.

|input_list| is used to pass values and objects into the target function and
must match the signature defined by the compiled function. List ownership
remains with the caller.

|output_list| is populated after the function completes execution with the
output values and objects of the function. List ownership remains with the
caller.

Functions with either no inputs or outputs may provide NULL for the
respective list.
```

<a id="sym-282192"></a>

## iree_runtime_session_call_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 220 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_call_by_name(iree_runtime_session_t * session,iree_string_view_t full_name,iree_vm_list_t * input_list,iree_vm_list_t * output_list)
```

Комментарий исходника

```
Synchronously issues a generic function call by fully-qualified name.
This is equivalent to performing a iree_runtime_session_lookup_function
followed by a iree_runtime_session_call. When calling the same function
repeatedly callers should perform the lookup and cache the resulting function
handle to avoid repeated lookups.
```

<a id="sym-282193"></a>

## iree_runtime_session_call_direct

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/runtime/session.h, строка 232 · prototype

```
IREE_API_EXPORT iree_status_t iree_runtime_session_call_direct(iree_runtime_session_t * session,const iree_vm_function_call_t call)
```

Комментарий исходника

```
Synchronously issues a direct function call.
This bypasses signature verification and directly calls through the VM ABI.
Though still safe(ish) the errors reported on a signature mismatch will be
much less useful than a call performed via the more generic methods. Treat
this as a low-level technique only to be used when the calling host code and
callee modules are known to be compatible.

See iree_vm_function_call_t for more information.
```

<a id="sym-282194"></a>

## iree_hal_debug_FileLineLocDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 12 · prototype

```
int iree_hal_debug_FileLineLocDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0283.md#sym-282198)

<a id="sym-282195"></a>

## iree_hal_debug_StageLocationDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 13 · prototype

```
int iree_hal_debug_StageLocationDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0283.md#sym-282207)

<a id="sym-282196"></a>

## iree_hal_debug_ExportDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 14 · prototype

```
int iree_hal_debug_ExportDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0283.md#sym-282216)

<a id="sym-282197"></a>

## iree_hal_debug_SourceFileDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 15 · prototype

```
int iree_hal_debug_SourceFileDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0283.md#sym-282225)

<a id="sym-282198"></a>

## iree_hal_debug_FileLineLocDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 17 · function

```
int iree_hal_debug_FileLineLocDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 17–23

```
19 Объявляет — int ret;
20 Если ((ret = flatcc_verify_string_field(td, 0, 0) /* filename */))
20   Возвращает ret
21 Если ((ret = flatcc_verify_field(td, 1, 4, 4) /* line */))
21   Возвращает ret
22 Возвращает flatcc_verify_ok
```

<a id="sym-282199"></a>

## iree_hal_debug_FileLineLocDef_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 25 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_FileLineLocDef_identifier, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_FileLineLocDef_identifier, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282200"></a>

## iree_hal_debug_FileLineLocDef_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 30 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_FileLineLocDef_identifier, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_FileLineLocDef_identifier, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282201"></a>

## iree_hal_debug_FileLineLocDef_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 35 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_FileLineLocDef_type_identifier, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_FileLineLocDef_type_identifier, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282202"></a>

## iree_hal_debug_FileLineLocDef_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 40 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_FileLineLocDef_type_identifier, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_FileLineLocDef_type_identifier, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282203"></a>

## iree_hal_debug_FileLineLocDef_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 45 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282204"></a>

## iree_hal_debug_FileLineLocDef_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 50 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, fid, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, fid, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282205"></a>

## iree_hal_debug_FileLineLocDef_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 55 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282206"></a>

## iree_hal_debug_FileLineLocDef_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 60 · function

```
int iree_hal_debug_FileLineLocDef_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root_with_size с аргументами buf, bufsiz, thash, &iree_hal_debug_FileLineLocDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает flatcc_verify_table_as_typed_root_with_size(buf, bufsiz, thash, &iree_hal_debug_FileLineLocDef_verify_table)
```

<a id="sym-282207"></a>

## iree_hal_debug_StageLocationDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 65 · function

```
int iree_hal_debug_StageLocationDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 65–71

```
67 Объявляет — int ret;
68 Если ((ret = flatcc_verify_string_field(td, 0, 0) /* stage */))
68   Возвращает ret
69 Если ((ret = flatcc_verify_table_field(td, 1, 0, &iree_hal_debug_FileLineLocDef_verify_table) /* location */))
69   Возвращает ret
70 Возвращает flatcc_verify_ok
```

<a id="sym-282208"></a>

## iree_hal_debug_StageLocationDef_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 73 · function

```
int iree_hal_debug_StageLocationDef_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_StageLocationDef_identifier, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_StageLocationDef_identifier, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282209"></a>

## iree_hal_debug_StageLocationDef_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 78 · function

```
int iree_hal_debug_StageLocationDef_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_StageLocationDef_identifier, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_StageLocationDef_identifier, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282210"></a>

## iree_hal_debug_StageLocationDef_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 83 · function

```
int iree_hal_debug_StageLocationDef_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_StageLocationDef_type_identifier, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_StageLocationDef_type_identifier, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282211"></a>

## iree_hal_debug_StageLocationDef_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 88 · function

```
int iree_hal_debug_StageLocationDef_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_StageLocationDef_type_identifier, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_StageLocationDef_type_identifier, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282212"></a>

## iree_hal_debug_StageLocationDef_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 93 · function

```
int iree_hal_debug_StageLocationDef_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282213"></a>

## iree_hal_debug_StageLocationDef_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 98 · function

```
int iree_hal_debug_StageLocationDef_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, fid, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, fid, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282214"></a>

## iree_hal_debug_StageLocationDef_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 103 · function

```
int iree_hal_debug_StageLocationDef_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282215"></a>

## iree_hal_debug_StageLocationDef_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 108 · function

```
int iree_hal_debug_StageLocationDef_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root_with_size с аргументами buf, bufsiz, thash, &iree_hal_debug_StageLocationDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает flatcc_verify_table_as_typed_root_with_size(buf, bufsiz, thash, &iree_hal_debug_StageLocationDef_verify_table)
```

<a id="sym-282216"></a>

## iree_hal_debug_ExportDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 113 · function

```
int iree_hal_debug_ExportDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 113–120

```
115 Объявляет — int ret;
116 Если ((ret = flatcc_verify_string_field(td, 0, 0) /* name */))
116   Возвращает ret
117 Если ((ret = flatcc_verify_table_field(td, 1, 0, &iree_hal_debug_FileLineLocDef_verify_table) /* location */))
117   Возвращает ret
118 Если ((ret = flatcc_verify_table_vector_field(td, 2, 0, &iree_hal_debug_StageLocationDef_verify_table) /* stage_locations */))
118   Возвращает ret
119 Возвращает flatcc_verify_ok
```

<a id="sym-282217"></a>

## iree_hal_debug_ExportDef_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 122 · function

```
int iree_hal_debug_ExportDef_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_ExportDef_identifier, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_ExportDef_identifier, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282218"></a>

## iree_hal_debug_ExportDef_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 127 · function

```
int iree_hal_debug_ExportDef_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_ExportDef_identifier, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_ExportDef_identifier, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282219"></a>

## iree_hal_debug_ExportDef_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 132 · function

```
int iree_hal_debug_ExportDef_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_ExportDef_type_identifier, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_ExportDef_type_identifier, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282220"></a>

## iree_hal_debug_ExportDef_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 137 · function

```
int iree_hal_debug_ExportDef_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_ExportDef_type_identifier, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_ExportDef_type_identifier, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282221"></a>

## iree_hal_debug_ExportDef_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 142 · function

```
int iree_hal_debug_ExportDef_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282222"></a>

## iree_hal_debug_ExportDef_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 147 · function

```
int iree_hal_debug_ExportDef_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, fid, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, fid, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282223"></a>

## iree_hal_debug_ExportDef_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 152 · function

```
int iree_hal_debug_ExportDef_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282224"></a>

## iree_hal_debug_ExportDef_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 157 · function

```
int iree_hal_debug_ExportDef_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root_with_size с аргументами buf, bufsiz, thash, &iree_hal_debug_ExportDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает flatcc_verify_table_as_typed_root_with_size(buf, bufsiz, thash, &iree_hal_debug_ExportDef_verify_table)
```

<a id="sym-282225"></a>

## iree_hal_debug_SourceFileDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 162 · function

```
int iree_hal_debug_SourceFileDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 162–168

```
164 Объявляет — int ret;
165 Если ((ret = flatcc_verify_string_field(td, 0, 0) /* path */))
165   Возвращает ret
166 Если ((ret = flatcc_verify_vector_field(td, 1, 0, 1, 1, INT64_C(4294967295)) /* content */))
166   Возвращает ret
167 Возвращает flatcc_verify_ok
```

<a id="sym-282226"></a>

## iree_hal_debug_SourceFileDef_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 170 · function

```
int iree_hal_debug_SourceFileDef_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_SourceFileDef_identifier, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_SourceFileDef_identifier, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282227"></a>

## iree_hal_debug_SourceFileDef_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 175 · function

```
int iree_hal_debug_SourceFileDef_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_SourceFileDef_identifier, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_SourceFileDef_identifier, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282228"></a>

## iree_hal_debug_SourceFileDef_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 180 · function

```
int iree_hal_debug_SourceFileDef_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_debug_SourceFileDef_type_identifier, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_debug_SourceFileDef_type_identifier, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282229"></a>

## iree_hal_debug_SourceFileDef_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 185 · function

```
int iree_hal_debug_SourceFileDef_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_debug_SourceFileDef_type_identifier, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_debug_SourceFileDef_type_identifier, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282230"></a>

## iree_hal_debug_SourceFileDef_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 190 · function

```
int iree_hal_debug_SourceFileDef_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282231"></a>

## iree_hal_debug_SourceFileDef_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 195 · function

```
int iree_hal_debug_SourceFileDef_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, fid, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, fid, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282232"></a>

## iree_hal_debug_SourceFileDef_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 200 · function

```
int iree_hal_debug_SourceFileDef_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282233"></a>

## iree_hal_debug_SourceFileDef_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/executable_debug_info_verifier.h, строка 205 · function

```
int iree_hal_debug_SourceFileDef_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root_with_size с аргументами buf, bufsiz, thash, &iree_hal_debug_SourceFileDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает flatcc_verify_table_as_typed_root_with_size(buf, bufsiz, thash, &iree_hal_debug_SourceFileDef_verify_table)
```

<a id="sym-282234"></a>

## iree_hal_unreal_UnrealShaderDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 15 · prototype

```
int iree_hal_unreal_UnrealShaderDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0283.md#sym-282236)

<a id="sym-282235"></a>

## iree_hal_unreal_ExecutableDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 16 · prototype

```
int iree_hal_unreal_ExecutableDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

[Разбор связанной реализации](symbols-0283.md#sym-282245)

<a id="sym-282236"></a>

## iree_hal_unreal_UnrealShaderDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 18 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 18–26

```
20 Объявляет — int ret;
21 Если ((ret = flatcc_verify_string_field(td, 0, 0) /* source_file_name */))
21   Возвращает ret
22 Если ((ret = flatcc_verify_string_field(td, 1, 0) /* module_name */))
22   Возвращает ret
23 Если ((ret = flatcc_verify_string_field(td, 2, 0) /* entry_point */))
23   Возвращает ret
24 Если ((ret = flatcc_verify_table_field(td, 3, 0, &iree_hal_debug_ExportDef_verify_table) /* debug_info */))
24   Возвращает ret
25 Возвращает flatcc_verify_ok
```

<a id="sym-282237"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 28 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_unreal_UnrealShaderDef_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_unreal_UnrealShaderDef_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282238"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 33 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_unreal_UnrealShaderDef_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_unreal_UnrealShaderDef_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282239"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 38 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_unreal_UnrealShaderDef_type_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_unreal_UnrealShaderDef_type_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282240"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 43 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_unreal_UnrealShaderDef_type_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_unreal_UnrealShaderDef_type_identifier, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282241"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 48 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282242"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 53 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, fid, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, fid, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282243"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 58 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282244"></a>

## iree_hal_unreal_UnrealShaderDef_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 63 · function

```
int iree_hal_unreal_UnrealShaderDef_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root_with_size с аргументами buf, bufsiz, thash, &iree_hal_unreal_UnrealShaderDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает flatcc_verify_table_as_typed_root_with_size(buf, bufsiz, thash, &iree_hal_unreal_UnrealShaderDef_verify_table)
```

<a id="sym-282245"></a>

## iree_hal_unreal_ExecutableDef_verify_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 68 · function

```
int iree_hal_unreal_ExecutableDef_verify_table(flatcc_table_verifier_descriptor_t * td)
```

AST · строки 68–74

```
70 Объявляет — int ret;
71 Если ((ret = flatcc_verify_table_vector_field(td, 0, 0, &iree_hal_unreal_UnrealShaderDef_verify_table) /* unreal_shaders */))
71   Возвращает ret
72 Если ((ret = flatcc_verify_table_vector_field(td, 1, 0, &iree_hal_debug_SourceFileDef_verify_table) /* source_files */))
72   Возвращает ret
73 Возвращает flatcc_verify_ok
```

<a id="sym-282246"></a>

## iree_hal_unreal_ExecutableDef_verify_as_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 76 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_unreal_ExecutableDef_identifier, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_unreal_ExecutableDef_identifier, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282247"></a>

## iree_hal_unreal_ExecutableDef_verify_as_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 81 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_unreal_ExecutableDef_identifier, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_unreal_ExecutableDef_identifier, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282248"></a>

## iree_hal_unreal_ExecutableDef_verify_as_typed_root

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 86 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_typed_root(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, iree_hal_unreal_ExecutableDef_type_identifier, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает flatcc_verify_table_as_root(buf, bufsiz, iree_hal_unreal_ExecutableDef_type_identifier, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282249"></a>

## iree_hal_unreal_ExecutableDef_verify_as_typed_root_with_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 91 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_typed_root_with_size(const void * buf,size_t bufsiz)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, iree_hal_unreal_ExecutableDef_type_identifier, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, iree_hal_unreal_ExecutableDef_type_identifier, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282250"></a>

## iree_hal_unreal_ExecutableDef_verify_as_root_with_identifier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 96 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_root_with_identifier(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root с аргументами buf, bufsiz, fid, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает flatcc_verify_table_as_root(buf, bufsiz, fid, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282251"></a>

## iree_hal_unreal_ExecutableDef_verify_as_root_with_identifier_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 101 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_root_with_identifier_and_size(const void * buf,size_t bufsiz,const char * fid)
```

Возвращает результат flatcc_verify_table_as_root_with_size с аргументами buf, bufsiz, fid, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает flatcc_verify_table_as_root_with_size(buf, bufsiz, fid, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282252"></a>

## iree_hal_unreal_ExecutableDef_verify_as_root_with_type_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 106 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_root_with_type_hash(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root с аргументами buf, bufsiz, thash, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает flatcc_verify_table_as_typed_root(buf, bufsiz, thash, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282253"></a>

## iree_hal_unreal_ExecutableDef_verify_as_root_with_type_hash_and_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/schemas/unreal_executable_def_verifier.h, строка 111 · function

```
int iree_hal_unreal_ExecutableDef_verify_as_root_with_type_hash_and_size(const void * buf,size_t bufsiz,flatbuffers_thash_t thash)
```

Возвращает результат flatcc_verify_table_as_typed_root_with_size с аргументами buf, bufsiz, thash, &iree_hal_unreal_ExecutableDef_verify_table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает flatcc_verify_table_as_typed_root_with_size(buf, bufsiz, thash, &iree_hal_unreal_ExecutableDef_verify_table)
```

<a id="sym-282254"></a>

## iree_task_affinity_for_worker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 31 · function

```
iree_task_affinity_set_t iree_task_affinity_for_worker(uint8_t worker_index)
```

AST · строки 31–34

```
33 Возвращает 1ull << worker_index
```

<a id="sym-282255"></a>

## iree_task_affinity_for_worker_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 37 · function

```
iree_task_affinity_set_t iree_task_affinity_for_worker_range(uint8_t worker_start,uint8_t worker_end)
```

AST · строки 37–40

```
39 Возвращает ((1ull << (worker_start - 1)) - 1) ^ ((1ull << worker_end) - 1)
```

<a id="sym-282256"></a>

## iree_task_affinity_for_any_worker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 43 · function

```
iree_task_affinity_set_t iree_task_affinity_for_any_worker(void)
```

AST · строки 43–45

```
44 Возвращает UINT64_MAX
```

<a id="sym-282257"></a>

## iree_atomic_task_affinity_set_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 62 · function

```
iree_task_affinity_set_t iree_atomic_task_affinity_set_load(iree_atomic_task_affinity_set_t * set,iree_memory_order_t order)
```

Возвращает результат iree_atomic_load с аргументами set, order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает iree_atomic_load(set, order)
```

<a id="sym-282258"></a>

## iree_atomic_task_affinity_set_store

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 67 · function

```
void iree_atomic_task_affinity_set_store(iree_atomic_task_affinity_set_t * set,iree_task_affinity_set_t value,iree_memory_order_t order)
```

Передаёт управление iree_atomic_store с аргументами set, value, order. Сам вызов записан как отдельная инструкция.

AST · строки 67–71

```
70 Вызывает iree_atomic_store(set, value, order)
```

<a id="sym-282259"></a>

## iree_atomic_task_affinity_set_fetch_and

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 73 · function

```
iree_task_affinity_set_t iree_atomic_task_affinity_set_fetch_and(iree_atomic_task_affinity_set_t * set,iree_task_affinity_set_t value,iree_memory_order_t order)
```

Возвращает результат iree_atomic_fetch_and с аргументами set, value, order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–77

```
76 Возвращает iree_atomic_fetch_and(set, value, order)
```

<a id="sym-282260"></a>

## iree_atomic_task_affinity_set_fetch_or

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/affinity_set.h, строка 79 · function

```
iree_task_affinity_set_t iree_atomic_task_affinity_set_fetch_or(iree_atomic_task_affinity_set_t * set,iree_task_affinity_set_t value,iree_memory_order_t order)
```

Возвращает результат iree_atomic_fetch_or с аргументами set, value, order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–83

```
82 Возвращает iree_atomic_fetch_or(set, value, order)
```

<a id="sym-282261"></a>

## iree_task_executor_options_initialize_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/api.h, строка 24 · prototype

```
iree_status_t iree_task_executor_options_initialize_from_flags(iree_task_executor_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| from the command line flags.
Used in place of iree_task_executor_options_initialize.
```

<a id="sym-282262"></a>

## iree_task_topology_initialize_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/api.h, строка 30 · prototype

```
iree_status_t iree_task_topology_initialize_from_flags(iree_task_topology_node_id_t node_id,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes |out_topology| from the command line flags.
Depending on the mode flags |node_id| will be used to pin the topology to a
specific NUMA node.
```

<a id="sym-282263"></a>

## iree_task_executors_create_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/api.h, строка 52 · prototype

```
iree_status_t iree_task_executors_create_from_flags(iree_allocator_t host_allocator,iree_host_size_t executor_capacity,iree_task_executor_t ** executors,iree_host_size_t * out_executor_count)
```

Комментарий исходника

```
Creates zero or more task executors from the current command line flags.
This creates one executor per topology selected using the same executor
parameters as specified by flags. |executors| is populated with retained
executor instances and callers must reserve the |executors| memory before
calling and release all executors using iree_task_executor_release when done
with them.

This utility method is useful when only a single type of executor exists
within a process as the flags are globals. When multiple executors may exist
or programmatic configuration is needed use the iree_task_executor_create
method directly.

Returns the total number of executors in |out_executor_count|.
Returns IREE_STATUS_OUT_OF_RANGE if |executor_capacity| is insufficient and
the caller needs to provide more storage in |executors|.
```

<a id="sym-282264"></a>

## iree_task_executor_options_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 309 · prototype

```
void iree_task_executor_options_initialize(iree_task_executor_options_t * out_options)
```

Комментарий исходника

```
Initializes |out_options| to default values.
```

<a id="sym-282265"></a>

## iree_task_executor_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 320 · prototype

```
iree_status_t iree_task_executor_create(iree_task_executor_options_t options,const iree_task_topology_t * topology,iree_allocator_t allocator,iree_task_executor_t ** out_executor)
```

Комментарий исходника

```
Creates a task executor using the specified topology.
|options| must be initialized with iree_task_executor_options_initialize by
callers and then overridden as required.
|topology| is only used during creation and need not live beyond this call.
|out_executor| must be released by the caller.
```

<a id="sym-282266"></a>

## iree_task_executor_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 326 · prototype

```
void iree_task_executor_retain(iree_task_executor_t * executor)
```

Комментарий исходника

```
Retains the given |executor| for the caller.
```

<a id="sym-282267"></a>

## iree_task_executor_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 329 · prototype

```
void iree_task_executor_release(iree_task_executor_t * executor)
```

Комментарий исходника

```
Releases the given |executor| from the caller.
```

<a id="sym-282268"></a>

## iree_task_executor_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 332 · prototype

```
void iree_task_executor_trim(iree_task_executor_t * executor)
```

Комментарий исходника

```
Trims pools and caches used by the executor and its workers.
```

<a id="sym-282269"></a>

## iree_task_executor_worker_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 336 · prototype

```
iree_host_size_t iree_task_executor_worker_count(iree_task_executor_t * executor)
```

Комментарий исходника

```
Returns the number of live workers usable by the executor.
The actual number used for any particular operation is dynamic.
```

<a id="sym-282270"></a>

## iree_task_executor_event_pool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 343 · prototype

```
iree_event_pool_t * iree_task_executor_event_pool(iree_task_executor_t * executor)
```

Комментарий исходника

```
Returns an iree_event_t pool managed by the executor.
Users of the task system should acquire their transient events from this.
Long-lived events should be allocated on their own in order to avoid
expending the pool and harming high-frequency event acquisition.
```

<a id="sym-282271"></a>

## iree_task_executor_acquire_fence

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 347 · prototype

```
iree_status_t iree_task_executor_acquire_fence(iree_task_executor_t * executor,iree_task_scope_t * scope,iree_task_fence_t ** out_fence)
```

Комментарий исходника

```
Acquires a fence for the given |scope| from the executor fence pool.
```

<a id="sym-282272"></a>

## iree_task_executor_submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 366 · prototype

```
void iree_task_executor_submit(iree_task_executor_t * executor,iree_task_submission_t * submission)
```

Комментарий исходника

```
Submits a batch of tasks for execution.
The submission represents a DAG of tasks all reachable from the initial
submission lists.

Ownership of the tasks remains with the caller for the lifetime of the
submission unless tasks have a custom pool specified that they can be
returned to.

Safe to call from any thread. Wait-free but may block for a small duration
during initial scheduling of the submitted tasks.

NOTE: it's possible for all work in the submission to complete prior to this
function returning.
```

<a id="sym-282273"></a>

## iree_task_executor_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 376 · prototype

```
void iree_task_executor_flush(iree_task_executor_t * executor)
```

Комментарий исходника

```
Flushes any pending task batches for execution.

Safe to call from any thread. Wait-free but may block for a small duration
during initial scheduling of the submitted tasks.

NOTE: due to races it's possible for new work to arrive from other threads
after the flush has occurred but prior to this call returning.
```

<a id="sym-282274"></a>

## iree_task_executor_donate_caller

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor.h, строка 406 · prototype

```
iree_status_t iree_task_executor_donate_caller(iree_task_executor_t * executor,iree_wait_source_t wait_source,iree_timeout_t timeout)
```

Комментарий исходника

```
Donates the calling thread to the executor until either |wait_source|
resolves or |timeout| is exceeded. Flushes any pending task batches prior
to doing any work or waiting.

If there are no tasks available then the calling thread will block as if
iree_wait_source_wait_one had been used on |wait_source|. If tasks are ready
then the caller will not block prior to starting to perform work on behalf of
the executor.

Donation is intended as an optimization to elide context switches when the
caller would have waited anyway; now instead of performing a kernel wait and
most certainly incurring a context switch the caller immediately begins
taking work from the queue - likely even prior to any of the executor workers
waking (assuming they were idle).

Note that donation may not always be strictly a win: the caller may have an
arbitrary thread affinity that may cause oversubscription of resources within
the topology. This can cause additional contention for compute resources and
increase kernel scheduling overhead as threads are swapped or migrated.
Measure, measure, measure! If there is any IO that can be performed during
the time that a caller would otherwise donate themselves to the executor that
should always be preferred as should smaller computation (again to not
oversubscribe resources). Treat donation as a hail mary to prevent a kernel
wait and not something that will magically make things execute faster.
Especially in large applications it's almost certainly better to do something
useful with the calling thread (even if that's go to sleep).

Safe to call from any thread (though bad to reentrantly call from workers).
```

<a id="sym-282275"></a>

## iree_task_executor_t::IREE_TRACE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor_impl.h, строка 35 · prototype

```
iree_task_executor_t::IREE_TRACE(const char * trace_name;)
```

[Одноимённые определения макроса](macros.md#macro-699)

Комментарий исходника

```
Leaked dynamically allocated name used for tracing calls.
This pointer - once allocated - will be valid for the lifetime of the
process and can be used for IREE_TRACE plotting/allocation calls.
```

<a id="sym-282276"></a>

## iree_task_executor_merge_submission

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor_impl.h, строка 136 · prototype

```
void iree_task_executor_merge_submission(iree_task_executor_t * executor,iree_task_submission_t * submission)
```

Комментарий исходника

```
Merges a submission into the primary FIFO queues.
Coordinators will fetch items from here as workers demand them but otherwise
not be notified of the changes (waiting until coordination runs again).

May be called from any thread.
```

<a id="sym-282277"></a>

## iree_task_executor_schedule_ready_tasks

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor_impl.h, строка 141 · prototype

```
void iree_task_executor_schedule_ready_tasks(iree_task_executor_t * executor,iree_task_submission_t * pending_submission,iree_task_post_batch_t * post_batch)
```

Комментарий исходника

```
Schedules all ready tasks in the |pending_submission| list.
Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282278"></a>

## iree_task_executor_coordinate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor_impl.h, строка 154 · prototype

```
void iree_task_executor_coordinate(iree_task_executor_t * executor,iree_task_worker_t * current_worker)
```

Комментарий исходника

```
Dispatches tasks in the global submission queue to workers.
|current_worker| will be NULL if called from a non-worker thread and
otherwise be the current worker; used to avoid round-tripping through the
whole system to post to oneself.

If the |current_worker| has no more work remaining then the calling thread
may wait on any pending wait tasks until one resolves or more work is
scheduled for the worker. If no worker is provided the call will return
without waiting.
```

<a id="sym-282279"></a>

## iree_task_executor_try_steal_task

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/executor_impl.h, строка 160 · prototype

```
iree_task_t * iree_task_executor_try_steal_task(iree_task_executor_t * executor,iree_task_affinity_set_t constructive_sharing_mask,uint32_t max_theft_attempts,iree_prng_minilcg128_state_t * theft_prng,iree_task_queue_t * local_task_queue)
```

Комментарий исходника

```
Tries to steal an entire task from a sibling worker (based on topology).
Returns a task that is available (has not yet begun processing at all).
May steal multiple tasks and add them to the |local_task_queue|.
```

<a id="sym-282280"></a>

## IREE_TYPED_ATOMIC_SLIST_WRAPPER

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 26 · prototype

```
IREE_TYPED_ATOMIC_SLIST_WRAPPER(iree_atomic_task,iree_task_t,offsetof (iree_task_t,next_task))
```

[Одноимённые определения макроса](macros.md#macro-700)

Комментарий исходника

```
iree_atomic_task_slist_t, an atomic approximately LIFO singly-linked list.
iree_task_list_t should be preferred when working with
uncontended/thread-local lists as it has no overhead, while the
iree_atomic_task_slist_t should be used when multiple threads may need to
share lists of tasks (free lists, mailboxes, etc).
```

<a id="sym-282281"></a>

## iree_atomic_task_slist_discard

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 31 · prototype

```
void iree_atomic_task_slist_discard(iree_atomic_task_slist_t * slist)
```

Комментарий исходника

```
Discards a task list; should be used for failure cleanup during list
construction to ensure intrusive pointers are reset.
```

<a id="sym-282282"></a>

## iree_task_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 43 · prototype

```
void iree_task_list_initialize(iree_task_list_t * out_list)
```

Комментарий исходника

```
Initializes an empty task list.
```

<a id="sym-282283"></a>

## iree_task_list_move

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 46 · prototype

```
void iree_task_list_move(iree_task_list_t * list,iree_task_list_t * out_list)
```

Комментарий исходника

```
Moves |list| into |out_list|, leaving |list| empty.
```

<a id="sym-282284"></a>

## iree_task_list_discard

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 51 · prototype

```
void iree_task_list_discard(iree_task_list_t * list)
```

Комментарий исходника

```
Discards a task list; should be used for failure cleanup during list
construction to ensure intrusive pointers are reset. List is immediately
reusable as if it had been initialized.
```

<a id="sym-282285"></a>

## iree_task_list_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 54 · prototype

```
bool iree_task_list_is_empty(const iree_task_list_t * list)
```

Комментарий исходника

```
Returns true if the list is empty.
```

<a id="sym-282286"></a>

## iree_task_list_calculate_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 59 · prototype

```
iree_host_size_t iree_task_list_calculate_size(const iree_task_list_t * list)
```

Комментарий исходника

```
Counts the total number of tasks in the list.
WARNING: this requires an O(n) walk of the entire list; use this only for
debugging or when the list is known to be small and hot in cache.
```

<a id="sym-282287"></a>

## iree_task_list_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 62 · prototype

```
iree_task_t * iree_task_list_front(iree_task_list_t * list)
```

Комментарий исходника

```
Returns the first task in the list, if any.
```

<a id="sym-282288"></a>

## iree_task_list_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 65 · prototype

```
iree_task_t * iree_task_list_back(iree_task_list_t * list)
```

Комментарий исходника

```
Returns the last task in the list, if any.
```

<a id="sym-282289"></a>

## iree_task_list_push_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 69 · prototype

```
void iree_task_list_push_back(iree_task_list_t * list,iree_task_t * task)
```

Комментарий исходника

```
Pushes a task onto the back of the task list. The task list takes ownership
of |task|.
```

<a id="sym-282290"></a>

## iree_task_list_push_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 73 · prototype

```
void iree_task_list_push_front(iree_task_list_t * list,iree_task_t * task)
```

Комментарий исходника

```
Pushes a task onto the front of the task list. The task list takes ownership
of |task|.
```

<a id="sym-282291"></a>

## iree_task_list_pop_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 77 · prototype

```
iree_task_t * iree_task_list_pop_front(iree_task_list_t * list)
```

Комментарий исходника

```
Pops a task from the front of the task list or returns NULL if the list is
empty. Caller takes ownership of the returned task.
```

<a id="sym-282292"></a>

## iree_task_list_erase

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 82 · prototype

```
void iree_task_list_erase(iree_task_list_t * list,iree_task_t * prev_task,iree_task_t * task)
```

Комментарий исходника

```
Erases |task| from the list.
|prev_task| must point to the task immediately prior to |task| in the list
or NULL if the task was at the head.
```

<a id="sym-282293"></a>

## iree_task_list_prepend

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 86 · prototype

```
void iree_task_list_prepend(iree_task_list_t * list,iree_task_list_t * prefix)
```

Комментарий исходника

```
Prepends |prefix| onto the beginning of |list|. |prefix| will be reset.
```

<a id="sym-282294"></a>

## iree_task_list_append

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 89 · prototype

```
void iree_task_list_append(iree_task_list_t * list,iree_task_list_t * suffix)
```

Комментарий исходника

```
Appends |suffix| onto the end of |list|. |suffix| will be reset.
```

<a id="sym-282295"></a>

## iree_task_list_append_from_fifo_slist

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 92 · prototype

```
void iree_task_list_append_from_fifo_slist(iree_task_list_t * list,iree_atomic_task_slist_t * slist)
```

Комментарий исходника

```
Flushes the given |slist| and appends all tasks to the list in FIFO order.
```

<a id="sym-282296"></a>

## iree_task_list_reverse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 97 · prototype

```
void iree_task_list_reverse(iree_task_list_t * list)
```

Комментарий исходника

```
Reverses the list in-place.
Requires a full O(n) traversal.
```

<a id="sym-282297"></a>

## iree_task_list_split

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/list.h, строка 101 · prototype

```
void iree_task_list_split(iree_task_list_t * head_list,iree_host_size_t max_tasks,iree_task_list_t * out_tail_list)
```

Комментарий исходника

```
Splits |head_list| in half (up to |max_tasks|) and retains the first half
in |head_list| and the second half in |tail_list|.
```

<a id="sym-282298"></a>

## iree_task_poller_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/poller.h, строка 109 · prototype

```
iree_status_t iree_task_poller_initialize(iree_task_executor_t * executor,iree_thread_affinity_t ideal_thread_affinity,iree_task_poller_t * out_poller)
```

Комментарий исходника

```
Initializes |out_poller| with a new poller.
|executor| will be used to submit woken tasks for processing.
```

<a id="sym-282299"></a>

## iree_task_poller_request_exit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/poller.h, строка 118 · prototype

```
void iree_task_poller_request_exit(iree_task_poller_t * poller)
```

Комментарий исходника

```
Requests that the poller wait thread begin exiting (if it hasn't already).
If the wait thread is in a syscall it will be woken as soon as possible.

May be called from any thread. Any active waits will be aborted as possible.
```

<a id="sym-282300"></a>

## iree_task_poller_await_exit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/poller.h, строка 123 · prototype

```
void iree_task_poller_await_exit(iree_task_poller_t * poller)
```

Комментарий исходника

```
Blocks the caller until |poller| has exited.

May be called from any thread.
```

<a id="sym-282301"></a>

## iree_task_poller_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/poller.h, строка 132 · prototype

```
void iree_task_poller_deinitialize(iree_task_poller_t * poller)
```

Комментарий исходника

```
Deinitializes |poller| after the thread has exited.
The poller must be in the IREE_TASK_POLLER_STATE_ZOMBIE state.

Expected shutdown sequence:
- request_exit
- await_exit
- deinitialize
```

<a id="sym-282302"></a>

## iree_task_poller_enqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/poller.h, строка 139 · prototype

```
void iree_task_poller_enqueue(iree_task_poller_t * poller,iree_task_list_t * wait_tasks)
```

Комментарий исходника

```
Enqueues |wait_tasks| on the poller and kicks the wait thread.
The task pointers will be retained by the poller and must remain valid.

May be called from any thread. Waits may begin and complete prior to the
function returning.
```

<a id="sym-282303"></a>

## IREE_TYPED_ATOMIC_SLIST_WRAPPER

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 31 · prototype

```
IREE_TYPED_ATOMIC_SLIST_WRAPPER(iree_atomic_task_allocation,iree_task_allocation_header_t,offsetof (iree_task_allocation_header_t,next))
```

[Одноимённые определения макроса](macros.md#macro-700)

Комментарий исходника

```
An atomic approximately LIFO singly-linked list.
```

<a id="sym-282304"></a>

## iree_task_pool_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 74 · prototype

```
iree_status_t iree_task_pool_initialize(iree_allocator_t allocator,iree_host_size_t task_size,iree_host_size_t initial_capacity,iree_task_pool_t * out_pool)
```

Комментарий исходника

```
Initializes a task pool and optionally performs an initial task allocation.
```

<a id="sym-282305"></a>

## iree_task_pool_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 82 · prototype

```
void iree_task_pool_deinitialize(iree_task_pool_t * pool)
```

Комментарий исходника

```
Deinitializes a task pool and releases all task allocations back to the
allocator specified during initialization. All tasks must have already been
released back to the pool.
```

<a id="sym-282306"></a>

## iree_task_pool_trim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 88 · prototype

```
void iree_task_pool_trim(iree_task_pool_t * pool)
```

Комментарий исходника

```
Attempts to trim unused allocations from the task pool.
Must not be called while any tasks that were acquired from this pool are
still live; callers must synchronize with the executor and ensure they aren't
pushing any more work during the trim operation.
```

<a id="sym-282307"></a>

## iree_task_pool_acquire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 92 · prototype

```
iree_status_t iree_task_pool_acquire(iree_task_pool_t * pool,iree_task_t ** out_task)
```

Комментарий исходника

```
Acquires a task from the task pool. The returned task will have undefined
contents and must be initialized by the caller.
```

<a id="sym-282308"></a>

## iree_task_pool_acquire_many

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 103 · prototype

```
iree_status_t iree_task_pool_acquire_many(iree_task_pool_t * pool,iree_host_size_t count,iree_task_list_t * out_list)
```

Комментарий исходника

```
Acquires a set of tasks from the task pool. The returned tasks will have
undefined contents besides their intrusive next pointers and must be
initialized by the caller.

WARNING: this may cause growth during races if multiple threads are trying to
acquire at the same time. Our usage patterns here are such that this is never
the case, though, as all acquisition from the internal executor pools happens
with the coordination lock held.
```

<a id="sym-282309"></a>

## iree_task_pool_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/pool.h, строка 109 · prototype

```
void iree_task_pool_release(iree_task_pool_t * pool,iree_task_t * task)
```

Комментарий исходника

```
Releases a task to the task pool.
Callers must ensure the task is no longer in use.
```

<a id="sym-282310"></a>

## iree_task_post_batch_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/post_batch.h, строка 46 · prototype

```
void iree_task_post_batch_initialize(iree_task_executor_t * executor,iree_task_worker_t * current_worker,iree_task_post_batch_t * out_post_batch)
```

Реализация для этой записи пока не установлена.

<a id="sym-282311"></a>

## iree_task_post_batch_worker_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/post_batch.h, строка 51 · prototype

```
iree_host_size_t iree_task_post_batch_worker_count(const iree_task_post_batch_t * post_batch)
```

Комментарий исходника

```
Returns the total number of workers that the post batch is targeting.
```

<a id="sym-282312"></a>

## iree_task_post_batch_select_worker

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/post_batch.h, строка 55 · prototype

```
iree_host_size_t iree_task_post_batch_select_worker(iree_task_post_batch_t * post_batch,iree_task_affinity_set_t affinity_set)
```

Комментарий исходника

```
Selects a random worker from the given affinity set.
```

<a id="sym-282313"></a>

## iree_task_post_batch_enqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/post_batch.h, строка 61 · prototype

```
void iree_task_post_batch_enqueue(iree_task_post_batch_t * post_batch,iree_host_size_t worker_index,iree_task_t * task)
```

Комментарий исходника

```
Enqueues a task to the given worker. Note that the pending work lists for
each work is kept in LIFO order so that we can easily concatenate it with the
worker mailbox slist that's in LIFO order.
```

<a id="sym-282314"></a>

## iree_task_post_batch_submit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/post_batch.h, строка 67 · prototype

```
bool iree_task_post_batch_submit(iree_task_post_batch_t * post_batch)
```

Комментарий исходника

```
Submits all pending tasks to their worker mailboxes and resets state.
Returns true if any tasks were posted to workers.
```

<a id="sym-282315"></a>

## iree_task_queue_t::IREE_GUARDED_BY

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 110 · prototype

```
iree_task_list_t list iree_task_queue_t::IREE_GUARDED_BY(mutex)
```

[Одноимённые определения макроса](macros.md#macro-697)

Комментарий исходника

```
FIFO task list.
```

<a id="sym-282316"></a>

## iree_task_queue_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 114 · prototype

```
void iree_task_queue_initialize(iree_task_queue_t * out_queue)
```

Комментарий исходника

```
Initializes a work-stealing task queue in-place.
```

<a id="sym-282317"></a>

## iree_task_queue_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 118 · prototype

```
void iree_task_queue_deinitialize(iree_task_queue_t * queue)
```

Комментарий исходника

```
Deinitializes a task queue and clears all references.
Must not be called while any other worker may be attempting to steal tasks.
```

<a id="sym-282318"></a>

## iree_task_queue_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 122 · prototype

```
bool iree_task_queue_is_empty(iree_task_queue_t * queue)
```

Комментарий исходника

```
Returns true if the queue is empty.
Note that due to races this may return both false-positives and -negatives.
```

<a id="sym-282319"></a>

## iree_task_queue_push_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 130 · prototype

```
void iree_task_queue_push_front(iree_task_queue_t * queue,iree_task_t * task)
```

Комментарий исходника

```
Pushes a task to the front of the queue.
Always prefer the multi-push variants (prepend/append) when adding more than
one task to the queue. This is mostly useful for exceptional cases such as
when a task may yield and need to be reprocessed after the worker resumes.

Must only be called from the owning worker's thread.
```

<a id="sym-282320"></a>

## iree_task_queue_append_from_lifo_list_unsafe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 135 · prototype

```
void iree_task_queue_append_from_lifo_list_unsafe(iree_task_queue_t * queue,iree_task_list_t * list)
```

Комментарий исходника

```
Appends a LIFO |list| of tasks to the queue.

Must only be called from the owning worker's thread.
```

<a id="sym-282321"></a>

## iree_task_queue_flush_from_lifo_slist

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 143 · prototype

```
iree_task_t * iree_task_queue_flush_from_lifo_slist(iree_task_queue_t * queue,iree_atomic_task_slist_t * source_slist)
```

Комментарий исходника

```
Flushes the |source_slist| LIFO mailbox into the task queue in FIFO order.
Returns the first task in the queue upon success; the task may be
pre-existing or from the newly flushed tasks.

Must only be called from the owning worker's thread.
```

<a id="sym-282322"></a>

## iree_task_queue_pop_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 149 · prototype

```
iree_task_t * iree_task_queue_pop_front(iree_task_queue_t * queue)
```

Комментарий исходника

```
Pops a task from the front of the queue if any are available.

Must only be called from the owning worker's thread.
```

<a id="sym-282323"></a>

## iree_task_queue_try_steal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/queue.h, строка 164 · prototype

```
iree_task_t * iree_task_queue_try_steal(iree_task_queue_t * source_queue,iree_task_queue_t * target_queue,iree_host_size_t max_tasks)
```

Комментарий исходника

```
Tries to steal up to |max_tasks| from the back of the queue.

On success, up to |max_tasks| tasks that were at the tail of the
|source_queue| will be moved to the |target_queue| and the first of the
stolen tasks is returned.

On failure, NULL is returned.

This function is allowed to fail spuriously, i.e. even if there are
tasks to steal.

It's expected this is not called from the queue's owning worker, though it's
valid to do so.
```

<a id="sym-282324"></a>

## iree_task_scope_t::IREE_TRACE

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 65 · prototype

```
iree_task_scope_t::IREE_TRACE(uint32_t task_trace_color;)
```

[Одноимённые определения макроса](macros.md#macro-699)

Комментарий исходника

```
Base color used for tasks in this scope.
The color will be modulated based on task type.
```

<a id="sym-282325"></a>

## iree_task_scope_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 92 · prototype

```
void iree_task_scope_initialize(iree_string_view_t name,iree_task_scope_flags_t flags,iree_task_scope_t * out_scope)
```

Комментарий исходника

```
Initializes a caller-allocated scope.
Callers must ensure the scope remains live for as long as there are any
tasks that may reference it.
```

<a id="sym-282326"></a>

## iree_task_scope_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 98 · prototype

```
void iree_task_scope_deinitialize(iree_task_scope_t * scope)
```

Комментарий исходника

```
Deinitializes an task scope.
No tasks may be pending and the scope must be idle.
```

<a id="sym-282327"></a>

## iree_task_scope_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 102 · prototype

```
iree_string_view_t iree_task_scope_name(iree_task_scope_t * scope)
```

Комментарий исходника

```
Returns the name of the scope. Informational only and may be the empty
string.
```

<a id="sym-282328"></a>

## iree_task_scope_consume_statistics

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 107 · prototype

```
iree_task_dispatch_statistics_t iree_task_scope_consume_statistics(iree_task_scope_t * scope)
```

Комментарий исходника

```
Returns and resets the statistics for the scope.
Statistics may experience tearing (non-atomic update across fields) if this
is performed while tasks are in-flight.
```

<a id="sym-282329"></a>

## iree_task_scope_has_failed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 113 · prototype

```
bool iree_task_scope_has_failed(iree_task_scope_t * scope)
```

Комментарий исходника

```
Returns true if the scope has failed.
iree_task_scope_consume_status can be used once to get the full status
describing the failure and subsequent calls will return the status code.
```

<a id="sym-282330"></a>

## iree_task_scope_consume_status

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 117 · prototype

```
iree_status_t iree_task_scope_consume_status(iree_task_scope_t * scope)
```

Комментарий исходника

```
Returns the permanent scope failure status to the caller (transferring
ownership). The scope will remain in a failed state with the status code.
```

<a id="sym-282331"></a>

## iree_task_scope_abort

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 125 · prototype

```
void iree_task_scope_abort(iree_task_scope_t * scope)
```

Комментарий исходника

```
Marks the scope as having been aborted by the user with IREE_STATUS_ABORTED.
All pending tasks will be dropped though in-flight tasks may complete
execution. Callers must use iree_task_scope_wait_idle to ensure the scope
state synchronizes prior to deinitializing. If the scope has already been
aborted or failed with a permanent error then the operation is ignored and
the previous error status is preserved.
```

<a id="sym-282332"></a>

## iree_task_scope_fail

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 132 · prototype

```
void iree_task_scope_fail(iree_task_scope_t * scope,iree_status_t status)
```

Комментарий исходника

```
Marks the scope as having encountered an error while processing a task.
The scope will be moved into a permanent failure state and all pending tasks
will be aborted. In-flight tasks may continue executing prior to
iree_task_scope_wait_idle returning true. If the scope has already been
marked as failing then the status is ignored.
```

<a id="sym-282333"></a>

## iree_task_scope_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 140 · prototype

```
void iree_task_scope_begin(iree_task_scope_t * scope)
```

Комментарий исходника

```
Notifies the scope that a new execution task assigned to the scope has begun.
The scope is considered active until it is notified execution has completed
with iree_task_scope_end.

Memory ordering: this does a iree_atomic_ref_count_inc.
That typically means only a 'relaxed' order operation -- no ordering.
```

<a id="sym-282334"></a>

## iree_task_scope_end

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 149 · prototype

```
void iree_task_scope_end(iree_task_scope_t * scope)
```

Комментарий исходника

```
Notifies the scope that a previously begun execution task has completed.

Memory ordering: this does a iree_atomic_ref_count_dec.
That means a guarantee that all writes made before calling
iree_task_scope_end on one thread are visible to any other thread that has
observed the reference count falling to zero (e.g. iree_task_scope_is_idle
returned true).
```

<a id="sym-282335"></a>

## iree_task_scope_is_idle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 160 · prototype

```
bool iree_task_scope_is_idle(iree_task_scope_t * scope)
```

Комментарий исходника

```
Returns true if the scope has no pending or in-flight tasks.

Memory ordering: this does iree_atomic_ref_count_load.
That means a guarantee that subsequent memory read accesses can't be
reordered before a call to iree_task_scope_is_idle, and that when
iree_task_scope_is_idle returns true as a result of another thread
having just called iree_task_scope_end, all memory writes made on that thread
before calling iree_task_scope_end are visible on this thread after
iree_task_scope_is_idle has returned.
```

<a id="sym-282336"></a>

## iree_task_scope_wait_idle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/scope.h, строка 168 · prototype

```
iree_status_t iree_task_scope_wait_idle(iree_task_scope_t * scope,iree_time_t deadline_ns)
```

Комментарий исходника

```
Waits for the scope to become idle indicating that all pending and in-flight
tasks have completed. If the scope is aborted or marked for permanent failure
then the wait will only return after it is guaranteed no more tasks will ever
be issued by the task system.

Memory ordering: see iree_task_scope_is_idle.
```

<a id="sym-282337"></a>

## iree_task_submission_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 65 · prototype

```
void iree_task_submission_initialize(iree_task_submission_t * out_submission)
```

Комментарий исходника

```
Initializes a task submission.
```

<a id="sym-282338"></a>

## iree_task_submission_initialize_from_lifo_slist

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 70 · prototype

```
void iree_task_submission_initialize_from_lifo_slist(iree_atomic_task_slist_t * ready_slist,iree_task_submission_t * out_submission)
```

Комментарий исходника

```
Flushes the given |ready_slist| and initializes the submission with all tasks
to the submission in LIFO order. All tasks in |ready_slist| are assumed to be
ready for execution immediately.
```

<a id="sym-282339"></a>

## iree_task_submission_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 75 · prototype

```
void iree_task_submission_reset(iree_task_submission_t * submission)
```

Комментарий исходника

```
Resets the submission by dropping the list references.
```

<a id="sym-282340"></a>

## iree_task_submission_discard

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 80 · prototype

```
void iree_task_submission_discard(iree_task_submission_t * submission)
```

Комментарий исходника

```
Discards all pending tasks in the submission. This is only safe to call if
the submission has not yet been submitted to a queue for execution and should
be used for failure cleanup during submission construction.
```

<a id="sym-282341"></a>

## iree_task_submission_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 83 · prototype

```
bool iree_task_submission_is_empty(iree_task_submission_t * submission)
```

Комментарий исходника

```
Returns true if the submission has no tasks.
```

<a id="sym-282342"></a>

## iree_task_submission_enqueue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 90 · prototype

```
void iree_task_submission_enqueue(iree_task_submission_t * submission,iree_task_t * task)
```

Комментарий исходника

```
Enqueues |task| to the pending |submission|.
The task will be checked to see whether it is immediately ready to execute
and placed in an appropriate list; all dependencies must be declared prior to
calling this method. After returning new tasks that depend on this task may
still be defined. The submission takes ownership of the |task|.
```

<a id="sym-282343"></a>

## iree_task_submission_enqueue_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/submission.h, строка 96 · prototype

```
void iree_task_submission_enqueue_list(iree_task_submission_t * submission,iree_task_list_t * list)
```

Комментарий исходника

```
Enqueues all tasks in |list| to the pending |submission|.
Ownership of the tasks transfers to the submission and the |list| will be
reset upon return. Ready tasks may execute in any order.
```

<a id="sym-282344"></a>

## iree_alignas

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 137 · function

```
meta:struct iree_alignas(iree_max_align_t)
```

Границы Ctags · строки 137–182

```
141 Объявляет — iree_task_t* next_task;
146 Объявляет — iree_task_scope_t* scope;
151 Объявляет — iree_task_cleanup_fn_t cleanup_fn;
156 Объявляет — iree_task_t* completion_task;
164 Объявляет — iree_task_affinity_set_t affinity_set;
169 Объявляет — iree_atomic_int32_t pending_dependency_count;
175 Объявляет — iree_task_pool_t* pool;
178 Объявляет — iree_task_type_t type;
181 Объявляет — iree_task_flags_t flags;
```

<a id="sym-282345"></a>

## offsetof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 183 · prototype

```
static_assert (==0,"next_task intrusive pointer must be at offset 0") offsetof(iree_task_t,next_task)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-282346"></a>

## iree_task_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 194 · prototype

```
void iree_task_initialize(iree_task_type_t type,iree_task_scope_t * scope,iree_task_t * out_task)
```

Комментарий исходника

```
Initializes a task header with the given type.
Must be called on all tasks to ensure proper dependency tracking and list
state prior to enqueuing. Only the task header structure is initialized and
any additional data as part of the wrapping task type must be initialized by
the caller.
```

<a id="sym-282347"></a>

## iree_task_set_cleanup_fn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 201 · prototype

```
void iree_task_set_cleanup_fn(iree_task_t * task,iree_task_cleanup_fn_t cleanup_fn)
```

Комментарий исходника

```
Sets the optional function called when the task completes (whether successful
or not). The cleanup function will receive a status indicating whether the
cleanup is from expected execution as the task retires (IREE_STATUS_OK)
or because it was aborted (IREE_STATUS_ABORTED).
```

<a id="sym-282348"></a>

## iree_task_set_completion_task

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 207 · prototype

```
void iree_task_set_completion_task(iree_task_t * task,iree_task_t * completion_task)
```

Комментарий исходника

```
Sets up a dependency edge from |task| to |completion_task| such that when
|task| completes |completion_task| will be notified and have its
pending_dependency_count decremented.
```

<a id="sym-282349"></a>

## iree_task_is_ready

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 216 · prototype

```
bool iree_task_is_ready(iree_task_t * task)
```

Комментарий исходника

```
Returns true if the |task| is ready to execute immediately.
Though this is safe to call from any thread the test may have false-negatives
(ready tasks are not returned as ready) due to cross-thread synchronization
latency. Note that tasks may yield themselves during execution and switch
from ready to waiting (such as when an indirect dispatch needs to wait for
all tiles to complete).
```

<a id="sym-282350"></a>

## iree_task_discard

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 221 · prototype

```
void iree_task_discard(iree_task_t * task,iree_task_list_t * discard_worklist)
```

Комментарий исходника

```
Discards the task and any dependent tasks.
Any dependent tasks that need to be discarded will be added to
|discard_worklist| for the caller to continue discarding.
```

<a id="sym-282351"></a>

## iree_task_nop_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 238 · prototype

```
void iree_task_nop_initialize(iree_task_scope_t * scope,iree_task_nop_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282352"></a>

## iree_task_make_call_closure

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 266 · function

```
iree_task_call_closure_t iree_task_make_call_closure(iree_task_call_closure_fn_t fn,void * user_context)
```

AST · строки 266–270

```
268 Объявляет — iree_task_call_closure_t closure = {fn, user_context};
269 Возвращает closure
```

<a id="sym-282353"></a>

## iree_task_call_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 295 · prototype

```
void iree_task_call_initialize(iree_task_scope_t * scope,iree_task_call_closure_t closure,iree_task_call_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282354"></a>

## iree_task_barrier_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 339 · prototype

```
void iree_task_barrier_initialize(iree_task_scope_t * scope,iree_host_size_t dependent_task_count,iree_task_t * const * dependent_tasks,iree_task_barrier_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282355"></a>

## iree_task_barrier_initialize_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 344 · prototype

```
void iree_task_barrier_initialize_empty(iree_task_scope_t * scope,iree_task_barrier_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282356"></a>

## iree_task_barrier_set_dependent_tasks

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 347 · prototype

```
void iree_task_barrier_set_dependent_tasks(iree_task_barrier_t * task,iree_host_size_t dependent_task_count,iree_task_t * const * dependent_tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-282357"></a>

## iree_task_fence_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 377 · prototype

```
void iree_task_fence_initialize(iree_task_scope_t * scope,iree_wait_primitive_t signal_handle,iree_task_fence_t * out_task)
```

Комментарий исходника

```
Initializes a fence in |out_task| that demarcates activity in a |scope|.
An optional unowned |signal_handle| can be provided that will be signaled
with iree_event_set when the fence is reached.
```

<a id="sym-282358"></a>

## iree_task_wait_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 457 · prototype

```
void iree_task_wait_initialize(iree_task_scope_t * scope,iree_wait_source_t wait_source,iree_time_t deadline_ns,iree_task_wait_t * out_task)
```

Комментарий исходника

```
Initializes |out_task| as a wait task on |wait_source|.
The wait will fail with IREE_STATUS_DEADLINE_EXCEEDED if |deadline_ns| is
exceeded prior to the wait resolving. If the wait fails (system error, etc)
the failure will be propagated to the |scope|.
```

<a id="sym-282359"></a>

## iree_task_wait_initialize_delay

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 465 · prototype

```
void iree_task_wait_initialize_delay(iree_task_scope_t * scope,iree_time_t deadline_ns,iree_task_wait_t * out_task)
```

Комментарий исходника

```
Initializes |out_task| as a delay until the given |deadline_ns| is reached or
exceeded. The completion task will be issued instead of failing with an
IREE_STATUS_DEADLINE_EXCEEDED.
```

<a id="sym-282360"></a>

## iree_task_wait_set_wait_any

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 473 · prototype

```
void iree_task_wait_set_wait_any(iree_task_wait_t * task,iree_atomic_int32_t * cancellation_flag)
```

Комментарий исходника

```
Sets the wait |task| to a cooperative wait-any mode by marking the
IREE_TASK_FLAG_WAIT_ANY bit and storing the |cancellation_flag|.
The cancellation flag must be kept live until after the wait task has
retired.
```

<a id="sym-282361"></a>

## iree_task_dispatch_statistics_merge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 503 · prototype

```
void iree_task_dispatch_statistics_merge(const iree_task_dispatch_statistics_t * source,iree_task_dispatch_statistics_t * target)
```

Комментарий исходника

```
Merges statistics from |source| to |target| atomically per-field.
As each field is updated independently and in a relaxed memory order it's
possible for statistics consumers to see a tear.
```

<a id="sym-282362"></a>

## iree_task_make_dispatch_closure

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 576 · function

```
iree_task_dispatch_closure_t iree_task_make_dispatch_closure(iree_task_dispatch_closure_fn_t fn,void * user_context)
```

AST · строки 576–580

```
578 Объявляет — iree_task_dispatch_closure_t closure = {fn, user_context};
579 Возвращает closure
```

<a id="sym-282363"></a>

## iree_task_dispatch_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 659 · prototype

```
void iree_task_dispatch_initialize(iree_task_scope_t * scope,iree_task_dispatch_closure_t closure,const uint32_t workgroup_size[3],const uint32_t workgroup_count[3],iree_task_dispatch_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282364"></a>

## iree_task_dispatch_initialize_indirect

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 665 · prototype

```
void iree_task_dispatch_initialize_indirect(iree_task_scope_t * scope,iree_task_dispatch_closure_t closure,const uint32_t workgroup_size[3],const uint32_t * workgroup_count_ptr,iree_task_dispatch_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282365"></a>

## iree_task_dispatch_shard_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task.h, строка 682 · prototype

```
void iree_task_dispatch_shard_initialize(iree_task_dispatch_t * dispatch_task,iree_task_dispatch_shard_t * out_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-282366"></a>

## iree_task_nop_retire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 27 · prototype

```
void iree_task_nop_retire(iree_task_nop_t * task,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Retires a no-op task.
No-op tasks don't *do* anything but must still be handled like any other
task in the system so dependent tasks are properly scheduled.
```

<a id="sym-282367"></a>

## iree_task_call_execute

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 39 · prototype

```
void iree_task_call_execute(iree_task_call_t * task,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Executes and retires a user call.
May block the caller for an indeterminate amount of time and should only be
called from threads owned by or donated to the executor.

Errors are propagated to the parent scope.
```

<a id="sym-282368"></a>

## iree_task_barrier_retire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 50 · prototype

```
void iree_task_barrier_retire(iree_task_barrier_t * task,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Retires a barrier task by notifying all dependent tasks.
May add zero or more tasks to the |pending_submission| if they are ready.

Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282369"></a>

## iree_task_fence_retire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 60 · prototype

```
void iree_task_fence_retire(iree_task_fence_t * task,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Retires a fence task by updating the scope state.

Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282370"></a>

## iree_task_wait_check_condition

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 70 · prototype

```
bool iree_task_wait_check_condition(iree_task_wait_t * task)
```

Комментарий исходника

```
Returns true if the user-specified condition on the task is true.

Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282371"></a>

## iree_task_wait_retire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 75 · prototype

```
void iree_task_wait_retire(iree_task_wait_t * task,iree_task_submission_t * pending_submission,iree_status_t status)
```

Комментарий исходника

```
Retires a wait when it has completed waiting (successfully or not).

Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282372"></a>

## iree_task_dispatch_issue

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 90 · prototype

```
void iree_task_dispatch_issue(iree_task_dispatch_t * dispatch_task,iree_task_pool_t * shard_task_pool,iree_task_submission_t * pending_submission,iree_task_post_batch_t * post_batch)
```

Комментарий исходника

```
Schedules a dispatch by forking out to zero or more shards that will be
executed on workers. The shards are allocated from an executor-owned pool
and are generally not user-visible - they'll just see their dispatch begin
execution prior to the shards and end execution after the last shard
finishes.

Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282373"></a>

## iree_task_dispatch_retire

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 98 · prototype

```
void iree_task_dispatch_retire(iree_task_dispatch_t * dispatch_task,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Retires a dispatch when all issued shards have completed executing.

Only called during coordination and expects the coordinator lock to be held.
```

<a id="sym-282374"></a>

## iree_task_dispatch_shard_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 107 · prototype

```
iree_task_dispatch_shard_t * iree_task_dispatch_shard_allocate(iree_task_dispatch_t * dispatch_task,iree_task_pool_t * shard_task_pool)
```

Комментарий исходника

```
Allocates a dispatch shard task from the shared executor task pool.
The shard will be released back to the pool when it has completed execution.
```

<a id="sym-282375"></a>

## iree_task_dispatch_shard_execute

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/task_impl.h, строка 123 · prototype

```
void iree_task_dispatch_shard_execute(iree_task_dispatch_shard_t * task,iree_cpu_processor_id_t processor_id,uint32_t worker_id,iree_byte_span_t worker_local_memory,iree_task_submission_t * pending_submission)
```

Комментарий исходника

```
Executes and retires a dispatch shard task.
May block the caller for an indeterminate amount of time and should only be
called from threads owned by or donated to the executor.

|processor_id| is a guess as to which logical processor the shard is
executing on. It may be out of date or 0 if the processor could not be
queried.

|worker_local_memory| is a block of memory exclusively available to the shard
during execution. Contents are undefined both before and after execution.

Errors are propagated to the parent scope and the dispatch will fail once
all shards have completed.
```

<a id="sym-282376"></a>

## TaskTest::SetUp

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/task_test.h, строка 24 · function

```
void TaskTest::SetUp()
```

AST · строки 24–36

```
25 Объявляет — iree_task_executor_options_t options;
26 Записывает в options.worker_local_memory_size значение 64 * 1024
27 Вызывает iree_task_executor_options_initialize(&options)
28 Объявляет — iree_task_topology_t topology;
29 Вызывает iree_task_topology_initialize_from_group_count(8, &topology)
30 Вызывает IREE_ASSERT_OK(iree_task_executor_create( options, &topology, iree_allocator_system(), &executor_))
32 Вызывает iree_task_topology_deinitialize(&topology)
34 Вызывает iree_task_scope_initialize(iree_make_cstring_view("scope"), IREE_TASK_SCOPE_FLAG_NONE, &scope_)
```

<a id="sym-282377"></a>

## TaskTest::TearDown

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/task_test.h, строка 38 · function

```
void TaskTest::TearDown()
```

AST · строки 38–42

```
39 Вызывает iree_task_scope_deinitialize(&scope_)
41 Вызывает iree_task_executor_release(executor_)
```

<a id="sym-282378"></a>

## TaskTest::SubmitTasksAndWaitIdle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/task_test.h, строка 46 · function

```
iree_status_t TaskTest::SubmitTasksAndWaitIdle(iree_task_t * head_task,iree_task_t * tail_task)
```

AST · строки 46–59

```
48 Объявляет — iree_task_fence_t* fence = NULL;
49 Вызывает IREE_RETURN_IF_ERROR( iree_task_executor_acquire_fence(executor_, &scope_, &fence))
51 Вызывает iree_task_set_completion_task(tail_task, &fence->header)
53 Объявляет — iree_task_submission_t submission;
54 Вызывает iree_task_submission_initialize(&submission)
55 Вызывает iree_task_submission_enqueue(&submission, head_task)
56 Вызывает iree_task_executor_submit(executor_, &submission)
57 Вызывает iree_task_executor_flush(executor_)
58 Возвращает iree_task_scope_wait_idle(&scope_, IREE_TIME_INFINITE_FUTURE)
```

<a id="sym-282379"></a>

## TaskTest::SubmitAndWaitIdle

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/task_test.h, строка 63 · function

```
iree_status_t TaskTest::SubmitAndWaitIdle(iree_task_submission_t * submission,iree_task_t * tail_task)
```

AST · строки 63–73

```
65 Объявляет — iree_task_fence_t* fence = NULL;
66 Вызывает IREE_RETURN_IF_ERROR( iree_task_executor_acquire_fence(executor_, &scope_, &fence))
68 Вызывает iree_task_set_completion_task(tail_task, &fence->header)
70 Вызывает iree_task_executor_submit(executor_, submission)
71 Вызывает iree_task_executor_flush(executor_)
72 Возвращает iree_task_scope_wait_idle(&scope_, IREE_TIME_INFINITE_FUTURE)
```

<a id="sym-282380"></a>

## AllocateNopPool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 23 · function

```
TaskPoolPtr AllocateNopPool()
```

AST · строки 23–31

```
24 Объявляет — iree_task_pool_t* pool = new iree_task_pool_t();
25 Вызывает IREE_CHECK_OK(iree_task_pool_initialize(iree_allocator_system(), sizeof(iree_task_nop_t), 1024, pool))
27 Возвращает {pool, [](iree_task_pool_t* pool) { iree_task_pool_deinitialize(pool); delete pool; }}
```

<a id="sym-282381"></a>

## AllocateNopPool::__anond7578d630102

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 27 · function

```
AllocateNopPool::__anond7578d630102()
```

Лямбда AST · строки 27–30

```
27 Захват лямбды — []
28 Вызывает iree_task_pool_deinitialize(pool)
29 Операция — delete pool
```

<a id="sym-282382"></a>

## AllocateScope

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 35 · function

```
TaskScopePtr AllocateScope(const char * name)
```

AST · строки 35–43

```
36 Объявляет — iree_task_scope_t* scope = new iree_task_scope_t();
37 Вызывает iree_task_scope_initialize(iree_make_cstring_view(name), IREE_TASK_SCOPE_FLAG_NONE, scope)
39 Возвращает {scope, [](iree_task_scope_t* scope) { iree_task_scope_deinitialize(scope); delete scope; }}
```

<a id="sym-282383"></a>

## AllocateScope::__anond7578d630202

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 39 · function

```
AllocateScope::__anond7578d630202()
```

Лямбда AST · строки 39–42

```
39 Захват лямбды — []
40 Вызывает iree_task_scope_deinitialize(scope)
41 Операция — delete scope
```

<a id="sym-282384"></a>

## AcquireNopTask

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 45 · function

```
iree_task_t * AcquireNopTask(TaskPoolPtr & pool,TaskScopePtr & scope,uint16_t value)
```

AST · строки 45–52

```
47 Объявляет — iree_task_t* task = NULL;
48 Вызывает IREE_CHECK_OK(iree_task_pool_acquire(pool.get(), &task))
49 Вызывает iree_task_initialize(IREE_TASK_TYPE_NOP, scope.get(), task)
50 Записывает в task->flags значение value
51 Возвращает task
```

<a id="sym-282385"></a>

## CheckListOrderFIFO

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 54 · function

```
bool CheckListOrderFIFO(iree_task_list_t * list)
```

AST · строки 54–64

```
55 Объявляет — iree_task_t* p = list->head;
56 Если (!p)
56   Возвращает true
57 Объявляет — uint16_t value = p->flags;
58 Записывает в p значение p->next_task
59 Цикл с условием — while (p)
60   Если (p->flags <= value)
60     Возвращает false
61   Записывает в p значение p->next_task
63 Возвращает true
```

<a id="sym-282386"></a>

## CheckListOrderLIFO

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/testing/test_util.h, строка 66 · function

```
bool CheckListOrderLIFO(iree_task_list_t * list)
```

AST · строки 66–76

```
67 Объявляет — iree_task_t* p = list->head;
68 Если (!p)
68   Возвращает true
69 Объявляет — uint16_t value = p->flags;
70 Записывает в p значение p->next_task
71 Цикл с условием — while (p)
72   Если (p->flags >= value)
72     Возвращает false
73   Записывает в p значение p->next_task
75 Возвращает true
```

<a id="sym-282387"></a>

## iree_task_topology_query_node_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 34 · prototype

```
iree_host_size_t iree_task_topology_query_node_count(void)
```

Комментарий исходника

```
Returns the total number of NUMA nodes in the system or 1 if the query is
not available on the platform.
```

<a id="sym-282388"></a>

## iree_task_topology_query_current_node

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 38 · prototype

```
iree_task_topology_node_id_t iree_task_topology_query_current_node(void)
```

Комментарий исходника

```
Returns the NUMA node ID of the currently executing thread or 0 if the query
is not available on the platform.
```

<a id="sym-282389"></a>

## iree_task_topology_group_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 94 · prototype

```
void iree_task_topology_group_initialize(uint8_t group_index,iree_task_topology_group_t * out_group)
```

Комментарий исходника

```
Initializes |out_group| with a |group_index| derived name.
```

<a id="sym-282390"></a>

## iree_task_topology_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 124 · prototype

```
void iree_task_topology_initialize(iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes an empty task topology.
```

<a id="sym-282391"></a>

## iree_task_topology_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 127 · prototype

```
void iree_task_topology_deinitialize(iree_task_topology_t * topology)
```

Комментарий исходника

```
Deinitializes a topology structure.
```

<a id="sym-282392"></a>

## iree_task_topology_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 130 · prototype

```
iree_status_t iree_task_topology_parse(iree_string_view_t value,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Parses a serialized topology in string form.
```

<a id="sym-282393"></a>

## iree_task_topology_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 135 · prototype

```
bool iree_task_topology_format(const iree_task_topology_t * topology,iree_host_size_t buffer_capacity,char * buffer,iree_host_size_t * out_buffer_length)
```

Комментарий исходника

```
Formats the topology as a string value that can be parsed with
iree_task_topology_parse.
```

<a id="sym-282394"></a>

## iree_task_topology_group_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 140 · prototype

```
iree_host_size_t iree_task_topology_group_capacity(const iree_task_topology_t * topology)
```

Комментарий исходника

```
Returns the group capacity in the topology structure.
```

<a id="sym-282395"></a>

## iree_task_topology_group_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 144 · prototype

```
iree_host_size_t iree_task_topology_group_count(const iree_task_topology_t * topology)
```

Комментарий исходника

```
Returns the total group count defined by the topology.
```

<a id="sym-282396"></a>

## iree_task_topology_get_group

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 148 · prototype

```
const iree_task_topology_group_t * iree_task_topology_get_group(const iree_task_topology_t * topology,iree_host_size_t group_index)
```

Комментарий исходника

```
Returns the group information for the given group index.
```

<a id="sym-282397"></a>

## iree_task_topology_push_group

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 153 · prototype

```
iree_status_t iree_task_topology_push_group(iree_task_topology_t * topology,const iree_task_topology_group_t * group)
```

Комментарий исходника

```
Pushes a new group onto the topology set.
The provided group data will be copied into the topology structure.
```

<a id="sym-282398"></a>

## iree_task_topology_initialize_from_group_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 166 · prototype

```
void iree_task_topology_initialize_from_group_count(iree_host_size_t group_count,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes a topology with the specified number of groups.
0 is a valid value, indicating that only donated threads will be used to
perform work. Groups will have no specific affinity and rely on the OS
scheduler to ensure they are distributed in a meaningful way; this generally
works out as threads created within a process are usually rotated across
preferred processors by default.
```

<a id="sym-282399"></a>

## iree_task_topology_initialize_from_thread_affinities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 172 · prototype

```
iree_status_t iree_task_topology_initialize_from_thread_affinities(iree_host_size_t group_count,const iree_thread_affinity_t * group_affinities,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes a topology with the given groups each assigned a platform thread
affinity. See `iree_thread_affinity_t` for more information about how to
properly initialize the thread affinities for each platform.
```

<a id="sym-282400"></a>

## iree_task_topology_initialize_from_logical_cpu_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 183 · prototype

```
iree_status_t iree_task_topology_initialize_from_logical_cpu_set(iree_host_size_t cpu_count,const uint32_t * cpu_ids,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes a topology with one group for each logical CPU specified.

The logical CPU IDs are in the platform-defined flattened domain of 0 to
the total number of logical processors in the system such as those returned
by `lscpu --extended`/lstopo/the bit index in cpu_set_t. The same ID is used
on the file-based access in e.g. `/sys/devices/system/cpu/cpu<cpu_id>/`.
```

<a id="sym-282401"></a>

## iree_task_topology_initialize_from_logical_cpu_set_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 190 · prototype

```
iree_status_t iree_task_topology_initialize_from_logical_cpu_set_string(iree_string_view_t cpu_id_set,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes a topology with one group for each logical CPU specified in a
comma-delimited list.
See iree_task_topology_initialize_from_logical_cpu_set for more information.
```

<a id="sym-282402"></a>

## iree_task_topology_initialize_from_physical_cores

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/topology.h, строка 234 · prototype

```
iree_status_t iree_task_topology_initialize_from_physical_cores(iree_task_topology_node_id_t node_id,iree_task_topology_performance_level_t performance_level,iree_task_topology_distribution_t distribution,iree_host_size_t max_core_count,iree_task_topology_t * out_topology)
```

Комментарий исходника

```
Initializes a topology with one group for each physical core with the given
NUMA |node_id| (usually package or cluster). Up to |max_core_count| physical
cores will be selected from the node and distributed according to
|distribution| strategy across cache domains.
```

<a id="sym-282403"></a>

## offsetof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 146 · prototype

```
static_assert (+sizeof (iree_atomic_task_slist_t)<iree_hardware_constructive_interference_size,"mailbox_slist must be in the first cache line") offsetof(iree_task_worker_t,mailbox_slist)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-282404"></a>

## offsetof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 150 · prototype

```
static_assert (>=iree_hardware_constructive_interference_size,"local_task_queue must be separated from mailbox_slist by ""at least a cache line") offsetof(iree_task_worker_t,local_task_queue)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-282405"></a>

## iree_task_worker_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 159 · prototype

```
iree_status_t iree_task_worker_initialize(iree_task_executor_t * executor,iree_host_size_t worker_index,const iree_task_topology_group_t * topology_group,iree_host_size_t stack_size,iree_byte_span_t local_memory,iree_prng_splitmix64_state_t * seed_prng,iree_task_worker_t * out_worker)
```

Комментарий исходника

```
Initializes a worker by creating its thread and configuring it for receiving
tasks. Where supported the worker will be created in a suspended state so
that we aren't creating a thundering herd on startup:
https://en.wikipedia.org/wiki/Thundering_herd_problem
```

<a id="sym-282406"></a>

## iree_task_worker_request_exit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 170 · prototype

```
void iree_task_worker_request_exit(iree_task_worker_t * worker)
```

Комментарий исходника

```
Requests that the worker begin exiting (if it hasn't already).
If the worker is actively processing tasks it will wait until it has
completed all it can and is about to go idle prior to exiting.

May be called from any thread (including the worker thread).
```

<a id="sym-282407"></a>

## iree_task_worker_await_exit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 175 · prototype

```
void iree_task_worker_await_exit(iree_task_worker_t * worker)
```

Комментарий исходника

```
Blocks the caller until |worker| has exited.

May be called from any thread.
```

<a id="sym-282408"></a>

## iree_task_worker_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 184 · prototype

```
void iree_task_worker_deinitialize(iree_task_worker_t * worker)
```

Комментарий исходника

```
Deinitializes a worker that has successfully exited.
The worker must be in the IREE_TASK_WORKER_STATE_ZOMBIE state.

Expected shutdown sequence:
- request_exit on all workers
- await_exit on all workers
- deinitialize all workers
```

<a id="sym-282409"></a>

## iree_task_worker_post_tasks

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 190 · prototype

```
void iree_task_worker_post_tasks(iree_task_worker_t * worker,iree_task_list_t * list)
```

Комментарий исходника

```
Posts a FIFO list of tasks to the worker mailbox. The target worker takes
ownership of the tasks and will be woken if it is currently idle.

May be called from any thread (including the worker thread).
```

<a id="sym-282410"></a>

## iree_task_worker_try_steal_task

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/task/worker.h, строка 198 · prototype

```
iree_task_t * iree_task_worker_try_steal_task(iree_task_worker_t * worker,iree_task_queue_t * target_queue,iree_host_size_t max_tasks)
```

Комментарий исходника

```
Tries to steal up to |max_tasks| from the back of the queue.
Returns NULL if no tasks are available and otherwise up to |max_tasks| tasks
that were at the tail of the worker FIFO will be moved to the |target_queue|
and the first of the stolen tasks is returned. While tasks from the FIFO
are preferred this may also steal tasks from the mailbox.
```

<a id="sym-282411"></a>

## iree_benchmark_use_ptr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 27 · prototype

```
void iree_benchmark_use_ptr(char const volatile * x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-0283.md#sym-282412)

<a id="sym-282412"></a>

## iree_optimization_barrier

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 50 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree_optimization_barrier(T && value)
```

AST · строки 50–53

```
51 Вызывает iree_benchmark_use_ptr(&reinterpret_cast<char const volatile&>(value))
52 Вызывает iree_benchmark_clobber()
```

<a id="sym-282413"></a>

## iree_benchmark_get_range

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 137 · prototype

```
int64_t iree_benchmark_get_range(iree_benchmark_state_t * state,iree_host_size_t ordinal)
```

Комментарий исходника

```
Returns a range argument with the given ordinal.
```

<a id="sym-282414"></a>

## iree_benchmark_keep_running

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 146 · prototype

```
bool iree_benchmark_keep_running(iree_benchmark_state_t * state,uint64_t batch_count)
```

Комментарий исходника

```
Returns true while the benchmark should keep running its step loop.

Usage:
while (iree_benchmark_keep_running(state, 1000)) {
// process 1000 elements
}
```

<a id="sym-282415"></a>

## iree_benchmark_skip

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 152 · prototype

```
void iree_benchmark_skip(iree_benchmark_state_t * state,const char * message)
```

Комментарий исходника

```
Reports that the currently executing benchmark cannot be run.
Callers should return after calling as further benchmark-related calls may
fail.
```

<a id="sym-282416"></a>

## iree_benchmark_pause_timing

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 159 · prototype

```
void iree_benchmark_pause_timing(iree_benchmark_state_t * state)
```

Комментарий исходника

```
Suspends the benchmark timer until iree_benchmark_resume_timing is called.
This can be used to guard per-step code that is required to initialize the
work but not something that needs to be accounted for in the benchmark
timing. Introduces non-trivial overhead: only use this ~once per step when
then going on to perform large amounts of batch work in the step.
```

<a id="sym-282417"></a>

## iree_benchmark_resume_timing

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 162 · prototype

```
void iree_benchmark_resume_timing(iree_benchmark_state_t * state)
```

Комментарий исходника

```
Resumes the benchmark timer after a prior iree_benchmark_suspend_timing.
```

<a id="sym-282418"></a>

## iree_benchmark_set_label

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 166 · prototype

```
void iree_benchmark_set_label(iree_benchmark_state_t * state,const char * label)
```

Комментарий исходника

```
Sets a label string that will be displayed alongside the report line from the
currently executing benchmark.
```

<a id="sym-282419"></a>

## iree_benchmark_set_bytes_processed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 171 · prototype

```
void iree_benchmark_set_bytes_processed(iree_benchmark_state_t * state,int64_t bytes)
```

Комментарий исходника

```
Adds a 'bytes/s' label with the given value.

REQUIRES: must only be called outside of the benchmark step loop.
```

<a id="sym-282420"></a>

## iree_benchmark_set_items_processed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 177 · prototype

```
void iree_benchmark_set_items_processed(iree_benchmark_state_t * state,int64_t items)
```

Комментарий исходника

```
Adds an `items/s` label with the given value.

REQUIRES: must only be called outside of the benchmark step loop.
```

<a id="sym-282421"></a>

## iree_benchmark_register

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 230 · prototype

```
const iree_benchmark_def_t * iree_benchmark_register(iree_string_view_t name,const iree_benchmark_def_t * benchmark_def)
```

Комментарий исходника

```
Registers a benchmark with the given definition.
```

<a id="sym-282422"></a>

## iree_make_function_benchmark

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 250 · prototype

```
iree_benchmark_def_t * iree_make_function_benchmark(iree_benchmark_fn_t fn)
```

Комментарий исходника

```
Allocates a benchmark definition for the given function and returns it.
The returned pointer is safe to store in a static variable.
TODO(benvanik): allow optionally passing flags with variadic macros.
```

<a id="sym-282423"></a>

## iree_benchmark_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 278 · prototype

```
void iree_benchmark_initialize(int * argc,char ** argv)
```

Комментарий исходника

```
Initializes the benchmark framework.
Must be called before any other iree_benchmark_* functions.
```

<a id="sym-282424"></a>

## iree_benchmark_run_specified

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/benchmark.h, строка 283 · prototype

```
void iree_benchmark_run_specified(void)
```

Комментарий исходника

```
Runs all registered benchmarks specified by the command line flags.
Must be called after iree_benchmark_initialize and zero or more benchmarks
have been registered with iree_benchmark_register.
```

<a id="sym-282425"></a>

## iree_coordinated_test_dispatch_if_child

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 82 · prototype

```
int iree_coordinated_test_dispatch_if_child(int argc,char ** argv,const iree_coordinated_test_config_t * config)
```

Комментарий исходника

```
Checks if --iree_test_role is present in argv, indicating this process is
a child. If so, dispatches to the matching role entry function and returns
its exit code (>= 0). If not a child process, returns -1.

If |config| is NULL, uses the globally registered config (see
iree_coordinated_test_register_config). If no config is available and this
is a child process, aborts.

Strips --iree_test_role and --iree_test_temp_dir from argc/argv before
calling the role entry function.
```

<a id="sym-282426"></a>

## iree_coordinated_test_run

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 92 · prototype

```
int iree_coordinated_test_run(int argc,char ** argv,const iree_coordinated_test_config_t * config)
```

Комментарий исходника

```
Runs as launcher: discovers the self executable path, creates a temp
directory, spawns children in role order (waiting for ready signals as
configured), waits for all children to exit, cleans up, and reports
results.

Returns 0 if all children exit 0, else returns 1.
Call from a gtest TEST body or from main().
```

<a id="sym-282427"></a>

## iree_coordinated_test_main

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 97 · prototype

```
int iree_coordinated_test_main(int argc,char ** argv,const iree_coordinated_test_config_t * config)
```

Комментарий исходника

```
Convenience: dispatch_if_child + run. For standalone binaries that don't
need gtest in the launcher process.
```

<a id="sym-282428"></a>

## iree_coordinated_test_register_config

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 103 · prototype

```
void iree_coordinated_test_register_config(const iree_coordinated_test_config_t * config)
```

Комментарий исходника

```
Registers a config for use by dispatch_if_child when called with
config=NULL. Typically called via IREE_COORDINATED_TEST_REGISTER at file
scope. Only one config may be registered per binary.
```

<a id="sym-282429"></a>

## iree_coordinated_test_argc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 108 · prototype

```
int iree_coordinated_test_argc(void)
```

Комментарий исходника

```
Returns the argc/argv saved by coordinated_test_main.cc for use in TEST
bodies. Only valid when using the coordinated_test_main library.
```

<a id="sym-282430"></a>

## iree_coordinated_test_argv

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 109 · prototype

```
char ** iree_coordinated_test_argv(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282431"></a>

## iree_coordinated_test_signal_ready

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/coordinated_test.h, строка 114 · prototype

```
void iree_coordinated_test_signal_ready(const char * temp_directory)
```

Комментарий исходника

```
Signals to the launcher that this role is ready. Creates a sentinel file
in the temp directory. Must be called exactly once per role that has
signals_ready=true.
```

<a id="sym-282432"></a>

## iree::internal::IsOkAndHoldsMatcher::IsOkAndHoldsMatcher

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 27 · function

```
iree::internal::IsOkAndHoldsMatcher::IsOkAndHoldsMatcher(MatcherT && value_matcher)
```

AST · строки 27–28

```
28 Инициализирует — : value_matcher_(::testing::SafeMatcherCast<const T&>(value_matcher))
28 Пустое тело функции.
```

<a id="sym-282433"></a>

## iree::internal::IsOkAndHoldsMatcher::DescribeTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 31 · function

```
void iree::internal::IsOkAndHoldsMatcher::DescribeTo(std::ostream * os) const
```

AST · строки 31–34

```
32 Операция — *os << "is OK and contains a value that "
33 Вызывает value_matcher_.DescribeTo(os)
```

<a id="sym-282434"></a>

## iree::internal::IsOkAndHoldsMatcher::DescribeNegationTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 37 · function

```
void iree::internal::IsOkAndHoldsMatcher::DescribeNegationTo(std::ostream * os) const
```

AST · строки 37–40

```
38 Операция — *os << "is not OK or contains a value that "
39 Вызывает value_matcher_.DescribeNegationTo(os)
```

<a id="sym-282435"></a>

## iree::internal::IsOkAndHoldsMatcher::MatchAndExplain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 43 · function

```
bool iree::internal::IsOkAndHoldsMatcher::MatchAndExplain(const StatusOr<T> & status_or,::testing::MatchResultListener * listener) const
```

AST · строки 43–60

```
46 Если (!status_or.ok())
47   Операция — *listener << "which is not OK"
48   Возвращает false
51 Объявляет — ::testing::StringMatchResultListener value_listener;
52 Объявляет — bool is_a_match = value_matcher_.MatchAndExplain(status_or.value(), &value_listener);
54 Объявляет — std::string value_explanation = value_listener.str();
55 Если (!value_explanation.empty())
56   Операция — *listener << "which contains a value " << value_explanation
59 Возвращает is_a_match
```

<a id="sym-282436"></a>

## iree::internal::IsOkAndHoldsGenerator::IsOkAndHoldsGenerator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 78 · function

```
iree::internal::IsOkAndHoldsGenerator::IsOkAndHoldsGenerator(ValueMatcherT value_matcher)
```

AST · строки 78–79

```
79 Инициализирует — : value_matcher_(std::move(value_matcher))
79 Пустое тело функции.
```

<a id="sym-282437"></a>

## iree::internal::IsOkAndHoldsGenerator::operator ::testing::Matcher<const StatusOr<T>&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 82 · function

```
iree::internal::IsOkAndHoldsGenerator::operator ::testing::Matcher<const StatusOr<T>&>() const
```

Границы Ctags · строки 82–84

```
83 Возвращает ::testing::MakeMatcher(new IsOkAndHoldsMatcher<T>(value_matcher_))
```

<a id="sym-282438"></a>

## iree::internal::StatusMatcher::StatusMatcher

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 95 · function

```
iree::internal::StatusMatcher::StatusMatcher(Enum code,std::string message)
```

AST · строки 95–96

```
96 Инициализирует — : code_(code), message_(std::move(message))
96 Пустое тело функции.
```

<a id="sym-282439"></a>

## iree::internal::StatusMatcher::DescribeTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 101 · function

```
void iree::internal::StatusMatcher::DescribeTo(std::ostream * os) const
```

AST · строки 101–106

```
102 Операция — *os << "error code " << StatusCodeToString(code_)
103 Если (!message_.empty())
104   Операция — *os << "::'" << message_ << "'"
```

<a id="sym-282440"></a>

## iree::internal::StatusMatcher::MatchAndExplain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 114 · function

```
bool iree::internal::StatusMatcher::MatchAndExplain(Matchee & matchee,::testing::MatchResultListener * listener) const
```

AST · строки 114–128

```
117 Если (GetCode(matchee) != code_)
118   Операция — *listener << "whose error code is " << StatusCodeToString(GetCode(matchee)) << ": " << GetMessage(matchee)
121   Возвращает false
123 Если (!message_.empty() && GetMessage(matchee) != message_)
124   Операция — *listener << "whose error message is '" << GetMessage(matchee) << "'"
125   Возвращает false
127 Возвращает true
```

<a id="sym-282441"></a>

## iree::internal::StatusMatcher::GetCode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 132 · function

```
StatusCode iree::internal::StatusMatcher::GetCode(const T & matchee) const
```

AST · строки 132–134

```
133 Возвращает GetCode(matchee.status())
```

<a id="sym-282442"></a>

## iree::internal::StatusMatcher::GetCode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 136 · function

```
StatusCode iree::internal::StatusMatcher::GetCode(const iree_status_code_t & status_code) const
```

AST · строки 136–138

```
137 Возвращает static_cast<StatusCode>(status_code)
```

<a id="sym-282443"></a>

## iree::internal::StatusMatcher::GetCode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 140 · function

```
StatusCode iree::internal::StatusMatcher::GetCode(const iree_status_t & status) const
```

AST · строки 140–142

```
141 Возвращает static_cast<StatusCode>(iree_status_code(status))
```

<a id="sym-282444"></a>

## iree::internal::StatusMatcher::GetCode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 144 · function

```
StatusCode iree::internal::StatusMatcher::GetCode(const Status & status) const
```

Возвращает результат status.code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает status.code()
```

<a id="sym-282445"></a>

## iree::internal::StatusMatcher::GetMessage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 147 · function

```
std::string iree::internal::StatusMatcher::GetMessage(const T & matchee) const
```

AST · строки 147–149

```
148 Возвращает GetMessage(matchee.status())
```

<a id="sym-282446"></a>

## iree::internal::StatusMatcher::GetMessage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 151 · function

```
std::string iree::internal::StatusMatcher::GetMessage(const iree_status_t & status) const
```

Возвращает результат Status::ToString с аргументами status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает Status::ToString(status)
```

<a id="sym-282447"></a>

## iree::internal::StatusMatcher::GetMessage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 155 · function

```
std::string iree::internal::StatusMatcher::GetMessage(const Status & status) const
```

Возвращает результат status.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает status.ToString()
```

<a id="sym-282448"></a>

## iree::internal::StatusIsMatcherGenerator::StatusIsMatcherGenerator

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 175 · function

```
iree::internal::StatusIsMatcherGenerator::StatusIsMatcherGenerator(Enum code,std::string message)
```

AST · строки 175–176

```
176 Инициализирует — : code_(code), message_(std::move(message))
176 Пустое тело функции.
```

<a id="sym-282449"></a>

## iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const StatusCode&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 178 · function

```
iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const StatusCode&>() const
```

Границы Ctags · строки 178–181

```
179 Возвращает ::testing::MakeMatcher( new internal::StatusMatcher<Enum, const StatusCode&>(code_, message_))
```

<a id="sym-282450"></a>

## iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const iree_status_t&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 183 · function

```
iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const iree_status_t&>() const
```

Границы Ctags · строки 183–187

```
184 Возвращает ::testing::MakeMatcher( new internal::StatusMatcher<Enum, const iree_status_t&>(code_, message_))
```

<a id="sym-282451"></a>

## iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const Status&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 189 · function

```
iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const Status&>() const
```

Границы Ctags · строки 189–192

```
190 Возвращает ::testing::MakeMatcher( new internal::StatusMatcher<Enum, const Status&>(code_, message_))
```

<a id="sym-282452"></a>

## iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const StatusOr<T>&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 195 · function

```
iree::internal::StatusIsMatcherGenerator::operator ::testing::Matcher<const StatusOr<T>&>() const
```

Границы Ctags · строки 195–198

```
196 Возвращает ::testing::MakeMatcher( new internal::StatusMatcher<Enum, const StatusOr<T>&>(code_, message_))
```

<a id="sym-282453"></a>

## iree::internal::IsOkMatcherImpl::IsOkMatcherImpl

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 213 · prototype

```
iree::internal::IsOkMatcherImpl::IsOkMatcherImpl()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-282454"></a>

## iree::internal::IsOkMatcherImpl::DescribeTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 218 · function

```
void iree::internal::IsOkMatcherImpl::DescribeTo(std::ostream * os) const
```

AST · строки 218–218

```
218 Операция — *os << "is OK"
```

<a id="sym-282455"></a>

## iree::internal::IsOkMatcherImpl::DescribeNegationTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 223 · function

```
void iree::internal::IsOkMatcherImpl::DescribeNegationTo(std::ostream * os) const
```

AST · строки 223–225

```
224 Операция — *os << "is not OK"
```

<a id="sym-282456"></a>

## iree::internal::IsOkMatcherImpl::MatchAndExplain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 231 · function

```
bool iree::internal::IsOkMatcherImpl::MatchAndExplain(const T & status_container,::testing::MatchResultListener * listener) const
```

AST · строки 231–239

```
234 Если (!::iree::IsOk(status_container))
235   Операция — *listener << "which is not OK"
236   Возвращает false
238 Возвращает true
```

<a id="sym-282457"></a>

## iree::internal::IsOkMatcherGenerator::operator ::testing::Matcher<const iree_status_t&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 249 · function

```
iree::internal::IsOkMatcherGenerator::operator ::testing::Matcher<const iree_status_t&>() const
```

Границы Ctags · строки 249–252

```
250 Возвращает ::testing::MakeMatcher( new internal::IsOkMatcherImpl<const iree_status_t&>())
```

<a id="sym-282458"></a>

## iree::internal::IsOkMatcherGenerator::operator ::testing::Matcher<const Status&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 254 · function

```
iree::internal::IsOkMatcherGenerator::operator ::testing::Matcher<const Status&>() const
```

Границы Ctags · строки 254–257

```
255 Возвращает ::testing::MakeMatcher( new internal::IsOkMatcherImpl<const Status&>())
```

<a id="sym-282459"></a>

## iree::internal::IsOkMatcherGenerator::operator ::testing::Matcher<const StatusOr<T>&>

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 260 · function

```
iree::internal::IsOkMatcherGenerator::operator ::testing::Matcher<const StatusOr<T>&>() const
```

Границы Ctags · строки 260–263

```
261 Возвращает ::testing::MakeMatcher( new internal::IsOkMatcherImpl<const StatusOr<T>&>())
```

<a id="sym-282460"></a>

## iree::internal::ConsumeForTest

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 268 · function

```
Status iree::internal::ConsumeForTest(iree_status_t & status)
```

AST · строки 268–272

```
269 Объявляет — iree_status_t owned = status;
270 Записывает в status значение iree_status_from_code(iree_status_code(status))
271 Возвращает Status(std::move(owned))
```

<a id="sym-282461"></a>

## iree::internal::ConsumeForTest

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 275 · function

```
Status iree::internal::ConsumeForTest(iree_status_t && status)
```

AST · строки 275–277

```
276 Возвращает Status(std::move(status))
```

<a id="sym-282462"></a>

## iree::internal::ConsumeForTest

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 280 · function

```
Status iree::internal::ConsumeForTest(Status & status)
```

Возвращает результат Status с аргументами status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает Status(status)
```

<a id="sym-282463"></a>

## iree::internal::ConsumeForTest

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 283 · function

```
Status iree::internal::ConsumeForTest(Status && status)
```

AST · строки 283–285

```
284 Возвращает Status(std::move(status))
```

<a id="sym-282464"></a>

## iree::internal::ConsumeForTest

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 288 · function

```
Status iree::internal::ConsumeForTest(const Status & status)
```

AST · строки 288–290

```
289 Возвращает Status(status.code())
```

<a id="sym-282465"></a>

## iree::testing::status::IsOkAndHolds

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 314 · function

```
internal::IsOkAndHoldsGenerator<ValueMatcherT> iree::testing::status::IsOkAndHolds(ValueMatcherT value_matcher)
```

AST · строки 314–317

```
316 Возвращает internal::IsOkAndHoldsGenerator<ValueMatcherT>(value_matcher)
```

<a id="sym-282466"></a>

## iree::testing::status::StatusIs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 322 · function

```
internal::StatusIsMatcherGenerator<Enum> iree::testing::status::StatusIs(Enum code)
```

AST · строки 322–324

```
323 Возвращает internal::StatusIsMatcherGenerator<Enum>(code, "")
```

<a id="sym-282467"></a>

## iree::testing::status::StatusIs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 329 · function

```
internal::StatusIsMatcherGenerator<Enum> iree::testing::status::StatusIs(Enum code,std::string message)
```

AST · строки 329–332

```
331 Возвращает internal::StatusIsMatcherGenerator<Enum>(code, std::move(message))
```

<a id="sym-282468"></a>

## iree::testing::status::IsOk

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 337 · function

```
internal::IsOkMatcherGenerator iree::testing::status::IsOk()
```

Возвращает результат internal::IsOkMatcherGenerator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает internal::IsOkMatcherGenerator()
```

<a id="sym-282469"></a>

## iree::PrintTo

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/testing/status_matchers.h, строка 402 · function

```
void iree::PrintTo(const StatusOr<T> & statusor,std::ostream * os)
```

AST · строки 402–408

```
403 Если (!statusor.ok())
404   Операция — *os << statusor.status().ToString()
405 Иначе
406   Операция — *os << "OK: " << ::testing::PrintToString(statusor.value())
```

<a id="sym-282470"></a>

## iree_tokenizer_byte_level_is_identity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/byte_level_tables.h, строка 211 · function

```
bool iree_tokenizer_byte_level_is_identity(uint32_t codepoint)
```

AST · строки 211–215

```
212 Возвращает (codepoint >= 0x21 && codepoint <= 0x7E) || // Printable ASCII (codepoint >= 0xA1 && codepoint <= 0xAC) || // Latin-1 subset (codepoint >= 0xAE && codepoint <= 0xFF)
```

<a id="sym-282471"></a>

## iree_tokenizer_make_string_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 46 · function

```
iree_tokenizer_string_list_t iree_tokenizer_make_string_list(const iree_string_view_t * values,iree_host_size_t count)
```

AST · строки 46–50

```
48 Объявляет — iree_tokenizer_string_list_t list = {count, values};
49 Возвращает list
```

<a id="sym-282472"></a>

## iree_tokenizer_string_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 53 · function

```
iree_tokenizer_string_list_t iree_tokenizer_string_list_empty(void)
```

AST · строки 53–57

```
55 Объявляет — iree_tokenizer_string_list_t list = {0, NULL};
56 Возвращает list
```

<a id="sym-282473"></a>

## iree_tokenizer_decoder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 156 · prototype

```
void iree_tokenizer_decoder_initialize(iree_tokenizer_decoder_t * decoder,const iree_tokenizer_decoder_vtable_t * vtable,iree_host_size_t state_size,iree_tokenizer_decoder_capability_t capabilities)
```

Комментарий исходника

```
Initializes base decoder fields. Called by concrete implementations
after allocating the decoder struct.
```

<a id="sym-282474"></a>

## iree_tokenizer_decoder_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 162 · prototype

```
void iree_tokenizer_decoder_free(iree_tokenizer_decoder_t * decoder)
```

Комментарий исходника

```
Frees a decoder. Safe to call with NULL.
```

<a id="sym-282475"></a>

## iree_tokenizer_decoder_state_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 165 · function

```
iree_host_size_t iree_tokenizer_decoder_state_size(const iree_tokenizer_decoder_t * decoder)
```

AST · строки 165–168

```
167 Возвращает decoder->state_size
```

<a id="sym-282476"></a>

## iree_tokenizer_decoder_capabilities

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 172 · function

```
iree_tokenizer_decoder_capability_t iree_tokenizer_decoder_capabilities(const iree_tokenizer_decoder_t * decoder)
```

AST · строки 172–174

```
173 Возвращает decoder->capabilities
```

<a id="sym-282477"></a>

## iree_tokenizer_decoder_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 178 · function

```
iree_status_t iree_tokenizer_decoder_state_initialize(const iree_tokenizer_decoder_t * decoder,void * storage,iree_tokenizer_decoder_state_t ** out_state)
```

Возвращает результат decoder->vtable->state_initialize с аргументами decoder, storage, out_state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–182

```
181 Возвращает decoder->vtable->state_initialize(decoder, storage, out_state)
```

<a id="sym-282478"></a>

## iree_tokenizer_decoder_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 185 · function

```
void iree_tokenizer_decoder_state_deinitialize(iree_tokenizer_decoder_state_t * state)
```

AST · строки 185–190

```
187 Если (state && state->decoder)
188   Вызывает state->decoder->vtable->state_deinitialize(state)
```

<a id="sym-282479"></a>

## iree_tokenizer_decoder_state_process

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 212 · function

```
iree_status_t iree_tokenizer_decoder_state_process(iree_tokenizer_decoder_state_t * state,iree_tokenizer_string_list_t token_strings,iree_mutable_string_view_t output,iree_host_size_t * out_strings_consumed,iree_host_size_t * out_bytes_written)
```

Возвращает результат state->decoder->vtable->state_process с аргументами  state, token_strings, output, out_strings_consumed, out_bytes_written. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–219

```
217 Возвращает state->decoder->vtable->state_process( state, token_strings, output, out_strings_consumed, out_bytes_written)
```

<a id="sym-282480"></a>

## iree_tokenizer_decoder_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 224 · function

```
iree_status_t iree_tokenizer_decoder_state_finalize(iree_tokenizer_decoder_state_t * state,iree_mutable_string_view_t output,iree_host_size_t * out_written)
```

Возвращает результат state->decoder->vtable->state_finalize с аргументами state, output, out_written. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–228

```
227 Возвращает state->decoder->vtable->state_finalize(state, output, out_written)
```

<a id="sym-282481"></a>

## iree_tokenizer_decoder_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder.h, строка 232 · function

```
bool iree_tokenizer_decoder_state_has_pending(const iree_tokenizer_decoder_state_t * state)
```

Возвращает результат state->decoder->vtable->state_has_pending с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает state->decoder->vtable->state_has_pending(state)
```

<a id="sym-282482"></a>

## iree_tokenizer_decoder_byte_fallback_parse_byte_token

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/byte_fallback.h, строка 19 · prototype

```
bool iree_tokenizer_decoder_byte_fallback_parse_byte_token(iree_string_view_t token,uint8_t * out_byte)
```

Комментарий исходника

```
Parses a token matching the `<0xHH>` pattern (where HH is a hex byte).
Returns true if the token matches, with the byte value in |out_byte|.
```

<a id="sym-282483"></a>

## iree_tokenizer_decoder_byte_fallback_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/byte_fallback.h, строка 35 · prototype

```
iree_status_t iree_tokenizer_decoder_byte_fallback_allocate(iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a ByteFallback decoder for byte-level tokenizers.

Transforms tokens matching the pattern `<0xHH>` (where HH is a hex byte)
back into raw bytes, validating UTF-8 sequences. Non-matching tokens pass
through unchanged.

Example token sequence: ["Hello", "<0xC3>", "<0xA9>", "!"]
-> "Helloé!" (where é is U+00E9, UTF-8 encoded as C3 A9)

UTF-8 validation:
- Valid sequences (1-4 bytes) are emitted as-is
- Invalid bytes or malformed sequences emit U+FFFD per bad byte
- Incomplete sequences at stream end emit U+FFFD per remaining byte
```

<a id="sym-282484"></a>

## iree_tokenizer_decoder_byte_level_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/byte_level.h, строка 32 · prototype

```
iree_status_t iree_tokenizer_decoder_byte_level_allocate(iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a ByteLevel decoder that reverses GPT-2's byte-to-unicode mapping.

GPT-2/RoBERTa tokenizers encode arbitrary bytes as Unicode codepoints:
- Shifted range (0x100-0x143): Control chars, space, DEL, C1, NBSP, soft
hyphen
- Identity range (0x21-0x7E, 0xA1-0xAC, 0xAE-0xFF): Map to themselves
- Passthrough: Codepoints not in the 256-byte mapping (emoji, CJK, etc.)

The decoder:
1. Maps shifted/identity codepoints to their original byte values
2. Passes through non-mapping codepoints unchanged
3. Validates the resulting bytes as UTF-8 (lossy, invalid -> U+FFFD)

This is a SHRINKING decoder: identity/shifted codepoints (2 bytes UTF-8)
become single bytes, while passthrough stays the same size.
```

<a id="sym-282485"></a>

## iree_tokenizer_decoder_ctc_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/ctc.h, строка 45 · prototype

```
iree_status_t iree_tokenizer_decoder_ctc_allocate(iree_string_view_t pad_token,iree_string_view_t word_delimiter_token,bool cleanup,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a CTC decoder with custom configuration.
|pad_token| is the blank/padding token to remove (e.g., "<pad>", "[PAD]").
|word_delimiter_token| is converted to space when cleanup=true (e.g., "|").
|cleanup| enables wordpiece cleanup rules and word delimiter replacement.
When false, tokens pass through with only dedup and pad removal.
Token strings are copied; the caller need not keep them alive.
Returns IREE_STATUS_INVALID_ARGUMENT if tokens exceed max size.
```

<a id="sym-282486"></a>

## iree::tokenizer::testing::MakeStringList

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 54 · function

```
iree_tokenizer_string_list_t iree::tokenizer::testing::MakeStringList(const std::vector<iree_string_view_t> & views)
```

AST · строки 54–57

```
56 Возвращает iree_tokenizer_make_string_list(views.data(), views.size())
```

<a id="sym-282487"></a>

## iree::tokenizer::testing::ToStringViews

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 61 · function

```
std::vector<iree_string_view_t> iree::tokenizer::testing::ToStringViews(const std::vector<std::string> & strings)
```

AST · строки 61–69

```
63 Объявляет — std::vector<iree_string_view_t> views;
64 Вызывает views.reserve(strings.size())
65 Перебор — for (const auto& s : strings)
66   Вызывает views.push_back(iree_make_string_view(s.data(), s.size()))
68 Возвращает views
```

<a id="sym-282488"></a>

## iree::tokenizer::testing::ProcessAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 74 · prototype

```
std::string iree::tokenizer::testing::ProcessAndFinalize(iree_tokenizer_decoder_t * decoder,const std::vector<std::string> & tokens,bool expect_pending_after_process)
```

Комментарий исходника

```
Processes token strings through decoder and finalizes, returning decoded
string. Verifies has_pending() matches |expect_pending_after_process| after
process() and returns false after finalize().
```

<a id="sym-282489"></a>

## iree::tokenizer::testing::ProcessBatchedAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 79 · prototype

```
std::string iree::tokenizer::testing::ProcessBatchedAndFinalize(iree_tokenizer_decoder_t * decoder,const std::vector<std::string> & tokens,size_t batch_size,bool expect_pending_after_process)
```

Комментарий исходника

```
Same as ProcessAndFinalize but processes tokens in batches of |batch_size|.
```

<a id="sym-282490"></a>

## iree::tokenizer::testing::TestWithAllBatchSizes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 86 · prototype

```
void iree::tokenizer::testing::TestWithAllBatchSizes(iree_tokenizer_decoder_t * decoder,const std::vector<std::string> & tokens,const std::string & expected_output,bool expect_pending_after_process)
```

Комментарий исходника

```
Runs ProcessAndFinalize for all kStandardBatchSizes.
Verifies that all batch sizes produce identical output.
```

<a id="sym-282491"></a>

## iree::tokenizer::testing::TestLimitedOutputCapacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 92 · prototype

```
void iree::tokenizer::testing::TestLimitedOutputCapacity(iree_tokenizer_decoder_t * decoder,const std::vector<std::string> & tokens,const std::string & expected_output)
```

Комментарий исходника

```
Tests output buffer overflow handling with capacity=1.
```

<a id="sym-282492"></a>

## iree::tokenizer::testing::TestZeroCapacityOutput

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/decoder_test_util.h, строка 97 · prototype

```
void iree::tokenizer::testing::TestZeroCapacityOutput(iree_tokenizer_decoder_t * decoder,const std::vector<std::string> & tokens)
```

Комментарий исходника

```
Tests that zero-capacity output produces no output and consumes nothing.
```

<a id="sym-282493"></a>

## iree_tokenizer_decoder_metaspace_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/metaspace.h, строка 32 · prototype

```
iree_status_t iree_tokenizer_decoder_metaspace_allocate(uint32_t replacement_codepoint,iree_tokenizer_decoder_metaspace_prepend_scheme_t prepend_scheme,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a Metaspace decoder.

|replacement_codepoint| is the metaspace character to replace with space.
Use 0 for default (U+2581, LOWER ONE EIGHTH BLOCK).
|prepend_scheme| controls leading metaspace stripping behavior.
```

<a id="sym-282494"></a>

## iree_tokenizer_decoder_passthrough_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/passthrough.h, строка 27 · prototype

```
iree_status_t iree_tokenizer_decoder_passthrough_allocate(iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a passthrough decoder that concatenates token strings unchanged.
For testing vtable dispatch; production uses NULL for no-op.
```

<a id="sym-282495"></a>

## iree_tokenizer_decoder_replace_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/replace.h, строка 25 · prototype

```
iree_status_t iree_tokenizer_decoder_replace_allocate(iree_string_view_t pattern,iree_string_view_t content,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a Replace decoder that substitutes all occurrences of |pattern|
with |content| in decoded token strings.

The pattern must not be empty and must be at least as long as the content
(shrinking only). This enables zero-allocation in-place transformation.
Real HuggingFace configs use patterns like "▁" (3 bytes) -> " " (1 byte).

Returns IREE_STATUS_INVALID_ARGUMENT if pattern is empty or expanding.
```

<a id="sym-282496"></a>

## iree_tokenizer_decoder_sequence_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/sequence.h, строка 35 · prototype

```
iree_status_t iree_tokenizer_decoder_sequence_allocate(iree_tokenizer_decoder_t * const * children,iree_host_size_t child_count,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a Sequence decoder that chains multiple child decoders.

The sequence processes tokens through each child decoder in order:
tokens -> child[0] -> child[1] -> ... -> child[n-1] -> output

All children must have IREE_TOKENIZER_DECODER_FLAG_SHRINKING set, enabling
zero-allocation in-place transformation. The |child_count| must be at most
IREE_TOKENIZER_DECODER_SEQUENCE_MAX_DEPTH.

The sequence takes ownership of child decoders on successful allocation.
Child decoders are freed when the sequence is destroyed. On allocation
failure, the caller retains ownership of children.

Returns IREE_STATUS_INVALID_ARGUMENT if |child_count| exceeds the maximum
depth or any child lacks the SHRINKING flag.
```

<a id="sym-282497"></a>

## iree_tokenizer_decoder_strip_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/strip.h, строка 32 · prototype

```
iree_status_t iree_tokenizer_decoder_strip_allocate(iree_string_view_t content,iree_host_size_t start_count,iree_host_size_t stop_count,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a Strip decoder that removes leading/trailing characters.

Strips up to |start_count| occurrences of |content| from the beginning of
the output, and up to |stop_count| from the end.

Note: |stop_count| > 0 requires buffering which is not yet supported. Pass 0
for streaming-compatible behavior.

Empirical analysis of HuggingFace tokenizers (2024-2026) shows all Strip
decoders use: content=" ", start=1, stop=0 (strip up to 1 leading space).
```

<a id="sym-282498"></a>

## iree_tokenizer_make_decoder_wordpiece_config

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/wordpiece.h, строка 33 · function

```
iree_tokenizer_decoder_wordpiece_config_t iree_tokenizer_make_decoder_wordpiece_config(iree_string_view_t prefix,bool cleanup)
```

AST · строки 33–38

```
35 Объявляет — iree_tokenizer_decoder_wordpiece_config_t config = {/*prefix=*/prefix, /*cleanup=*/cleanup};
37 Возвращает config
```

<a id="sym-282499"></a>

## iree_tokenizer_decoder_wordpiece_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/decoder/wordpiece.h, строка 53 · prototype

```
iree_status_t iree_tokenizer_decoder_wordpiece_allocate(iree_tokenizer_decoder_wordpiece_config_t config,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Allocates a WordPiece decoder for BERT-style tokenizers.

The decoder handles subword tokens:
- Tokens starting with |prefix| (typically "##") have the prefix stripped
and are joined directly to the previous token.
- Other tokens (except the first) have a space prepended.

If |cleanup| is true, applies transformations to fix tokenization artifacts:
- Removes space before punctuation: " ." -> "."
- Fixes contractions: " n't" -> "n't", " 'm" -> "'m", etc.

This decoder can expand output (space prepending adds bytes). Callers
must provide sufficient output buffer capacity.
```

<a id="sym-282500"></a>

## iree_tokenizer_huggingface_added_tokens_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/added_tokens_json.h, строка 104 · prototype

```
void iree_tokenizer_huggingface_added_tokens_free(iree_tokenizer_huggingface_added_tokens_t * tokens)
```

Комментарий исходника

```
Frees the added tokens list and all associated memory.
```

<a id="sym-282501"></a>

## iree_tokenizer_huggingface_added_tokens_get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/added_tokens_json.h, строка 114 · function

```
const iree_tokenizer_huggingface_added_token_t * iree_tokenizer_huggingface_added_tokens_get(const iree_tokenizer_huggingface_added_tokens_t * list,iree_host_size_t index)
```

AST · строки 114–118

```
117 Возвращает &list->tokens[index]
```

<a id="sym-282502"></a>

## iree_tokenizer_huggingface_added_token_content

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/added_tokens_json.h, строка 121 · function

```
iree_string_view_t iree_tokenizer_huggingface_added_token_content(const iree_tokenizer_huggingface_added_tokens_t * list,const iree_tokenizer_huggingface_added_token_t * token)
```

Возвращает результат iree_make_string_view с аргументами list->string_pool + token->content_offset, token->content_length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–126

```
124 Возвращает iree_make_string_view(list->string_pool + token->content_offset, token->content_length)
```

<a id="sym-282503"></a>

## iree_tokenizer_huggingface_parse_added_tokens_json

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/added_tokens_json.h, строка 143 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_added_tokens_json(iree_string_view_t json_root,iree_allocator_t allocator,iree_tokenizer_huggingface_added_tokens_t * out_tokens)
```

Комментарий исходника

```
Parses the added_tokens array from a tokenizer.json root object.

|json_root| is the full tokenizer.json object (must include braces).
|allocator| is used for all allocations; stored for cleanup.
|out_tokens| receives the parsed tokens on success.

If the added_tokens field is absent or null, returns success with count=0.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or invalid field values
```

<a id="sym-282504"></a>

## iree_tokenizer_huggingface_parse_decoder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/decoder_json.h, строка 57 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_decoder(iree_string_view_t decoder_value,iree_allocator_t allocator,iree_tokenizer_decoder_t ** out_decoder)
```

Комментарий исходника

```
Parses a decoder from its JSON value (the object containing "type").

Dispatches to type-specific parsers based on the "type" field. For Sequence
decoders, recursively parses children and compacts out NULL (no-op) children.
A sequence with 0 children after compaction returns NULL, and a sequence
with 1 child returns that child directly (no wrapper).

The "Fuse" decoder type returns NULL (no-op) because our streaming
architecture handles first-token detection via state, not array indexing.

The |decoder_value| is the JSON text of the decoder object itself
(e.g., '{"type":"ByteFallback"}'), not the full tokenizer.json file.
Pass "null" to get a NULL (passthrough) decoder.

Returns:
- IREE_STATUS_OK on success (out_decoder may be NULL for passthrough)
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON
- IREE_STATUS_NOT_FOUND for missing required fields (e.g., CTC tokens)
- IREE_STATUS_UNIMPLEMENTED for unsupported decoder types or Regex Replace
```

<a id="sym-282505"></a>

## iree_tokenizer_huggingface_parse_bpe_model

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/model_json.h, строка 61 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_bpe_model(iree_string_view_t model_json,const iree_tokenizer_huggingface_added_tokens_t * added_tokens,iree_tokenizer_bpe_flags_t extra_flags,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model,iree_tokenizer_vocab_t ** out_vocab)
```

Комментарий исходника

```
Parses a BPE model section from HuggingFace tokenizer.json.

The BPE model contains:
- vocab: Object mapping token strings to IDs
- merges: Array of merge rules (string "a b" or tuple ["a","b"] format)
- Optional flags: byte_fallback, fuse_unk, ignore_merges
- Optional affixes: continuing_subword_prefix, end_of_word_suffix

This function performs two-pass parsing:
1. Parse vocab into builder, build temporary vocab for merge lookup
2. Parse merges using temp vocab for ID resolution, rebuild with merges

Parses a BPE model from |model_json| (the "model" section, not full file),
using |added_tokens| for special token marking. The |extra_flags| are ORed
with flags parsed from the JSON (e.g., BYTE_LEVEL_INPUT from pre_tokenizer).
On success, |out_model| and |out_vocab| receive the parsed model and vocab;
the model references but does not own the vocab, so vocab must outlive it.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON
- IREE_STATUS_NOT_FOUND if merge references unknown token
- IREE_STATUS_OUT_OF_RANGE for token IDs out of valid range
```

<a id="sym-282506"></a>

## iree_tokenizer_huggingface_parse_wordpiece_model

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/model_json.h, строка 89 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_wordpiece_model(iree_string_view_t model_json,const iree_tokenizer_huggingface_added_tokens_t * added_tokens,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model,iree_tokenizer_vocab_t ** out_vocab)
```

Комментарий исходника

```
Parses a WordPiece model section from HuggingFace tokenizer.json.

The WordPiece model contains:
- vocab: Object mapping token strings to IDs
- unk_token: Unknown token text (default "[UNK]")
- continuing_subword_prefix: Prefix for non-initial subwords (default "##")
- max_input_chars_per_word: Max Unicode chars per word (default 100)

Parses a WordPiece model from |model_json| (the "model" section, not the full
file), using |added_tokens| for special token marking. On success,
|out_model| and |out_vocab| receive the parsed model and vocab; the model
references but does not own the vocab, so vocab must outlive it.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or invalid parameters
- IREE_STATUS_NOT_FOUND if unk_token is not in the vocabulary
- IREE_STATUS_OUT_OF_RANGE for token IDs out of valid range
```

<a id="sym-282507"></a>

## iree_tokenizer_huggingface_parse_unigram_model

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/model_json.h, строка 116 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_unigram_model(iree_string_view_t model_json,const iree_tokenizer_huggingface_added_tokens_t * added_tokens,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model,iree_tokenizer_vocab_t ** out_vocab)
```

Комментарий исходника

```
Parses a Unigram (SentencePiece) model section from HuggingFace
tokenizer.json.

The Unigram model contains:
- vocab: Array of [token_string, score] tuples
- unk_id: Index of UNK token in vocab (default -1 for none)
- byte_fallback: Whether to use <0xXX> tokens for unknowns (default true)

Parses a Unigram model from |model_json| (the "model" section, not the full
file), using |added_tokens| for special token marking. On success,
|out_model| and |out_vocab| receive the parsed model and vocab; the model
references but does not own the vocab, so vocab must outlive it.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or invalid vocab entries
- IREE_STATUS_OUT_OF_RANGE for token IDs out of valid range
```

<a id="sym-282508"></a>

## iree_tokenizer_huggingface_parse_model

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/model_json.h, строка 140 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_model(iree_string_view_t model_json,const iree_tokenizer_huggingface_added_tokens_t * added_tokens,iree_tokenizer_huggingface_pre_tokenizer_flags_t pre_tokenizer_flags,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model,iree_tokenizer_vocab_t ** out_vocab)
```

Комментарий исходника

```
Parses the model section from a HuggingFace tokenizer.json, auto-detecting
the model type from the JSON structure (explicit "type" field, or inferred
from presence of "merges" for BPE, "continuing_subword_prefix" for WordPiece,
or "unk_id" for Unigram).

The |model_json| is the model object's JSON text (the value of the "model"
key, not the full file). The |pre_tokenizer_flags| carry format-level
properties discovered during pre_tokenizer parsing (e.g., ByteLevel
presence) that affect model configuration. The |added_tokens| are used for
special token attribute marking.

On success, |out_model| and |out_vocab| receive the parsed model and
vocabulary; the model references but does not own the vocab, so vocab must
outlive the model.
```

<a id="sym-282509"></a>

## iree_tokenizer_huggingface_estimate_vocab_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/model_json.h, строка 157 · prototype

```
iree_host_size_t iree_tokenizer_huggingface_estimate_vocab_capacity(iree_host_size_t json_size)
```

Комментарий исходника

```
Estimates vocab builder capacity from JSON size.

Uses heuristic: json_size / 40 bytes per entry (average token + overhead).
Returns at least 1000 for small files.

This helps avoid reallocation during vocab building for large files.
```

<a id="sym-282510"></a>

## iree_tokenizer_huggingface_parse_normalizer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/normalizer_json.h, строка 50 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_normalizer(iree_string_view_t normalizer_value,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Parses a normalizer from its JSON value (the object containing "type").

Dispatches to type-specific parsers based on the "type" field. For Sequence
normalizers, recursively parses children and compacts out NULL (no-op)
children. A sequence with 0 children after compaction returns NULL, and a
sequence with 1 child returns that child directly (no wrapper).

The |normalizer_value| is the JSON text of the normalizer object itself
(e.g., '{"type":"Lowercase"}'), not the full tokenizer.json file.
Pass "null" to get a NULL (passthrough) normalizer.

Returns:
- IREE_STATUS_OK on success (out_normalizer may be NULL for passthrough)
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON
- IREE_STATUS_UNIMPLEMENTED for unsupported normalizer types
```

<a id="sym-282511"></a>

## iree_tokenizer_huggingface_parse_postprocessor

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/postprocessor_json.h, строка 64 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_postprocessor(iree_string_view_t postprocessor_value,iree_tokenizer_postprocessor_t * out_postprocessor)
```

Комментарий исходника

```
Parses a post-processor from its JSON value (the object containing "type").

Dispatches to type-specific parsers based on the "type" field. Each type is
compiled down to the flat prefix/infix/suffix template representation at
parse time.

For TemplateProcessing: walks single/pair piece arrays, resolves SpecialToken
names via the special_tokens map to get numeric IDs, and extracts type_ids.
Multi-token special tokens are supported (ids array with multiple entries).

For Sequence: recursively parses child processors, extracts trim_offsets from
any ByteLevel child, and compiles the first token-producing child.

The |postprocessor_value| is the JSON text of the post_processor object
itself (e.g.,
'{"type":"BertProcessing","sep":["[SEP]",102],"cls":["[CLS]",101]}'). Pass
"null" to leave the postprocessor at its zero-initialized state (no-op).

The |out_postprocessor| is caller-owned storage that will be initialized on
success. Call iree_tokenizer_postprocessor_deinitialize() when done.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or constraint violations
- IREE_STATUS_UNIMPLEMENTED for unsupported post-processor types
```

<a id="sym-282512"></a>

## iree_tokenizer_huggingface_parse_segmenter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/segmenter_json.h, строка 57 · prototype

```
iree_status_t iree_tokenizer_huggingface_parse_segmenter(iree_string_view_t pre_tokenizer_value,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter,iree_tokenizer_huggingface_pre_tokenizer_flags_t * out_flags)
```

Комментарий исходника

```
Parses a pre_tokenizer from its JSON value (the object containing "type").

Dispatches to type-specific parsers based on the "type" field:
- "ByteLevel": Compiles GPT-2 regex to DFA, creates Split segmenter
(when use_regex=true; otherwise returns NULL for passthrough)
- "Metaspace": Creates Metaspace segmenter with replacement codepoint
- "Split": Compiles regex pattern to DFA, creates Split segmenter
- "Sequence": Chains multiple child pre-tokenizers

The |pre_tokenizer_value| is the JSON text of the pre_tokenizer object
(e.g., '{"type":"Metaspace","replacement":"▁","split":true}').
Pass "null" to get a NULL (passthrough) segmenter.

On success, |out_flags| receives format-level properties discovered during
parsing (e.g., ByteLevel presence). These flags are for the orchestrator to
route to other section parsers; they do not affect the segmenter itself.

Returns:
- IREE_STATUS_OK on success (out_segmenter may be NULL for passthrough)
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or invalid regex
- IREE_STATUS_UNIMPLEMENTED for unsupported pre_tokenizer types
```

<a id="sym-282513"></a>

## iree_tokenizer_from_huggingface_json

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/tokenizer_json.h, строка 68 · prototype

```
iree_status_t iree_tokenizer_from_huggingface_json(iree_string_view_t json,iree_allocator_t allocator,iree_tokenizer_t ** out_tokenizer)
```

Комментарий исходника

```
Creates a tokenizer from HuggingFace tokenizer.json format.

This function auto-detects the tokenizer type by examining model.type in the
JSON. If model.type is absent, it infers the type from the model structure:
- Presence of "merges" array -> BPE
- Presence of "continuing_subword_prefix" -> WordPiece
- Presence of "unk_id" (integer) -> Unigram

Supported model types:
- "BPE" (GPT-2, LLaMA, Qwen, etc.)
- "WordPiece" (BERT, DistilBERT, etc.)
- "Unigram" (SentencePiece-based models like T5, ALBERT)

The returned tokenizer owns all parsed components (normalizer, segmenter,
model, decoder) and is freed via iree_tokenizer_free().

|json| is the full tokenizer.json contents.
|allocator| is used for all allocations; stored for cleanup.
|out_tokenizer| receives the allocated tokenizer on success.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or missing required
fields
- IREE_STATUS_UNIMPLEMENTED for unsupported model/component types
- IREE_STATUS_OUT_OF_RANGE for allocation failures
```

<a id="sym-282514"></a>

## iree_tokenizer_parse_huggingface_json

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/huggingface/tokenizer_json.h, строка 94 · prototype

```
iree_status_t iree_tokenizer_parse_huggingface_json(iree_string_view_t json,iree_tokenizer_builder_t * builder)
```

Комментарий исходника

```
Parses tokenizer.json and populates a builder.

This is the lower-level API that allows callers to inspect or modify the
builder before calling iree_tokenizer_builder_build(). Use this when you
need to customize the tokenizer after parsing.

The builder must be initialized before calling this function. On success,
the builder owns all parsed components. On failure, the builder is left in
a valid but unspecified state (callers should deinitialize it).

|json| is the full tokenizer.json contents.
|builder| is the pre-initialized builder to populate.

Returns:
- IREE_STATUS_OK on success
- IREE_STATUS_INVALID_ARGUMENT for malformed JSON or missing required
fields
- IREE_STATUS_UNIMPLEMENTED for unsupported model/component types
```

<a id="sym-282515"></a>

## iree_tokenizer_tiktoken_config_cl100k_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 88 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_cl100k_base(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282516"></a>

## iree_tokenizer_tiktoken_config_o200k_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 93 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_o200k_base(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282517"></a>

## iree_tokenizer_tiktoken_config_o200k_harmony

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 103 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_o200k_harmony(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282518"></a>

## iree_tokenizer_tiktoken_config_r50k_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 108 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_r50k_base(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282519"></a>

## iree_tokenizer_tiktoken_config_gpt2

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 112 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_gpt2(void)
```

Комментарий исходника

```
Returns the config for gpt2.
Identical to r50k_base — same BPE vocabulary, pattern, and special tokens.
```

<a id="sym-282520"></a>

## iree_tokenizer_tiktoken_config_p50k_base

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 118 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_p50k_base(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282521"></a>

## iree_tokenizer_tiktoken_config_p50k_edit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 124 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_p50k_edit(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-282522"></a>

## iree_tokenizer_tiktoken_config_by_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 138 · prototype

```
const iree_tokenizer_tiktoken_config_t * iree_tokenizer_tiktoken_config_by_name(iree_string_view_t name)
```

Комментарий исходника

```
Looks up a predefined tiktoken config by encoding name.

Supports all 7 standard OpenAI encoding names:
cl100k_base, o200k_base, o200k_harmony, r50k_base, gpt2, p50k_base,
p50k_edit

Returns NULL if the name is not recognized. Callers can construct a custom
iree_tokenizer_tiktoken_config_t for non-standard encodings.
```

<a id="sym-282523"></a>

## iree_tokenizer_from_tiktoken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 163 · prototype

```
iree_status_t iree_tokenizer_from_tiktoken(iree_string_view_t data,const iree_tokenizer_tiktoken_config_t * config,iree_allocator_t allocator,iree_tokenizer_t ** out_tokenizer)
```

Комментарий исходника

```
Creates a tokenizer from a tiktoken file.

Parses the tiktoken data, constructs the BPE vocabulary with merge
reconstruction, compiles the regex pattern, and assembles a complete
tokenizer. The resulting tokenizer is behaviorally equivalent to OpenAI's
tiktoken library for the same encoding.

|data| is the contents of a .tiktoken file.
|config| provides the regex pattern and special tokens for this encoding.
|allocator| is used for all allocations; stored for cleanup.
|out_tokenizer| receives the allocated tokenizer on success.

Returns:
IREE_STATUS_OK on success.
IREE_STATUS_INVALID_ARGUMENT for malformed tiktoken data, invalid base64,
non-contiguous ranks, or empty input.
IREE_STATUS_FAILED_PRECONDITION for regex compilation failure.
IREE_STATUS_OUT_OF_RANGE for allocation failures.
```

<a id="sym-282524"></a>

## iree_tokenizer_parse_tiktoken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/format/tiktoken/tiktoken.h, строка 189 · prototype

```
iree_status_t iree_tokenizer_parse_tiktoken(iree_string_view_t data,const iree_tokenizer_tiktoken_config_t * config,iree_tokenizer_builder_t * builder)
```

Комментарий исходника

```
Parses tiktoken data and populates a builder.

This is the lower-level API that allows callers to inspect or modify the
builder before calling iree_tokenizer_builder_build(). Use this when you
need to customize the tokenizer after parsing.

The builder must be initialized before calling this function. On success,
the builder owns all parsed components. On failure, the builder is left in
a valid but unspecified state (callers should deinitialize it).

|data| is the contents of a .tiktoken file.
|config| provides the regex pattern and special tokens for this encoding.
|builder| is the pre-initialized builder to populate.

Returns:
IREE_STATUS_OK on success.
IREE_STATUS_INVALID_ARGUMENT for malformed tiktoken data.
IREE_STATUS_FAILED_PRECONDITION for regex compilation failure.
```

<a id="sym-282525"></a>

## iree_tokenizer_make_segment_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 63 · function

```
iree_tokenizer_segment_list_t iree_tokenizer_make_segment_list(const iree_tokenizer_segment_t * values,iree_host_size_t count)
```

AST · строки 63–68

```
65 Объявляет — iree_tokenizer_segment_list_t list = {count, values, /*last_is_partial=*/false};
67 Возвращает list
```

<a id="sym-282526"></a>

## iree_tokenizer_segment_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 71 · function

```
iree_tokenizer_segment_list_t iree_tokenizer_segment_list_empty(void)
```

AST · строки 71–75

```
73 Объявляет — iree_tokenizer_segment_list_t list = {0, NULL, /*last_is_partial=*/false};
74 Возвращает list
```

<a id="sym-282527"></a>

## iree_tokenizer_model_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 143 · prototype

```
void iree_tokenizer_model_initialize(iree_tokenizer_model_t * model,const iree_tokenizer_model_vtable_t * vtable,iree_host_size_t state_size,iree_string_view_t type_name)
```

Комментарий исходника

```
Initializes base model fields. Called by concrete implementations
after allocating the model struct. |type_name| must be a static string
(e.g., IREE_SV("BPE")) that outlives the model.
```

<a id="sym-282528"></a>

## iree_tokenizer_model_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 148 · prototype

```
void iree_tokenizer_model_free(iree_tokenizer_model_t * model)
```

Комментарий исходника

```
Frees a model. Safe to call with NULL.
```

<a id="sym-282529"></a>

## iree_tokenizer_model_state_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 151 · function

```
iree_host_size_t iree_tokenizer_model_state_size(const iree_tokenizer_model_t * model)
```

AST · строки 151–154

```
153 Возвращает model->state_size
```

<a id="sym-282530"></a>

## iree_tokenizer_model_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 158 · function

```
iree_status_t iree_tokenizer_model_state_initialize(const iree_tokenizer_model_t * model,void * storage,iree_tokenizer_model_state_t ** out_state)
```

Возвращает результат model->vtable->state_initialize с аргументами model, storage, out_state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–162

```
161 Возвращает model->vtable->state_initialize(model, storage, out_state)
```

<a id="sym-282531"></a>

## iree_tokenizer_model_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 165 · function

```
void iree_tokenizer_model_state_deinitialize(iree_tokenizer_model_state_t * state)
```

AST · строки 165–170

```
167 Если (state && state->model)
168   Вызывает state->model->vtable->state_deinitialize(state)
```

<a id="sym-282532"></a>

## iree_tokenizer_model_state_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 186 · function

```
iree_status_t iree_tokenizer_model_state_encode(iree_tokenizer_model_state_t * state,iree_const_byte_span_t transform_buffer,iree_tokenizer_segment_list_t segments,iree_tokenizer_token_output_t output,iree_host_size_t * out_segments_consumed,iree_host_size_t * out_token_count)
```

Возвращает результат state->model->vtable->state_encode с аргументами state, transform_buffer, segments, output, out_segments_consumed, out_token_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–196

```
193 Возвращает state->model->vtable->state_encode(state, transform_buffer, segments, output, out_segments_consumed, out_token_count)
```

<a id="sym-282533"></a>

## iree_tokenizer_model_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 202 · function

```
iree_status_t iree_tokenizer_model_state_finalize(iree_tokenizer_model_state_t * state,iree_tokenizer_token_output_t output,iree_host_size_t * out_token_count)
```

Возвращает результат state->model->vtable->state_finalize с аргументами state, output, out_token_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–206

```
205 Возвращает state->model->vtable->state_finalize(state, output, out_token_count)
```

<a id="sym-282534"></a>

## iree_tokenizer_model_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 210 · function

```
bool iree_tokenizer_model_state_has_pending(const iree_tokenizer_model_state_t * state)
```

Возвращает результат state->model->vtable->state_has_pending с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает state->model->vtable->state_has_pending(state)
```

<a id="sym-282535"></a>

## iree_tokenizer_model_state_reclaim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 225 · function

```
iree_host_size_t iree_tokenizer_model_state_reclaim(iree_tokenizer_model_state_t * state)
```

Возвращает результат state->model->vtable->state_reclaim с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает state->model->vtable->state_reclaim(state)
```

<a id="sym-282536"></a>

## iree_tokenizer_model_get_token_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model.h, строка 233 · function

```
iree_status_t iree_tokenizer_model_get_token_string(const iree_tokenizer_model_t * model,iree_tokenizer_token_id_t token_id,iree_string_view_t * out_string)
```

Возвращает результат model->vtable->get_token_string с аргументами model, token_id, out_string. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–237

```
236 Возвращает model->vtable->get_token_string(model, token_id, out_string)
```

<a id="sym-282537"></a>

## iree_tokenizer_bpe_model_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe.h, строка 98 · prototype

```
iree_status_t iree_tokenizer_bpe_model_allocate(const iree_tokenizer_vocab_t * vocab,iree_tokenizer_bpe_flags_t flags,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model)
```

Комментарий исходника

```
Allocates a BPE model from a vocabulary.

This builds the merge lookup table needed for efficient encoding.
The model implements the iree_tokenizer_model_vtable_t interface
for streaming segment-to-token conversion.

|vocab| is the vocabulary containing tokens, merge rules, and special IDs.
The model stores a reference but does not take ownership — the caller
must ensure vocab outlives the model.
|flags| controls tokenization behavior (see iree_tokenizer_bpe_flag_bits_t).
|allocator| is used for model allocation.
|out_model| receives the allocated model on success.
```

<a id="sym-282538"></a>

## iree_tokenizer_bpe_model_set_end_of_word_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe.h, строка 110 · prototype

```
iree_status_t iree_tokenizer_bpe_model_set_end_of_word_suffix(iree_tokenizer_model_t * model,iree_string_view_t suffix)
```

Комментарий исходника

```
Sets the end-of-word suffix for BPE encoding.

When set, this suffix is appended to each segment before tokenization.
Used by CLIP-style models where tokens like "a</w>" represent word-final
positions. Maximum suffix length is 16 bytes.

|model| must be a BPE model created by iree_tokenizer_bpe_model_allocate.
|suffix| is the suffix to append (e.g., "</w>"). Pass empty for none.
```

<a id="sym-282539"></a>

## iree_tokenizer_make_bpe_heap_entry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 48 · function

```
iree_tokenizer_bpe_heap_entry_t iree_tokenizer_make_bpe_heap_entry(uint32_t rank,uint32_t left_start_byte)
```

AST · строки 48–52

```
49 Объявляет — iree_tokenizer_bpe_heap_entry_t entry = {/*rank=*/rank, /*left_start_byte=*/left_start_byte};
51 Возвращает entry
```

<a id="sym-282540"></a>

## iree_tokenizer_bpe_heap_entry_less

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 57 · function

```
bool iree_tokenizer_bpe_heap_entry_less(iree_tokenizer_bpe_heap_entry_t a,iree_tokenizer_bpe_heap_entry_t b)
```

AST · строки 57–61

```
59 Если (a.rank != b.rank)
59   Возвращает a.rank < b.rank
60 Возвращает a.left_start_byte < b.left_start_byte
```

<a id="sym-282541"></a>

## iree_tokenizer_bpe_heap_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 87 · prototype

```
void iree_tokenizer_bpe_heap_initialize(iree_tokenizer_bpe_heap_t * heap,iree_tokenizer_bpe_heap_entry_t * storage,iree_host_size_t capacity)
```

Комментарий исходника

```
Initializes a heap with pre-allocated storage.
The storage array must have space for at least |capacity| entries and must
remain valid for the lifetime of the heap.
```

<a id="sym-282542"></a>

## iree_tokenizer_bpe_heap_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 93 · prototype

```
void iree_tokenizer_bpe_heap_reset(iree_tokenizer_bpe_heap_t * heap)
```

Комментарий исходника

```
Resets the heap to empty without deallocating storage.
This is O(1) and simply sets the size to zero.
```

<a id="sym-282543"></a>

## iree_tokenizer_bpe_heap_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 96 · function

```
bool iree_tokenizer_bpe_heap_is_empty(const iree_tokenizer_bpe_heap_t * heap)
```

Результат определяет оператор == для левого операнда heap->size и правого операнда 0.

AST · строки 96–99

```
98 Возвращает heap->size == 0
```

<a id="sym-282544"></a>

## iree_tokenizer_bpe_heap_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 102 · function

```
iree_host_size_t iree_tokenizer_bpe_heap_size(const iree_tokenizer_bpe_heap_t * heap)
```

AST · строки 102–105

```
104 Возвращает heap->size
```

<a id="sym-282545"></a>

## iree_tokenizer_bpe_heap_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 110 · prototype

```
void iree_tokenizer_bpe_heap_push(iree_tokenizer_bpe_heap_t * heap,iree_tokenizer_bpe_heap_entry_t entry)
```

Комментарий исходника

```
Pushes an entry onto the heap.
The entry is inserted and sifted up to maintain heap ordering.
Requires: heap->size < heap->capacity.
```

<a id="sym-282546"></a>

## iree_tokenizer_bpe_heap_peek

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 115 · function

```
iree_tokenizer_bpe_heap_entry_t iree_tokenizer_bpe_heap_peek(const iree_tokenizer_bpe_heap_t * heap)
```

Возвращает результат индексирования heap->entries значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа heap->entries.

AST · строки 115–118

```
117 Возвращает heap->entries[0]
```

<a id="sym-282547"></a>

## iree_tokenizer_bpe_heap_pop

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_heap.h, строка 123 · prototype

```
iree_tokenizer_bpe_heap_entry_t iree_tokenizer_bpe_heap_pop(iree_tokenizer_bpe_heap_t * heap)
```

Комментарий исходника

```
Removes and returns the minimum entry from the heap.
The last entry is moved to the root and sifted down to restore ordering.
Requires: !iree_tokenizer_bpe_heap_is_empty(heap).
```

<a id="sym-282548"></a>

## iree_tokenizer_bpe_backtrack_entry_start_byte

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 69 · function

```
uint32_t iree_tokenizer_bpe_backtrack_entry_start_byte(const iree_tokenizer_bpe_backtrack_entry_t * entry)
```

AST · строки 69–73

```
71 Возвращает entry->start_byte_and_deferred_rank & IREE_TOKENIZER_BPE_BACKTRACK_START_BYTE_MASK
```

<a id="sym-282549"></a>

## iree_tokenizer_bpe_backtrack_entry_deferred_rank

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 75 · function

```
uint32_t iree_tokenizer_bpe_backtrack_entry_deferred_rank(const iree_tokenizer_bpe_backtrack_entry_t * entry)
```

AST · строки 75–79

```
77 Возвращает entry->start_byte_and_deferred_rank >> IREE_TOKENIZER_BPE_BACKTRACK_START_BYTE_BITS
```

<a id="sym-282550"></a>

## iree_tokenizer_bpe_backtrack_entry_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 81 · function

```
void iree_tokenizer_bpe_backtrack_entry_set(iree_tokenizer_bpe_backtrack_entry_t * entry,int32_t token_id,uint32_t start_byte,uint32_t deferred_rank)
```

AST · строки 81–92

```
84 Записывает в entry->token_id значение token_id
86 Если (deferred_rank > IREE_TOKENIZER_BPE_BACKTRACK_DEFERRED_RANK_MAX)
87   Записывает в deferred_rank значение IREE_TOKENIZER_BPE_BACKTRACK_DEFERRED_RANK_MAX
89 Записывает в entry->start_byte_and_deferred_rank значение (start_byte & IREE_TOKENIZER_BPE_BACKTRACK_START_BYTE_MASK) | (deferred_rank << IREE_TOKENIZER_BPE_BACKTRACK_START_BYTE_BITS)
```

<a id="sym-282551"></a>

## iree_tokenizer_bpe_pair_cache_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 336 · function

```
uint32_t iree_tokenizer_bpe_pair_cache_index(uint32_t token1,uint32_t token2,uint32_t capacity_mask)
```

AST · строки 336–339

```
338 Возвращает ((token1 * 0x9E3779B9u) ^ token2) & capacity_mask
```

<a id="sym-282552"></a>

## iree_tokenizer_bpe_cache_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 390 · function

```
uint32_t iree_tokenizer_bpe_cache_hash(const uint8_t * data,iree_host_size_t length)
```

AST · строки 390–416

```
392 Объявляет — uint64_t accumulator = length;
393 Объявляет — iree_host_size_t offset = 0;
395 Цикл с условием — while (offset + 8 <= length)
396   Объявляет — uint64_t word;
397   Вызывает memcpy(&word, data + offset, 8)
398   Обновляет accumulator операцией ^= с word
399   Обновляет accumulator операцией *= с 0x9E3779B97F4A7C15ULL
400   Обновляет offset операцией += с 8
403 Если (offset < length)
404   Объявляет — uint64_t tail = 0;
405   Вызывает memcpy(&tail, data + offset, length - offset)
406   Обновляет accumulator операцией ^= с tail
409 Обновляет accumulator операцией ^= с accumulator >> 33
410 Обновляет accumulator операцией *= с 0xff51afd7ed558ccdULL
411 Обновляет accumulator операцией ^= с accumulator >> 33
412 Обновляет accumulator операцией *= с 0xc4ceb9fe1a85ec53ULL
413 Обновляет accumulator операцией ^= с accumulator >> 33
414 Объявляет — uint32_t result = (uint32_t)accumulator;
415 Возвращает result ? result : 1
```

<a id="sym-282553"></a>

## iree_tokenizer_bpe_state_window

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 452 · function

```
iree_tokenizer_bpe_window_token_t * iree_tokenizer_bpe_state_window(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

AST · строки 452–456

```
454 Возвращает (iree_tokenizer_bpe_window_token_t*)((uint8_t*)state + model->window_offset)
```

<a id="sym-282554"></a>

## iree_tokenizer_bpe_state_heap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 458 · function

```
iree_tokenizer_bpe_heap_entry_t * iree_tokenizer_bpe_state_heap(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

AST · строки 458–463

```
461 Возвращает (iree_tokenizer_bpe_heap_entry_t*)((uint8_t*)state + model->heap_offset)
```

<a id="sym-282555"></a>

## iree_tokenizer_bpe_state_backtrack_stack

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 466 · function

```
iree_tokenizer_bpe_backtrack_entry_t * iree_tokenizer_bpe_state_backtrack_stack(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

AST · строки 466–471

```
469 Возвращает (iree_tokenizer_bpe_backtrack_entry_t*)((uint8_t*)state + model->backtrack_stack_offset)
```

<a id="sym-282556"></a>

## iree_tokenizer_bpe_state_backtrack_bitfield

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 473 · function

```
uint64_t * iree_tokenizer_bpe_state_backtrack_bitfield(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

AST · строки 473–477

```
476 Возвращает (uint64_t*)((uint8_t*)state + model->backtrack_bitfield_offset)
```

<a id="sym-282557"></a>

## iree_tokenizer_bpe_state_cache

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 479 · function

```
iree_tokenizer_bpe_cache_entry_t * iree_tokenizer_bpe_state_cache(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

AST · строки 479–484

```
482 Возвращает (iree_tokenizer_bpe_cache_entry_t*)((uint8_t*)state + model->cache_offset)
```

<a id="sym-282558"></a>

## iree_tokenizer_bpe_state_pair_cache

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 487 · function

```
iree_tokenizer_bpe_pair_cache_entry_t * iree_tokenizer_bpe_state_pair_cache(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

AST · строки 487–491

```
489 Возвращает (iree_tokenizer_bpe_pair_cache_entry_t*)((uint8_t*)state + model->pair_cache_offset)
```

<a id="sym-282559"></a>

## iree_tokenizer_bpe_window_index

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 497 · function

```
iree_host_size_t iree_tokenizer_bpe_window_index(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model,iree_host_size_t logical_index)
```

AST · строки 497–501

```
500 Возвращает (state->window.start + logical_index) & model->window_capacity_mask
```

<a id="sym-282560"></a>

## iree_tokenizer_bpe_window_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 503 · function

```
iree_tokenizer_bpe_window_token_t * iree_tokenizer_bpe_window_at(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model,iree_host_size_t logical_index)
```

AST · строки 503–509

```
506 Объявляет — iree_tokenizer_bpe_window_token_t* window = iree_tokenizer_bpe_state_window(state, model);
508 Возвращает &window[iree_tokenizer_bpe_window_index(state, model, logical_index)]
```

<a id="sym-282561"></a>

## iree_tokenizer_bpe_output_cursor_make

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 529 · function

```
iree_tokenizer_bpe_output_cursor_t iree_tokenizer_bpe_output_cursor_make(iree_tokenizer_token_id_t * base,iree_tokenizer_offset_t * offsets,iree_host_size_t segment_base_offset,iree_host_size_t capacity)
```

AST · строки 529–536

```
533 Объявляет — iree_tokenizer_bpe_output_cursor_t cursor = {base, offsets, segment_base_offset, capacity};
535 Возвращает cursor
```

<a id="sym-282562"></a>

## iree_tokenizer_bpe_output_cursor_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 539 · function

```
iree_host_size_t iree_tokenizer_bpe_output_cursor_count(const iree_tokenizer_bpe_output_cursor_t * cursor,const iree_tokenizer_token_id_t * base)
```

AST · строки 539–543

```
542 Возвращает (iree_host_size_t)(cursor->ptr - base)
```

<a id="sym-282563"></a>

## iree_tokenizer_bpe_emit

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 549 · function

```
bool iree_tokenizer_bpe_emit(iree_tokenizer_bpe_output_cursor_t * cursor,iree_tokenizer_token_id_t token_id,uint32_t start_byte,uint32_t end_byte)
```

AST · строки 549–562

```
553 Если (cursor->remaining == 0)
553   Возвращает false
554 Записывает в *cursor->ptr++ значение token_id
555 Если (cursor->offset_ptr)
556   Записывает в cursor->offset_ptr->start значение cursor->segment_base_offset + start_byte
557   Записывает в cursor->offset_ptr->end значение cursor->segment_base_offset + end_byte
558   Операция — cursor->offset_ptr++
560 Операция — --cursor->remaining
561 Возвращает true
```

<a id="sym-282564"></a>

## iree_tokenizer_bpe_emit_and_track

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 566 · function

```
bool iree_tokenizer_bpe_emit_and_track(iree_tokenizer_bpe_state_t * state,iree_tokenizer_bpe_output_cursor_t * cursor,iree_tokenizer_token_id_t token_id,uint32_t start_byte,uint32_t end_byte)
```

AST · строки 566–575

```
571 Если (!iree_tokenizer_bpe_emit(cursor, token_id, start_byte, end_byte))
572   Возвращает false
573 Записывает в state->last_emitted_token_id значение token_id
574 Возвращает true
```

<a id="sym-282565"></a>

## iree_tokenizer_bpe_bitfield_is_set

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 585 · function

```
bool iree_tokenizer_bpe_bitfield_is_set(const uint64_t * bitfield,iree_host_size_t position)
```

AST · строки 585–588

```
587 Возвращает (bitfield[position / 64] >> (position % 64)) & 1
```

<a id="sym-282566"></a>

## iree_tokenizer_bpe_bitfield_clear

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 590 · function

```
void iree_tokenizer_bpe_bitfield_clear(uint64_t * bitfield,uint64_t * dirty_mask,iree_host_size_t position)
```

AST · строки 590–595

```
592 Объявляет — iree_host_size_t word_index = position / 64;
593 Обновляет bitfield[word_index] операцией &= с ~((uint64_t)1 << (position % 64))
594 Обновляет *dirty_mask операцией |= с (uint64_t)1 << word_index
```

<a id="sym-282567"></a>

## iree_tokenizer_bpe_trie_advance_byte

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 603 · function

```
bool iree_tokenizer_bpe_trie_advance_byte(iree_tokenizer_trie_cursor_t * cursor,uint8_t raw_byte,bool byte_level)
```

AST · строки 603–619

```
605 Если (!byte_level || (raw_byte >= 0x21 && raw_byte <= 0x7E))
606   Возвращает iree_tokenizer_trie_cursor_advance(cursor, raw_byte)
609 Объявляет — const iree_tokenizer_byte_level_utf8_t* utf8 = &iree_tokenizer_byte_level_utf8[raw_byte];
611 Если (!iree_tokenizer_trie_cursor_advance(cursor, utf8->bytes[0]))
612   Возвращает false
614 Если (utf8->length > 1 && !iree_tokenizer_trie_cursor_advance(cursor, utf8->bytes[1]))
616   Возвращает false
618 Возвращает true
```

<a id="sym-282568"></a>

## iree_tokenizer_bpe_backtrack_longest_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 626 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree_tokenizer_bpe_backtrack_longest_match(const iree_tokenizer_bpe_model_t * model,const uint8_t * data,iree_host_size_t size,int32_t * out_token_id,iree_host_size_t * out_raw_length)
```

AST · строки 626–680

```
630 Записывает в *out_token_id значение -1
631 Записывает в *out_raw_length значение 0
633 Объявляет — iree_tokenizer_trie_cursor_t cursor;
634 Вызывает iree_tokenizer_trie_cursor_reset(&cursor, model->trie)
636 Объявляет — const bool byte_level = iree_all_bits_set(model->flags, IREE_TOKENIZER_BPE_FLAG_BYTE_LEVEL_INPUT);
639 Цикл — for (iree_host_size_t raw_consumed = 0; raw_consumed < size; ++raw_consumed)
640   Объявляет — uint8_t byte = data[raw_consumed];
641   Если (!byte_level || (byte >= 0x21 && byte <= 0x7E))
645     Если (!iree_tokenizer_trie_cursor_advance(&cursor, byte))
646       Выходит из ближайшего цикла или switch — break;
648   Иначе
651     Объявляет — const iree_tokenizer_byte_level_utf8_t* utf8 = &iree_tokenizer_byte_level_utf8[byte];
653     Если (!iree_tokenizer_trie_cursor_advance(&cursor, utf8->bytes[0]))
654       Выходит из ближайшего цикла или switch — break;
656     Если (utf8->length == 2 && !iree_tokenizer_trie_cursor_advance(&cursor, utf8->bytes[1]))
658       Выходит из ближайшего цикла или switch — break;
670   Объявляет — int32_t token_id = iree_tokenizer_trie_cursor_token_id(&cursor);
671   Если (token_id >= 0)
672     Объявляет — iree_host_size_t candidate_raw_length = raw_consumed + 1;
673     Если (candidate_raw_length == 1 || model->backtrack_tables.effective_rank[(uint32_t)token_id] > 0)
675       Записывает в *out_token_id значение token_id
676       Записывает в *out_raw_length значение candidate_raw_length
```

<a id="sym-282569"></a>

## iree_tokenizer_bpe_build_backtrack_tables

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 688 · prototype

```
iree_status_t iree_tokenizer_bpe_build_backtrack_tables(iree_tokenizer_bpe_model_t * model)
```

Комментарий исходника

```
Builds the backtracking tables (split_table, effective_rank,
token_reachable). Called during model allocation.
```

<a id="sym-282570"></a>

## iree_tokenizer_bpe_is_first_token_reachable

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 693 · prototype

```
bool iree_tokenizer_bpe_is_first_token_reachable(const iree_tokenizer_bpe_model_t * model,uint32_t token)
```

Комментарий исходника

```
Checks if a token is reachable from its input bytes via BPE merge ordering.
Uses the precomputed token_reachable bitmap from model load.
```

<a id="sym-282571"></a>

## iree_tokenizer_bpe_is_decomposition_reachable

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 698 · prototype

```
bool iree_tokenizer_bpe_is_decomposition_reachable(const iree_tokenizer_bpe_model_t * model,uint32_t left,uint32_t right,uint32_t token)
```

Комментарий исходника

```
Checks if a specific decomposition (left + right) of a token is reachable.
Used by pair validation during backtracking.
```

<a id="sym-282572"></a>

## iree_tokenizer_bpe_rightmost_base_token

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 704 · prototype

```
uint32_t iree_tokenizer_bpe_rightmost_base_token(const iree_tokenizer_bpe_model_t * model,uint32_t token)
```

Комментарий исходника

```
Returns the rightmost leaf (base) token of the split tree rooted at token.
For a base token (split_table[token] = {token, token}), returns itself.
```

<a id="sym-282573"></a>

## iree_tokenizer_bpe_right_boundary_consumed_rank

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 710 · prototype

```
uint32_t iree_tokenizer_bpe_right_boundary_consumed_rank(const iree_tokenizer_bpe_model_t * model,uint32_t token)
```

Комментарий исходника

```
Returns the effective_rank when the rightmost boundary base token is first
consumed by a merge within the subtree rooted at |token|.
For base tokens, returns UINT32_MAX (never consumed internally).
```

<a id="sym-282574"></a>

## iree_tokenizer_bpe_backtrack_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 719 · prototype

```
void iree_tokenizer_bpe_backtrack_encode(const iree_tokenizer_bpe_model_t * model,iree_tokenizer_bpe_state_t * state,const uint8_t * segment_data,iree_host_size_t segment_size,const char * suffix_data,iree_host_size_t suffix_length)
```

Комментарий исходника

```
Runs the O(n) backtracking BPE encode algorithm on a segment.
Populates the backtrack_stack with the resulting token sequence.
```

<a id="sym-282575"></a>

## iree_tokenizer_bpe_window_push

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 729 · prototype

```
void iree_tokenizer_bpe_window_push(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model,iree_tokenizer_bpe_window_token_t token)
```

Комментарий исходника

```
Pushes a token onto the window.
```

<a id="sym-282576"></a>

## iree_tokenizer_bpe_window_pop_front

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 734 · prototype

```
iree_tokenizer_bpe_window_token_t iree_tokenizer_bpe_window_pop_front(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

Комментарий исходника

```
Pops and returns the front token from the window.
```

<a id="sym-282577"></a>

## iree_tokenizer_bpe_maybe_add_merge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 738 · prototype

```
void iree_tokenizer_bpe_maybe_add_merge(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model,iree_host_size_t position)
```

Комментарий исходника

```
Adds a merge candidate to the heap if a merge exists for the pair.
```

<a id="sym-282578"></a>

## iree_tokenizer_bpe_apply_pending_merges

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 743 · prototype

```
void iree_tokenizer_bpe_apply_pending_merges(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model)
```

Комментарий исходника

```
Applies all valid merges from the heap until no valid merges remain.
```

<a id="sym-282579"></a>

## iree_tokenizer_bpe_emit_frozen_tokens

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 748 · prototype

```
bool iree_tokenizer_bpe_emit_frozen_tokens(iree_tokenizer_bpe_state_t * state,const iree_tokenizer_bpe_model_t * model,iree_host_size_t current_byte_position,iree_tokenizer_bpe_output_cursor_t * cursor)
```

Комментарий исходника

```
Emits all frozen tokens from the window front.
Returns false if output fills before all frozen tokens are emitted.
```

<a id="sym-282580"></a>

## iree_tokenizer_bpe_cache_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 759 · prototype

```
bool iree_tokenizer_bpe_cache_lookup(const iree_tokenizer_bpe_model_t * model,iree_tokenizer_bpe_state_t * state,iree_string_view_t segment,iree_tokenizer_bpe_output_cursor_t * cursor)
```

Комментарий исходника

```
Attempts to serve a segment from the word cache.
Returns true if cache hit and all tokens emitted.
```

<a id="sym-282581"></a>

## iree_tokenizer_bpe_cache_populate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 764 · prototype

```
void iree_tokenizer_bpe_cache_populate(const iree_tokenizer_bpe_model_t * model,iree_tokenizer_bpe_state_t * state,iree_string_view_t segment,const iree_tokenizer_bpe_backtrack_entry_t * stack,iree_host_size_t token_count)
```

Комментарий исходника

```
Populates a word cache entry from the backtrack stack after encoding.
```

<a id="sym-282582"></a>

## iree_tokenizer_bpe_trie_longest_match_with_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 772 · prototype

```
void iree_tokenizer_bpe_trie_longest_match_with_suffix(const iree_tokenizer_bpe_model_t * model,iree_string_view_t segment,iree_string_view_t suffix,int32_t * out_token_id,iree_host_size_t * out_length)
```

Комментарий исходника

```
Finds the longest token matching segment + suffix bytes via trie lookup.
Used by both backtracking and encode state machine for end-of-word handling.
```

<a id="sym-282583"></a>

## iree_tokenizer_bpe_trie_longest_match_byte_level

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 778 · prototype

```
void iree_tokenizer_bpe_trie_longest_match_byte_level(const iree_tokenizer_bpe_model_t * model,iree_string_view_t segment,int32_t * out_token_id,iree_host_size_t * out_length)
```

Комментарий исходника

```
Finds the longest token with ByteLevel transformation applied.
```

<a id="sym-282584"></a>

## iree_tokenizer_bpe_apply_suffix_to_backtrack

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 783 · prototype

```
void iree_tokenizer_bpe_apply_suffix_to_backtrack(const iree_tokenizer_bpe_model_t * model,iree_tokenizer_bpe_state_t * state,iree_string_view_t segment)
```

Комментарий исходника

```
Applies end-of-word suffix to the last token in the backtrack stack.
```

<a id="sym-282585"></a>

## iree_tokenizer_bpe_apply_suffix_to_last_window_token

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 788 · prototype

```
void iree_tokenizer_bpe_apply_suffix_to_last_window_token(const iree_tokenizer_bpe_model_t * model,iree_tokenizer_bpe_state_t * state,iree_string_view_t segment)
```

Комментарий исходника

```
Applies end-of-word suffix to the last token in the sliding window.
```

<a id="sym-282586"></a>

## iree_tokenizer_bpe_state_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 798 · prototype

```
iree_status_t iree_tokenizer_bpe_state_encode(iree_tokenizer_model_state_t * state,iree_const_byte_span_t transform_buffer,iree_tokenizer_segment_list_t segments,iree_tokenizer_token_output_t output,iree_host_size_t * out_segments_consumed,iree_host_size_t * out_token_count)
```

Комментарий исходника

```
Encodes segments to tokens using the resumable state machine.
These functions implement the iree_tokenizer_model_vtable_t interface.
```

<a id="sym-282587"></a>

## iree_tokenizer_bpe_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 805 · prototype

```
iree_status_t iree_tokenizer_bpe_state_finalize(iree_tokenizer_model_state_t * state,iree_tokenizer_token_output_t output,iree_host_size_t * out_token_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-282588"></a>

## iree_tokenizer_bpe_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 809 · prototype

```
bool iree_tokenizer_bpe_state_has_pending(const iree_tokenizer_model_state_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-282589"></a>

## iree_tokenizer_bpe_state_reclaim

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 812 · prototype

```
iree_host_size_t iree_tokenizer_bpe_state_reclaim(iree_tokenizer_model_state_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-282590"></a>

## iree_tokenizer_bpe_handle_unknown_byte

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/bpe_internal.h, строка 821 · prototype

```
int32_t iree_tokenizer_bpe_handle_unknown_byte(const iree_tokenizer_bpe_model_t * model,uint8_t byte,int32_t last_emitted_token_id)
```

Комментарий исходника

```
Handles a byte that could not be encoded via the trie.
Returns the token ID for the byte (fallback, UNK, or -1 for FUSE_UNK).
```

<a id="sym-282591"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 40 · function

```
iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder(iree_allocator_t allocator=iree_allocator_system (),iree_host_size_t capacity_hint=0)
```

AST · строки 40–45

```
43 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_allocate(capacity_hint, allocator, &builder_))
```

<a id="sym-282592"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::~ScopedVocabBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 47 · function

```
iree::tokenizer::testing::ScopedVocabBuilder::~ScopedVocabBuilder()
```

AST · строки 47–51

```
48 Если (builder_)
49   Вызывает iree_tokenizer_vocab_builder_free(builder_)
```

<a id="sym-282593"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 53 · function

```
iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder(ScopedVocabBuilder && other)
```

AST · строки 53–54

```
54 Инициализирует — : builder_(std::exchange(other.builder_, nullptr))
54 Пустое тело функции.
```

<a id="sym-282594"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 55 · function

```
ScopedVocabBuilder & iree::tokenizer::testing::ScopedVocabBuilder::operator =(ScopedVocabBuilder && other)
```

Границы Ctags · строки 55–63

```
56 Если (this != &other)
57   Если (builder_)
58     Вызывает iree_tokenizer_vocab_builder_free(builder_)
60   Записывает в builder_ значение std::exchange(other.builder_, nullptr)
62 Возвращает *this
```

<a id="sym-282595"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 65 · prototype

```
iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder(const ScopedVocabBuilder &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282596"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 66 · prototype

```
ScopedVocabBuilder & iree::tokenizer::testing::ScopedVocabBuilder::operator =(const ScopedVocabBuilder &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282597"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddToken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 69 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddToken(const char * text,iree_tokenizer_token_attr_t attrs=0)
```

AST · строки 69–72

```
70 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_add_token( builder_, iree_make_cstring_view(text), 0.0f, attrs))
```

<a id="sym-282598"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddToken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 75 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddToken(int32_t id,const char * text,iree_tokenizer_token_attr_t attrs=0)
```

AST · строки 75–79

```
77 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_add_token_with_id( builder_, id, iree_make_cstring_view(text), 0.0f, attrs))
```

<a id="sym-282599"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddTokenWithScore

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 82 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddTokenWithScore(int32_t id,const char * text,float score,iree_tokenizer_token_attr_t attrs=0)
```

AST · строки 82–86

```
84 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_add_token_with_id( builder_, id, iree_make_cstring_view(text), score, attrs))
```

<a id="sym-282600"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddMerge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 89 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddMerge(uint32_t left_id,uint32_t right_id)
```

AST · строки 89–92

```
90 Вызывает IREE_CHECK_OK( iree_tokenizer_vocab_builder_add_merge(builder_, left_id, right_id))
```

<a id="sym-282601"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::SetSpecialToken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 95 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::SetSpecialToken(iree_tokenizer_special_token_t type,int32_t id)
```

AST · строки 95–98

```
96 Вызывает IREE_CHECK_OK( iree_tokenizer_vocab_builder_set_special_token(builder_, type, id))
```

<a id="sym-282602"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 100 · function

```
iree_tokenizer_vocab_builder_t * iree::tokenizer::testing::ScopedVocabBuilder::get()
```

AST · строки 100–100

```
100 Возвращает builder_
```

<a id="sym-282603"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::Build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 104 · function

```
iree_tokenizer_vocab_t * iree::tokenizer::testing::ScopedVocabBuilder::Build()
```

AST · строки 104–109

```
105 Объявляет — iree_tokenizer_vocab_t* vocab = nullptr;
106 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_build(builder_, &vocab))
107 Записывает в builder_ значение nullptr
108 Возвращает vocab
```

<a id="sym-282604"></a>

## iree::tokenizer::testing::EncodeWithOffsetsAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 139 · prototype

```
EncodeResult iree::tokenizer::testing::EncodeWithOffsetsAndFinalize(iree_tokenizer_model_t * model,const std::string & text,const std::vector<iree_tokenizer_segment_t> & segments,bool expect_pending_after_encode)
```

Комментарий исходника

```
Encodes text through model with offset tracking enabled, returning both
token IDs and byte offsets. Verifies lifecycle invariants.
```

<a id="sym-282605"></a>

## iree::tokenizer::testing::EncodeWithOffsetsAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 145 · prototype

```
EncodeResult iree::tokenizer::testing::EncodeWithOffsetsAndFinalize(iree_tokenizer_model_t * model,const std::string & text,bool expect_pending_after_encode)
```

Комментарий исходника

```
Convenience overload that creates a single segment covering the entire text.
```

<a id="sym-282606"></a>

## iree::tokenizer::testing::EncodeAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 152 · prototype

```
std::vector<iree_tokenizer_token_id_t> iree::tokenizer::testing::EncodeAndFinalize(iree_tokenizer_model_t * model,const std::string & text,const std::vector<iree_tokenizer_segment_t> & segments,bool expect_pending_after_encode)
```

Комментарий исходника

```
Encodes text through model using provided segments, returning token IDs.
Verifies has_pending() matches |expect_pending_after_encode| after encode()
and returns false after finalize().
```

<a id="sym-282607"></a>

## iree::tokenizer::testing::EncodeAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 158 · prototype

```
std::vector<iree_tokenizer_token_id_t> iree::tokenizer::testing::EncodeAndFinalize(iree_tokenizer_model_t * model,const std::string & text,bool expect_pending_after_encode)
```

Комментарий исходника

```
Convenience overload that creates a single segment covering the entire text.
```

<a id="sym-282608"></a>

## iree::tokenizer::testing::TestEncode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 163 · prototype

```
void iree::tokenizer::testing::TestEncode(iree_tokenizer_model_t * model,const std::string & text,const std::vector<iree_tokenizer_segment_t> & segments,const std::vector<iree_tokenizer_token_id_t> & expected_tokens,bool expect_pending_after_encode)
```

Комментарий исходника

```
Tests that encoding produces expected tokens.
```

<a id="sym-282609"></a>

## iree::tokenizer::testing::TestEncode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 169 · prototype

```
void iree::tokenizer::testing::TestEncode(iree_tokenizer_model_t * model,const std::string & text,const std::vector<iree_tokenizer_token_id_t> & expected_tokens,bool expect_pending_after_encode)
```

Комментарий исходника

```
Convenience overload with single segment covering entire text.
```

<a id="sym-282610"></a>

## iree::tokenizer::testing::TestMultipleEncodeCalls

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 174 · prototype

```
void iree::tokenizer::testing::TestMultipleEncodeCalls(iree_tokenizer_model_t * model,const std::string & text1,const std::vector<iree_tokenizer_segment_t> & segments1,const std::vector<iree_tokenizer_token_id_t> & expected1,const std::string & text2,const std::vector<iree_tokenizer_segment_t> & segments2,const std::vector<iree_tokenizer_token_id_t> & expected2)
```

Комментарий исходника

```
Tests multiple independent encode calls with state reuse.
```

<a id="sym-282611"></a>

## iree::tokenizer::testing::TestLimitedOutputCapacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/model_test_util.h, строка 183 · prototype

```
void iree::tokenizer::testing::TestLimitedOutputCapacity(iree_tokenizer_model_t * model,const std::string & text,const std::vector<iree_tokenizer_segment_t> & segments,const std::vector<iree_tokenizer_token_id_t> & expected_tokens)
```

Комментарий исходника

```
Tests output buffer overflow handling with capacity=1.
```

<a id="sym-282612"></a>

## iree_tokenizer_unigram_model_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/unigram.h, строка 77 · prototype

```
iree_status_t iree_tokenizer_unigram_model_allocate(const iree_tokenizer_vocab_t * vocab,iree_tokenizer_token_id_t unk_token_id,float unk_score,iree_tokenizer_unigram_flags_t flags,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model)
```

Комментарий исходника

```
Allocates a Unigram (SentencePiece) model from a vocabulary.

Unigram uses Viterbi dynamic programming to find the segmentation with the
highest total log-probability. Unlike BPE (merge-based) or WordPiece (greedy
longest-match), Unigram considers ALL valid segmentations and picks the
optimal one.

Algorithm:
For each segment (word):
1. Forward pass: at each UTF-8 character boundary, walk a prefix trie to
find all matching vocab tokens. Update DP table with:
best_score[end] = max(best_score[start] + token_score)
If no single-character token covers a position, insert UNK candidate.
2. If dp[segment_end] is unreachable: try byte fallback (<0xXX> tokens)
or emit a single [UNK].
3. Backtrack from end to reconstruct the optimal tokenization.
4. During backtrack: expand UNK to byte tokens (if enabled), fuse
consecutive UNKs (if enabled).

Streaming: Unigram processes segments incrementally in max_token_length-byte
chunks using sliding-window Viterbi DP. Each chunk runs exact Viterbi
(forward pass + backtrack), emitting tokens immediately. This enables
partial segment processing for split=false models where the entire input
is one segment — the model emits frozen tokens and reclaims bytes to
unblock the pipeline's ring buffer. DP buffers are sized to
max_token_length from the vocabulary, giving O(L) state.

|vocab| is the vocabulary containing tokens with scores. The model stores
a reference but does not take ownership — the caller must ensure vocab
outlives the model. A prefix trie is built from the vocab at allocation
time for efficient DP traversal.
|unk_token_id| is the resolved UNK token ID (from JSON's unk_id field).
Pass IREE_TOKENIZER_TOKEN_ID_INVALID if no UNK token is configured
(byte_fallback must then be enabled, or encoding may fail).
|unk_score| is the log-probability score used when inserting UNK candidates
in the Viterbi forward pass. Typically the score of the UNK token itself
(e.g., -10.0f). Lower values make UNK less likely to be chosen.
|flags| controls byte_fallback and UNK fusion behavior.
|allocator| is used for model and trie allocation.
|out_model| receives the allocated model on success.
```

<a id="sym-282613"></a>

## iree_tokenizer_wordpiece_model_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/model/wordpiece.h, строка 65 · prototype

```
iree_status_t iree_tokenizer_wordpiece_model_allocate(const iree_tokenizer_vocab_t * vocab,iree_string_view_t continuing_subword_prefix,iree_host_size_t max_input_chars_per_word,iree_tokenizer_wordpiece_flags_t flags,iree_allocator_t allocator,iree_tokenizer_model_t ** out_model)
```

Комментарий исходника

```
Allocates a WordPiece model from a vocabulary.

WordPiece is a greedy longest-match tokenization algorithm used by
BERT, DistilBERT, and other models. Given a segment (word):
1. Check if the word exceeds max_input_chars_per_word; if so, emit [UNK]
2. Find the longest prefix substring in the vocabulary
3. For subsequent subwords, prepend the continuing_subword_prefix ("##")
4. If any position has no valid substring, emit [UNK] for the entire word

Example: "unaffable" with prefix="##"
"unaffable" not in vocab
"unaffabl" not in vocab
...
"un" in vocab -> emit "un"
"##affable" not in vocab
"##affabl" not in vocab
...
"##aff" in vocab -> emit "##aff"
"##able" in vocab -> emit "##able"
Result: ["un", "##aff", "##able"]

Pre-computation semantics: Because any sub-token failure causes the entire
word to become [UNK], WordPiece pre-computes all sub-tokens for a segment
before emitting any. This ensures correctness when the output buffer fills
mid-word — we never partially commit a word that would later fail.

|vocab| is the vocabulary containing tokens and the UNK special token ID.
The model stores a reference but does not take ownership — the caller
must ensure vocab outlives the model.
|continuing_subword_prefix| is the prefix prepended to non-initial subwords
(typically "##"). Maximum length is 16 bytes.
|max_input_chars_per_word| is the maximum number of Unicode characters
per word. Words exceeding this limit are replaced with [UNK].
|flags| controls tokenization behavior.
|allocator| is used for model allocation.
|out_model| receives the allocated model on success.
```

<a id="sym-282614"></a>

## iree_tokenizer_normalizer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 126 · prototype

```
void iree_tokenizer_normalizer_initialize(iree_tokenizer_normalizer_t * normalizer,const iree_tokenizer_normalizer_vtable_t * vtable,iree_host_size_t state_size)
```

Комментарий исходника

```
Initializes base normalizer fields. Called by concrete implementations
after allocating the normalizer struct.
```

<a id="sym-282615"></a>

## iree_tokenizer_normalizer_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 132 · prototype

```
void iree_tokenizer_normalizer_free(iree_tokenizer_normalizer_t * normalizer)
```

Комментарий исходника

```
Frees a normalizer. Safe to call with NULL.
```

<a id="sym-282616"></a>

## iree_tokenizer_normalizer_state_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 135 · function

```
iree_host_size_t iree_tokenizer_normalizer_state_size(const iree_tokenizer_normalizer_t * normalizer)
```

AST · строки 135–138

```
137 Возвращает normalizer->state_size
```

<a id="sym-282617"></a>

## iree_tokenizer_normalizer_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 142 · function

```
iree_status_t iree_tokenizer_normalizer_state_initialize(const iree_tokenizer_normalizer_t * normalizer,void * storage,iree_tokenizer_normalizer_state_t ** out_state)
```

Возвращает результат normalizer->vtable->state_initialize с аргументами normalizer, storage, out_state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–146

```
145 Возвращает normalizer->vtable->state_initialize(normalizer, storage, out_state)
```

<a id="sym-282618"></a>

## iree_tokenizer_normalizer_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 149 · function

```
void iree_tokenizer_normalizer_state_deinitialize(iree_tokenizer_normalizer_state_t * state)
```

AST · строки 149–154

```
151 Если (state && state->normalizer)
152   Вызывает state->normalizer->vtable->state_deinitialize(state)
```

<a id="sym-282619"></a>

## iree_tokenizer_normalizer_state_process

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 172 · function

```
iree_status_t iree_tokenizer_normalizer_state_process(iree_tokenizer_normalizer_state_t * state,iree_string_view_t input,iree_mutable_string_view_t output,iree_tokenizer_normalizer_flags_t flags,iree_host_size_t * IREE_RESTRICT out_consumed,iree_host_size_t * IREE_RESTRICT out_written)
```

Возвращает результат state->normalizer->vtable->state_process с аргументами state, input, output, flags, out_consumed, out_written. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–179

```
177 Возвращает state->normalizer->vtable->state_process(state, input, output, flags, out_consumed, out_written)
```

<a id="sym-282620"></a>

## iree_tokenizer_normalizer_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 184 · function

```
iree_status_t iree_tokenizer_normalizer_state_finalize(iree_tokenizer_normalizer_state_t * state,iree_mutable_string_view_t output,iree_host_size_t * IREE_RESTRICT out_written)
```

Возвращает результат state->normalizer->vtable->state_finalize с аргументами state, output, out_written. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–188

```
187 Возвращает state->normalizer->vtable->state_finalize(state, output, out_written)
```

<a id="sym-282621"></a>

## iree_tokenizer_normalizer_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer.h, строка 192 · function

```
bool iree_tokenizer_normalizer_state_has_pending(const iree_tokenizer_normalizer_state_t * state)
```

Возвращает результат state->normalizer->vtable->state_has_pending с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает state->normalizer->vtable->state_has_pending(state)
```

<a id="sym-282622"></a>

## iree_tokenizer_normalizer_bert_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/bert.h, строка 88 · prototype

```
iree_status_t iree_tokenizer_normalizer_bert_allocate(iree_tokenizer_bert_normalizer_flags_t flags,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a BERT normalizer with the specified configuration flags.

The BERT normalizer combines multiple transformations in a single pass,
matching HuggingFace's BertNormalizer behavior exactly. Transformations
are applied in order: clean_text → handle_chinese_chars → strip_accents →
lowercase.

Example usage:
// Standard BERT (cased model, no lowercasing or accent stripping):
flags = IREE_TOKENIZER_BERT_NORMALIZER_FLAG_CLEAN_TEXT |
IREE_TOKENIZER_BERT_NORMALIZER_FLAG_HANDLE_CHINESE_CHARS;

// Standard BERT (uncased model, with lowercasing and accent stripping):
flags = IREE_TOKENIZER_BERT_NORMALIZER_FLAG_DEFAULT;

Output expansion: The BERT normalizer can expand output due to:
- CJK spacing: each CJK char becomes " X " (adds 2 bytes per char)
- NFD decomposition: precomposed chars expand to base + marks
- Lowercase expansion: İ → i + combining dot above (rare)

The normalizer buffers pending output to handle these expansions in a
streaming context.
```

<a id="sym-282623"></a>

## iree_tokenizer_normalizer_deferred_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/deferred.h, строка 34 · prototype

```
iree_status_t iree_tokenizer_normalizer_deferred_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a deferred normalizer that buffers all input during process()
and only emits during finalize().

This normalizer is designed to test sequence finalize behavior:
- process(): consumes input into internal buffer, writes 0 to output
- finalize(): emits buffered data to output
- has_pending(): returns true if stored_count > emitted_count

By deferring all output to finalize(), this normalizer exposes bugs in
sequence finalize loops that don't handle children with more finalize
data than the intermediate buffer can hold in a single call.

For testing sequence finalize truncation bugs.
```

<a id="sym-282624"></a>

## iree_tokenizer_normalizer_lowercase_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/lowercase.h, строка 25 · prototype

```
iree_status_t iree_tokenizer_normalizer_lowercase_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a lowercase normalizer that converts text to lowercase.

Uses Unicode simple case folding (not locale-specific). ASCII characters
are processed via a fast path; non-ASCII uses full Unicode lowercasing.

The only Unicode codepoint that expands during lowercasing is U+0130
(Latin Capital Letter I With Dot Above, İ) which becomes U+0069 + U+0307
(i + combining dot above). This expansion is handled correctly.
```

<a id="sym-282625"></a>

## iree_tokenizer_normalizer_nfc_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/nfc.h, строка 29 · prototype

```
iree_status_t iree_tokenizer_normalizer_nfc_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates an NFC (Unicode Normalization Form C) normalizer.

NFC performs canonical decomposition followed by canonical composition:
1. Singleton decomposition (CJK compatibility ideographs, Hangul syllables)
2. Canonical ordering of combining marks by CCC (Canonical Combining Class)
3. Canonical composition (base + combining -> precomposed form)

ASCII text passes through unchanged via a fast path. Non-ASCII text is
processed codepoint-by-codepoint, buffering combining sequences until the
next starter (CCC=0) character arrives. The combining sequence buffer is
bounded at 32 codepoints per Unicode Stream-Safe Text Format (UAX #15 §12);
inputs exceeding this limit return IREE_STATUS_RESOURCE_EXHAUSTED.
```

<a id="sym-282626"></a>

## iree_tokenizer_normalizer_nfd_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/nfd.h, строка 37 · prototype

```
iree_status_t iree_tokenizer_normalizer_nfd_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates an NFD (Unicode Normalization Form D) normalizer.

NFD performs canonical decomposition without composition:
1. Full canonical decomposition (precomposed -> base + combining marks)
2. Canonical ordering of combining marks by CCC (Canonical Combining Class)

Unlike NFC, NFD does not recompose the decomposed characters. This means
precomposed characters like 'é' (U+00E9) become 'e' + combining acute
(U+0301).

ASCII text passes through unchanged via a fast path. Non-ASCII text is
processed codepoint-by-codepoint, buffering combining sequences until the
next starter (CCC=0) character arrives. The combining sequence buffer is
bounded at 32 codepoints per Unicode Stream-Safe Text Format (UAX #15 §12);
inputs exceeding this limit return IREE_STATUS_RESOURCE_EXHAUSTED.

Common uses of NFD:
- Preprocessing for accent stripping (NFD + StripAccents)
- Unicode text normalization for comparison
- Decomposing Hangul syllables to Jamo
```

<a id="sym-282627"></a>

## iree_tokenizer_normalizer_nfkd_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/nfkd.h, строка 45 · prototype

```
iree_status_t iree_tokenizer_normalizer_nfkd_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates an NFKD (Unicode Normalization Form KD) normalizer.

NFKD performs compatibility decomposition followed by canonical ordering:
1. Compatibility decomposition (ﬁ → fi, ① → 1, ㎞ → km, etc.)
2. Canonical decomposition (precomposed → base + combining marks)
3. Canonical ordering of combining marks by CCC

Unlike NFD which only performs canonical decomposition (preserving visual
appearance), NFKD also performs compatibility decomposition which normalizes
characters for comparison purposes (may change visual appearance).

Key differences from NFD:
- NFD:  ﬁ stays as ﬁ (ligature preserved)
- NFKD: ﬁ → fi (ligature decomposed to component letters)

ASCII text passes through unchanged via a fast path. Non-ASCII text is
processed codepoint-by-codepoint, buffering combining sequences until the
next starter (CCC=0) character arrives. The combining sequence buffer is
bounded at 32 codepoints per Unicode Stream-Safe Text Format (UAX #15 §12);
inputs exceeding this limit return IREE_STATUS_RESOURCE_EXHAUSTED.

The decomposition buffer is 20 codepoints to handle the longest known
compatibility decomposition (U+FDFA: Arabic ligature → 18 codepoints).

Common uses of NFKD:
- Tokenizers requiring compatibility normalization (XLNet, ALBERT)
- Text search and comparison
- Decomposing typographic ligatures and symbols
```

<a id="sym-282628"></a>

## iree::tokenizer::testing::ProcessAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/normalizer_test_util.h, строка 55 · prototype

```
std::string iree::tokenizer::testing::ProcessAndFinalize(iree_tokenizer_normalizer_t * normalizer,const std::string & input,bool expect_pending_after_process)
```

Комментарий исходника

```
Processes input through normalizer and finalizes, returning normalized
string. Verifies has_pending() matches |expect_pending_after_process| after
process() and returns false after finalize().
```

<a id="sym-282629"></a>

## iree::tokenizer::testing::ProcessChunkedAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/normalizer_test_util.h, строка 60 · prototype

```
std::string iree::tokenizer::testing::ProcessChunkedAndFinalize(iree_tokenizer_normalizer_t * normalizer,const std::string & input,size_t chunk_size,bool expect_pending_after_process)
```

Комментарий исходника

```
Same as ProcessAndFinalize but processes input in chunks of |chunk_size|.
```

<a id="sym-282630"></a>

## iree::tokenizer::testing::TestWithAllChunkSizes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/normalizer_test_util.h, строка 67 · prototype

```
void iree::tokenizer::testing::TestWithAllChunkSizes(iree_tokenizer_normalizer_t * normalizer,const std::string & input,const std::string & expected_output,bool expect_pending_after_process)
```

Комментарий исходника

```
Runs ProcessAndFinalize for all kStandardChunkSizes.
Verifies that all chunk sizes produce identical output.
```

<a id="sym-282631"></a>

## iree::tokenizer::testing::TestLimitedOutputCapacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/normalizer_test_util.h, строка 73 · prototype

```
void iree::tokenizer::testing::TestLimitedOutputCapacity(iree_tokenizer_normalizer_t * normalizer,const std::string & input,const std::string & expected_output)
```

Комментарий исходника

```
Tests output buffer overflow handling with capacity=1.
```

<a id="sym-282632"></a>

## iree::tokenizer::testing::TestZeroCapacityOutput

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/normalizer_test_util.h, строка 78 · prototype

```
void iree::tokenizer::testing::TestZeroCapacityOutput(iree_tokenizer_normalizer_t * normalizer,const std::string & input)
```

Комментарий исходника

```
Tests that zero-capacity output produces no output and consumes nothing.
```

<a id="sym-282633"></a>

## iree_tokenizer_normalizer_passthrough_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/passthrough.h, строка 24 · prototype

```
iree_status_t iree_tokenizer_normalizer_passthrough_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a passthrough normalizer that copies input to output unchanged.

This normalizer passes input through unchanged. It exists only for testing
the pipeline vtable machinery. In production, a NULL normalizer means "skip
normalization entirely" - no vtable call overhead.

For testing vtable dispatch; production uses NULL for no-op.
```

<a id="sym-282634"></a>

## iree_tokenizer_precompiled_normalizer_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/precompiled.h, строка 56 · prototype

```
iree_status_t iree_tokenizer_precompiled_normalizer_allocate(iree_const_byte_span_t charsmap,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a Precompiled (SentencePiece) normalizer from binary charsmap data.

The precompiled normalizer uses a double-array trie for fast prefix matching
of Unicode sequences to normalized replacement strings. This implements NFKC
and similar normalizations as used by SentencePiece-based tokenizers.

ALGORITHM (matching HuggingFace tokenizers):
For each grapheme in input:
1. If grapheme.length < 6 bytes:
Try trie lookup on whole grapheme
If match found: emit replacement, advance past grapheme, continue
2. Character-by-character fallback:
For each codepoint in grapheme:
Perform longest-match trie lookup starting at codepoint
If match: emit replacement, advance by matched bytes
Else: emit original codepoint bytes (passthrough)

BINARY FORMAT (precompiled_charsmap after base64 decoding):
[4 bytes: trie_size (little-endian uint32, size in bytes)]
[trie_size bytes: double-array trie units (uint32[])]
[remaining bytes: NUL-terminated replacement string pool]

INTERNAL POOL FORMAT:
During allocation, the NUL-terminated pool is transformed to
length-prefixed format for O(1) string lookup. Pool offset translation:
stored = input + 1.

STREAMING:
Uses a 32-byte overlap buffer for pattern matching across chunk boundaries
and a 64-byte pending buffer for replacement strings awaiting output.
Both buffers are sized to guarantee identical behavior regardless of
chunk boundaries.

Parameters:
charsmap: Raw binary blob (after base64 decoding from JSON).
allocator: Allocator for the normalizer and its internal data.
out_normalizer: Receives the allocated normalizer on success.

Returns IREE_STATUS_INVALID_ARGUMENT if the format is invalid.
```

<a id="sym-282635"></a>

## iree_tokenizer_normalizer_prepend_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/prepend.h, строка 38 · prototype

```
iree_status_t iree_tokenizer_normalizer_prepend_allocate(iree_string_view_t prepend_string,bool skip_if_prefix_matches,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a prepend normalizer that emits a fixed string before input.

The prepend string is emitted before the first byte of non-empty input.
Empty input produces empty output (no prepend). The prepend string is
copied internally and does not need to remain valid after this call.

When |skip_if_prefix_matches| is true, the normalizer only prepends if the
input does not already start with the prepend string. This implements the
HuggingFace Metaspace prepend_scheme="first" behavior where spaces are
replaced with ▁ upstream and ▁ is only prepended to text that doesn't
already begin with it.

The prepend string must be IREE_TOKENIZER_NORMALIZER_PREPEND_MAX_LENGTH
bytes or fewer.
```

<a id="sym-282636"></a>

## iree_tokenizer_normalizer_regex_replace_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/regex_replace.h, строка 44 · prototype

```
iree_status_t iree_tokenizer_normalizer_regex_replace_allocate(iree_string_view_t pattern,iree_string_view_t content,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a regex-based replace normalizer that substitutes all matches of
the given regex pattern with the specified content.

Uses the tokenizer regex engine with its built-in 256-byte rewind buffer
for cross-chunk backtracking. Implements leftmost-longest matching semantics
matching HuggingFace tokenizers behavior.

Production patterns (from common tokenizers):
- ` {2,}` -> ` `: DeBERTa-v3, BGE-M3, mDeBERTa-v3 (collapse multiple
spaces)
- `\s+` -> ` `: CLIP (normalize all whitespace to single space)

|pattern|: the regex pattern to match (must be non-empty, uses tokenizer
regex syntax - see iree/tokenizer/regex/compile.h).
|content|: the byte sequence to substitute (0-32 bytes, empty = deletion).

Returns:
IREE_STATUS_OK on success.
IREE_STATUS_INVALID_ARGUMENT if pattern is empty, content too long, or
pattern contains invalid regex syntax.
IREE_STATUS_FAILED_PRECONDITION if pattern uses unsupported regex features.
IREE_STATUS_RESOURCE_EXHAUSTED if regex compilation exceeds state limits.
```

<a id="sym-282637"></a>

## iree_tokenizer_normalizer_replace_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/replace.h, строка 48 · prototype

```
iree_status_t iree_tokenizer_normalizer_replace_allocate(iree_string_view_t pattern,iree_string_view_t content,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a replace normalizer that substitutes all occurrences of a literal
pattern with the specified content.

The implementation auto-selects between two optimized codepaths:

Single-byte patterns (pattern.size == 1):
Zero-buffering streaming replacement. No internal state beyond tracking
partial content emission when output buffer is smaller than content.

Multi-byte patterns (pattern.size > 1):
Uses a small overlap buffer (pattern_length - 1 bytes) to handle pattern
matches that span chunk boundaries. Employs memchr + memcmp for SIMD-
accelerated scanning.

Both paths emit replacement content directly when output capacity permits,
falling back to a pending buffer only when output is exhausted mid-emission
(rare in practice; optimized for the 98%+ case where this doesn't happen).

|pattern|: the byte sequence to match (1-32 bytes, must be non-empty).
|content|: the byte sequence to substitute (0-32 bytes, empty = deletion).

Returns IREE_STATUS_INVALID_ARGUMENT if pattern is empty or exceeds limits.
```

<a id="sym-282638"></a>

## iree_tokenizer_normalizer_sequence_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/sequence.h, строка 47 · prototype

```
iree_status_t iree_tokenizer_normalizer_sequence_allocate(iree_tokenizer_normalizer_t * const * children,iree_host_size_t child_count,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a Sequence normalizer that chains multiple child normalizers.
The sequence processes text through each child normalizer in order, piping
output from each as input to the next. This matches HuggingFace's Sequence
normalizer behavior exactly.

Operates by chaining multiple child normalizers in order, piping output from
each as input to the next. This enables composition of simple normalizers
into complex pipelines (e.g., NFC -> Lowercase -> Strip).

Processing model:

text -> [child 0] -> [child 1] -> ... -> [child n-1] -> output

The implementation uses intermediate buffering to pipe each child's output
to the next child's input in the pull-based streaming model.

The |child_count| may be 0 (empty sequence acts as identity/passthrough) and
must be at most IREE_TOKENIZER_NORMALIZER_SEQUENCE_MAX_DEPTH.

The sequence takes ownership of child normalizers on successful allocation.
Child normalizers are freed when the sequence is destroyed. On allocation
failure, the caller retains ownership of children.

Returns IREE_STATUS_INVALID_ARGUMENT if |child_count| exceeds the maximum
depth or any child pointer is NULL.
```

<a id="sym-282639"></a>

## iree_tokenizer_normalizer_strip_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/strip.h, строка 29 · prototype

```
iree_status_t iree_tokenizer_normalizer_strip_allocate(bool strip_left,bool strip_right,iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a strip normalizer that removes leading and/or trailing whitespace.

Uses Unicode White_Space property for whitespace detection, which includes:
- ASCII whitespace: space, tab, LF, VT, FF, CR (0x09-0x0D, 0x20)
- Unicode whitespace: NBSP (U+00A0), En/Em spaces (U+2000-U+200A),
ideographic space (U+3000), etc.

Parameters:
strip_left: If true, removes leading whitespace.
strip_right: If true, removes trailing whitespace.
allocator: Allocator for the normalizer.
out_normalizer: Receives the created normalizer.
```

<a id="sym-282640"></a>

## iree_tokenizer_normalizer_strip_accents_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/normalizer/strip_accents.h, строка 35 · prototype

```
iree_status_t iree_tokenizer_normalizer_strip_accents_allocate(iree_allocator_t allocator,iree_tokenizer_normalizer_t ** out_normalizer)
```

Комментарий исходника

```
Allocates a strip_accents normalizer that removes Unicode combining marks.

This normalizer does not perform NFD decomposition. It only filters
out characters in the Unicode Mark category (Mn, Mc, Me).
Precomposed characters like 'e' (U+00E9) pass through unchanged because
they are single codepoints, not base + combining mark sequences.

To strip accents from precomposed characters, chain an NFD normalizer
before this one: NFD -> StripAccents. This matches HuggingFace behavior.

Example:
Input "cafe" (composed e):     Output "cafe" (unchanged)
Input "cafe\xCC\x81" (e+mark): Output "cafe" (mark removed)

Mark categories filtered:
- Mn (Nonspacing Mark): Combining accents, diacritics
- Mc (Spacing Combining Mark): Vowel signs in Indic scripts
- Me (Enclosing Mark): Circles, squares around characters
```

<a id="sym-282641"></a>

## iree_tokenizer_postprocessor_template_total_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 78 · function

```
uint8_t iree_tokenizer_postprocessor_template_total_count(const iree_tokenizer_postprocessor_template_t * t)
```

AST · строки 78–81

```
80 Возвращает t->prefix_count + t->infix_count + t->suffix_count
```

<a id="sym-282642"></a>

## iree_tokenizer_postprocessor_supports_pair

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 119 · function

```
bool iree_tokenizer_postprocessor_supports_pair(const iree_tokenizer_postprocessor_t * postprocessor)
```

AST · строки 119–125

```
121 Возвращает iree_tokenizer_postprocessor_template_total_count( &postprocessor->pair) > 0 || postprocessor->pair.sequence_a_type_id != 0 || postprocessor->pair.sequence_b_type_id != 0
```

<a id="sym-282643"></a>

## iree_tokenizer_postprocessor_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 133 · prototype

```
iree_status_t iree_tokenizer_postprocessor_initialize(const iree_tokenizer_postprocessor_template_t * single_template,const iree_tokenizer_postprocessor_template_t * pair_template,iree_tokenizer_postprocessor_flags_t flags,iree_tokenizer_postprocessor_t * out_postprocessor)
```

Комментарий исходника

```
Initializes a postprocessor from precomputed template data.
|single_template| is required and specifies the single-sequence template.
|pair_template| is optional (NULL if pair encoding is not supported).
|flags| controls offset trimming and prefix space behavior.
Validates that total piece counts do not exceed MAX_PIECES.
The postprocessor is caller-owned storage (stack or embedded in struct).
```

<a id="sym-282644"></a>

## iree_tokenizer_postprocessor_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 141 · prototype

```
void iree_tokenizer_postprocessor_deinitialize(iree_tokenizer_postprocessor_t * postprocessor)
```

Комментарий исходника

```
Deinitializes a postprocessor. Currently a no-op (no heap resources), but
provided for API symmetry and future-proofing.
```

<a id="sym-282645"></a>

## iree_tokenizer_postprocessor_encode_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 183 · function

```
void iree_tokenizer_postprocessor_encode_state_initialize(const iree_tokenizer_postprocessor_t * postprocessor,const iree_tokenizer_postprocessor_template_t * active_template,iree_tokenizer_postprocessor_encode_state_t * out_state)
```

AST · строки 183–198

```
187 Вызывает memset(out_state, 0, sizeof(*out_state))
189 Записывает в out_state->flags значение postprocessor->flags
190 Объявляет — uint8_t total = iree_tokenizer_postprocessor_template_total_count(active_template);
192 Если (total > 0)
193   Записывает в out_state->active_template значение active_template
194   Записывает в out_state->phase значение active_template->prefix_count > 0 ? IREE_TOKENIZER_POSTPROCESSOR_PHASE_PREFIX : IREE_TOKENIZER_POSTPROCESSOR_PHASE_SEQUENCE_A
```

<a id="sym-282646"></a>

## iree_tokenizer_postprocessor_encode_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 203 · function

```
bool iree_tokenizer_postprocessor_encode_state_has_pending(const iree_tokenizer_postprocessor_encode_state_t * state)
```

AST · строки 203–207

```
205 Возвращает state->phase == IREE_TOKENIZER_POSTPROCESSOR_PHASE_PREFIX || state->phase == IREE_TOKENIZER_POSTPROCESSOR_PHASE_SUFFIX
```

<a id="sym-282647"></a>

## iree_tokenizer_postprocessor_emit_prefix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 217 · prototype

```
iree_host_size_t iree_tokenizer_postprocessor_emit_prefix(iree_tokenizer_postprocessor_encode_state_t * state,iree_tokenizer_token_output_t output,iree_host_size_t output_offset)
```

Комментарий исходника

```
Emits prefix special tokens into the output if in PREFIX phase.
Transitions to SEQUENCE_A when all prefix tokens are emitted.
No-op if the phase is not PREFIX.
Returns the number of tokens written to output.
```

<a id="sym-282648"></a>

## iree_tokenizer_postprocessor_assign_type_ids

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 224 · prototype

```
void iree_tokenizer_postprocessor_assign_type_ids(const iree_tokenizer_postprocessor_encode_state_t * state,iree_tokenizer_token_output_t output,iree_host_size_t offset,iree_host_size_t count)
```

Комментарий исходника

```
Assigns type_ids to model-produced tokens based on current sequence phase.
Uses sequence_a_type_id during SEQUENCE_A (sequence_b_type_id for future pair
encoding). No-op if type_ids output is NULL or phase is not a sequence phase.
```

<a id="sym-282649"></a>

## iree_tokenizer_postprocessor_begin_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 232 · function

```
void iree_tokenizer_postprocessor_begin_suffix(iree_tokenizer_postprocessor_encode_state_t * state)
```

AST · строки 232–239

```
234 Если (state->phase != IREE_TOKENIZER_POSTPROCESSOR_PHASE_SEQUENCE_A)
234   Завершает вызов без значения
235 Записывает в state->position значение 0
236 Записывает в state->phase значение state->active_template->suffix_count > 0 ? IREE_TOKENIZER_POSTPROCESSOR_PHASE_SUFFIX : IREE_TOKENIZER_POSTPROCESSOR_PHASE_DONE
```

<a id="sym-282650"></a>

## iree_tokenizer_postprocessor_emit_suffix

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 245 · prototype

```
iree_host_size_t iree_tokenizer_postprocessor_emit_suffix(iree_tokenizer_postprocessor_encode_state_t * state,iree_tokenizer_token_output_t output,iree_host_size_t output_offset)
```

Комментарий исходника

```
Emits suffix special tokens into the output if in SUFFIX phase.
Transitions to DONE when all suffix tokens are emitted.
No-op if the phase is not SUFFIX.
Returns the number of tokens written to output.
```

<a id="sym-282651"></a>

## iree_tokenizer_postprocessor_trim_token_offsets

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/postprocessor.h, строка 272 · prototype

```
void iree_tokenizer_postprocessor_trim_token_offsets(iree_tokenizer_postprocessor_encode_state_t * state,const iree_tokenizer_vocab_t * vocab,iree_tokenizer_token_output_t output,iree_host_size_t model_token_start,iree_host_size_t model_token_count)
```

Комментарий исходника

```
Trims leading and trailing whitespace from token offsets when
TRIM_OFFSETS is set in state->flags (ByteLevel and RoBERTa behavior).

Token offsets point into the original input text. When trim_offsets is
enabled, offsets are adjusted to exclude whitespace that was part of the
token's encoding but not its semantic content. For ByteLevel tokenizers,
the Ġ character (U+0120) represents an original space and counts as
leading whitespace for trimming purposes.

|state| provides cached TRIM_OFFSETS/ADD_PREFIX_SPACE flags and tracks
whether the first model token has been processed (for streaming).
|vocab| is required to look up token text for whitespace detection.
|output| contains the token IDs and offsets to process.
|model_token_start| is the index of the first model token (after any prefix
special tokens which have zero offsets and should not be trimmed).
|model_token_count| is the number of model-produced tokens to process.

No-op if TRIM_OFFSETS is not set in state->flags or output.token_offsets is
NULL.
```

<a id="sym-282652"></a>

## iree_tokenizer_regex_compile

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/compile.h, строка 126 · prototype

```
iree_status_t iree_tokenizer_regex_compile(iree_string_view_t pattern,iree_tokenizer_regex_compile_flags_t flags,iree_allocator_t allocator,uint8_t ** out_dfa_data,iree_host_size_t * out_dfa_size,iree_tokenizer_regex_compile_error_t * out_error)
```

Комментарий исходника

```
Compiles a regex pattern to binary DFA format.

|pattern| is the regex pattern to compile.
|flags| controls compilation behavior.
|allocator| is used to allocate the output buffer.
|out_dfa_data| receives the binary DFA data.
|out_dfa_size| receives the size of the binary data.
|out_error| receives error details on failure (optional, may be NULL).

On success, the caller owns |out_dfa_data| and must free it with
iree_tokenizer_regex_compiled_free().

Returns:
- IREE_STATUS_OK on success.
- IREE_STATUS_INVALID_ARGUMENT for syntax errors (see out_error).
- IREE_STATUS_FAILED_PRECONDITION for unsupported features.
- IREE_STATUS_RESOURCE_EXHAUSTED if DFA state limit exceeded.
```

<a id="sym-282653"></a>

## iree_tokenizer_regex_compile_and_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/compile.h, строка 150 · prototype

```
iree_status_t iree_tokenizer_regex_compile_and_load(iree_string_view_t pattern,iree_tokenizer_regex_compile_flags_t flags,iree_allocator_t allocator,iree_tokenizer_regex_dfa_t * out_dfa,uint8_t ** out_dfa_storage,iree_tokenizer_regex_compile_error_t * out_error)
```

Комментарий исходника

```
Compiles a regex pattern and loads it in one call.

This is a convenience function that compiles the pattern and immediately
loads the resulting DFA. Useful when you want to compile and use a pattern
without manually managing the intermediate binary data.

|pattern| is the regex pattern to compile.
|flags| controls compilation behavior.
|allocator| is used to allocate the DFA storage.
|out_dfa| receives the loaded DFA handle.
|out_dfa_storage| receives the underlying binary data (for cleanup).
|out_error| receives error details on failure (optional, may be NULL).

On success, the caller owns |out_dfa_storage| and must free it with
iree_tokenizer_regex_compiled_free(). The |out_dfa| points into this
storage.

Returns: Same as iree_tokenizer_regex_compile().
```

<a id="sym-282654"></a>

## iree_tokenizer_regex_stride_boring_bitmap

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 525 · function

```
const uint8_t * iree_tokenizer_regex_stride_boring_bitmap(const iree_tokenizer_regex_stride_t * stride)
```

AST · строки 525–528

```
527 Возвращает (const uint8_t*)((uintptr_t)stride + stride->boring_bitmap_offset)
```

<a id="sym-282655"></a>

## iree_tokenizer_regex_stride_is_boring

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 531 · function

```
bool iree_tokenizer_regex_stride_is_boring(const iree_tokenizer_regex_stride_t * stride,uint16_t state)
```

AST · строки 531–535

```
533 Объявляет — const uint8_t* bitmap = iree_tokenizer_regex_stride_boring_bitmap(stride);
534 Возвращает (bitmap[state / 8] & (1 << (state % 8))) != 0
```

<a id="sym-282656"></a>

## iree_tokenizer_regex_stride_self_loop_category

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 540 · function

```
uint8_t iree_tokenizer_regex_stride_self_loop_category(const iree_tokenizer_regex_stride_t * stride,uint16_t state)
```

AST · строки 540–545

```
542 Объявляет — const uint8_t* table = (const uint8_t*)((uintptr_t)stride + stride->self_loop_category_offset);
544 Возвращает table[state]
```

<a id="sym-282657"></a>

## iree_tokenizer_regex_stride_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 556 · prototype

```
iree_status_t iree_tokenizer_regex_stride_allocate(const iree_tokenizer_regex_dfa_t * dfa,iree_allocator_t allocator,iree_tokenizer_regex_stride_t ** out_stride)
```

Комментарий исходника

```
Allocates and computes stride acceleration data for a loaded DFA.

Analyzes the DFA transition table to compute byte equivalence classes,
boring state bitmap, and self-loop categories. The resulting stride is
passed to exec_feed() to accelerate ASCII-heavy execution.

|dfa| is the loaded DFA (must remain valid for the lifetime of the stride).
|allocator| is used for the single slab allocation.
|out_stride| receives the allocated stride (caller must free).
```

<a id="sym-282658"></a>

## iree_tokenizer_regex_stride_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 561 · prototype

```
void iree_tokenizer_regex_stride_free(iree_tokenizer_regex_stride_t * stride,iree_allocator_t allocator)
```

Комментарий исходника

```
Frees stride resources.
```

<a id="sym-282659"></a>

## iree_tokenizer_regex_split_creates_bpe_boundaries

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 600 · function

```
bool iree_tokenizer_regex_split_creates_bpe_boundaries(iree_tokenizer_regex_split_behavior_t behavior)
```

AST · строки 600–604

```
602 Возвращает behavior != IREE_TOKENIZER_UTIL_REGEX_SPLIT_MERGED_WITH_PREVIOUS && behavior != IREE_TOKENIZER_UTIL_REGEX_SPLIT_MERGED_WITH_NEXT
```

<a id="sym-282660"></a>

## iree_tokenizer_regex_dfa_load

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 623 · prototype

```
iree_status_t iree_tokenizer_regex_dfa_load(iree_const_byte_span_t data,iree_tokenizer_regex_dfa_t * out_dfa)
```

Комментарий исходника

```
Loads a DFA from binary data.

This is a zero-copy operation - the DFA structure points directly into the
binary data. The caller must ensure |data| remains valid for the lifetime
of |out_dfa|.

|data| is the binary DFA data (must remain valid).
|out_dfa| receives the loaded DFA handle.

Returns:
- IREE_STATUS_INVALID_ARGUMENT if data is too small or NULL.
- IREE_STATUS_FAILED_PRECONDITION if magic number is invalid.
- IREE_STATUS_UNIMPLEMENTED if version is unsupported.
```

<a id="sym-282661"></a>

## iree_tokenizer_regex_dfa_validate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 634 · prototype

```
iree_status_t iree_tokenizer_regex_dfa_validate(const iree_tokenizer_regex_dfa_t * dfa)
```

Комментарий исходника

```
Validates a loaded DFA for internal consistency.

This performs additional validation beyond load-time checks:
- Verifies accepting state count matches bitmap population count
- Checks all transitions reference valid states or NO_TRANSITION
- Validates lookahead data if present

Returns IREE_STATUS_DATA_LOSS if internal inconsistency detected.
```

<a id="sym-282662"></a>

## iree_tokenizer_regex_dfa_state_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 642 · function

```
uint16_t iree_tokenizer_regex_dfa_state_count(const iree_tokenizer_regex_dfa_t * dfa)
```

AST · строки 642–645

```
644 Возвращает dfa->header->num_states
```

<a id="sym-282663"></a>

## iree_tokenizer_regex_dfa_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 648 · function

```
iree_tokenizer_regex_dfa_flags_t iree_tokenizer_regex_dfa_flags(const iree_tokenizer_regex_dfa_t * dfa)
```

AST · строки 648–651

```
650 Возвращает dfa->header->flags
```

<a id="sym-282664"></a>

## iree_tokenizer_regex_dfa_start_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 654 · function

```
uint16_t iree_tokenizer_regex_dfa_start_state(const iree_tokenizer_regex_dfa_t * dfa)
```

AST · строки 654–657

```
656 Возвращает dfa->header->start_state
```

<a id="sym-282665"></a>

## iree_tokenizer_regex_dfa_uses_unicode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 660 · function

```
bool iree_tokenizer_regex_dfa_uses_unicode(const iree_tokenizer_regex_dfa_t * dfa)
```

AST · строки 660–663

```
662 Возвращает (dfa->header->flags & IREE_TOKENIZER_UTIL_REGEX_DFA_FLAG_UNICODE) != 0
```

<a id="sym-282666"></a>

## iree_tokenizer_regex_dfa_is_accepting

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 673 · function

```
bool iree_tokenizer_regex_dfa_is_accepting(const iree_tokenizer_regex_dfa_t * dfa,uint16_t state)
```

AST · строки 673–677

```
675 Объявляет — uint64_t word = dfa->accepting_bitmap[state / 64];
676 Возвращает (word >> (state % 64)) & 1
```

<a id="sym-282667"></a>

## iree_tokenizer_regex_dfa_step

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 695 · function

```
uint16_t iree_tokenizer_regex_dfa_step(const iree_tokenizer_regex_dfa_t * dfa,uint16_t current_state,uint32_t codepoint,uint8_t byte)
```

AST · строки 695–714

```
700 Если (dfa->num_ranges > 0)
701   Цикл — for (uint16_t i = 0; i < dfa->num_ranges; ++i)
702     Объявляет — const iree_tokenizer_regex_dfa_range_transition_t* range = &dfa->ranges[i];
704     Если (range->from_state != current_state)
704       Переходит к следующей итерации — continue;
705     Если (codepoint < range->start)
705       Переходит к следующей итерации — continue;
706     Если (codepoint <= range->end)
707       Возвращает range->target_state
713 Возвращает dfa->transitions[(iree_host_size_t)current_state * 256 + byte]
```

<a id="sym-282668"></a>

## iree_tokenizer_regex_exec_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 724 · prototype

```
void iree_tokenizer_regex_exec_initialize(iree_tokenizer_regex_exec_state_t * state,const iree_tokenizer_regex_dfa_t * dfa)
```

Комментарий исходника

```
Initializes execution state for a new matching session.

|state| is caller-owned storage for execution state (typically stack).
|dfa| is the DFA to execute (must remain valid during execution).
```

<a id="sym-282669"></a>

## iree_tokenizer_regex_exec_feed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 748 · prototype

```
iree_status_t iree_tokenizer_regex_exec_feed(const iree_tokenizer_regex_dfa_t * dfa,iree_tokenizer_regex_exec_state_t * state,iree_string_view_t chunk,iree_host_size_t base_offset,const iree_tokenizer_regex_stride_t * stride,iree_tokenizer_regex_match_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Feeds a chunk of UTF-8 text to the executor, emitting matches as found.

This implements leftmost-longest matching semantics:
- Matches start as early as possible in the text
- Among matches starting at the same position, the longest is chosen
- After a match, scanning resumes from the end of the match

Matches are emitted via |callback| with positions relative to the overall
stream (using |base_offset| + local position).

|dfa| is the DFA to execute.
|state| is the execution state (from exec_init, persists across calls).
|chunk| is UTF-8 text to process. Multi-byte sequences must not be split
across chunks (callers handle UTF-8 boundary buffering).
|base_offset| is the byte offset of this chunk in the overall stream.
|stride| is optional precomputed acceleration data (NULL to disable).
|callback| is invoked for each complete match found (may be NULL).
|user_data| is passed to the callback.

Returns status from callback if it returns non-OK.
```

<a id="sym-282670"></a>

## iree_tokenizer_regex_exec_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 767 · prototype

```
iree_status_t iree_tokenizer_regex_exec_finalize(const iree_tokenizer_regex_dfa_t * dfa,iree_tokenizer_regex_exec_state_t * state,iree_host_size_t total_length,iree_tokenizer_regex_match_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Finalizes execution, flushing any pending match at end of input.

Must be called after all chunks have been fed to ensure the final match
(if any) is emitted. After this call, the state should not be reused
without calling exec_init again.

|dfa| is the DFA that was executed.
|state| is the execution state.
|total_length| is the total length of all input fed (for match end position).
|callback| is invoked if there's a pending match (may be NULL).
|user_data| is passed to the callback.

Returns status from callback if it returns non-OK.
```

<a id="sym-282671"></a>

## iree_tokenizer_regex_exec

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 787 · prototype

```
iree_status_t iree_tokenizer_regex_exec(const iree_tokenizer_regex_dfa_t * dfa,iree_string_view_t text,iree_tokenizer_regex_match_callback_fn_t callback,void * user_data)
```

Комментарий исходника

```
Executes the DFA on complete text, emitting matches via callback.

This is a thin wrapper around init/feed/finalize for the common case
where complete text is available.

|dfa| is the DFA to execute.
|text| is the complete UTF-8 input text.
|callback| is invoked for each match (may be NULL to just validate).
|user_data| is passed to the callback.

Returns status from callback if it returns non-OK.
```

<a id="sym-282672"></a>

## iree_tokenizer_regex_count_matches

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 799 · prototype

```
iree_status_t iree_tokenizer_regex_count_matches(const iree_tokenizer_regex_dfa_t * dfa,iree_string_view_t text,iree_host_size_t * out_count)
```

Комментарий исходника

```
Counts matches without collecting them.

More efficient than exec() with a counting callback when only the count
is needed.

|dfa| is the DFA to execute.
|text| is the UTF-8 input text.
|out_count| receives the number of matches found.
```

<a id="sym-282673"></a>

## iree_tokenizer_regex_has_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 811 · prototype

```
iree_status_t iree_tokenizer_regex_has_match(const iree_tokenizer_regex_dfa_t * dfa,iree_string_view_t text,bool * out_has_match)
```

Комментарий исходника

```
Checks if the pattern matches anywhere in the text.

Short-circuits on first match - more efficient than counting when you
only need to know if any match exists.

|dfa| is the DFA to execute.
|text| is the UTF-8 input text.
|out_has_match| receives true if at least one match was found.
```

<a id="sym-282674"></a>

## iree_tokenizer_regex_dfa_binary_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/exec.h, строка 825 · function

```
iree_host_size_t iree_tokenizer_regex_dfa_binary_size(uint16_t num_states,iree_tokenizer_regex_dfa_flags_t flags,uint16_t num_ranges)
```

AST · строки 825–850

```
828 Объявляет — iree_host_size_t bitmap_qwords = iree_host_align(num_states, 64) / 64;
830 Объявляет — iree_host_size_t size = sizeof(iree_tokenizer_regex_dfa_header_t);
831 Обновляет size операцией += с (iree_host_size_t)num_states * 256 * sizeof(uint16_t)
833 Обновляет size операцией += с bitmap_qwords * sizeof(uint64_t)
834 Если (flags & IREE_TOKENIZER_UTIL_REGEX_DFA_FLAG_HAS_LOOKAHEAD)
835   Обновляет size операцией += с num_states * sizeof(iree_tokenizer_regex_lookahead_t)
837 Если (flags & IREE_TOKENIZER_UTIL_REGEX_DFA_FLAG_HAS_ANCHORS)
838   Обновляет size операцией += с 2 * bitmap_qwords * sizeof(uint64_t)
840 Если (flags & IREE_TOKENIZER_UTIL_REGEX_DFA_FLAG_HAS_BRANCHES)
842   Обновляет size операцией += с 2 * (iree_host_size_t)num_states * sizeof(uint64_t)
844 Если (flags & IREE_TOKENIZER_UTIL_REGEX_DFA_FLAG_HAS_RANGES)
846   Обновляет size операцией += с sizeof(uint32_t)
847   Обновляет size операцией += с num_ranges * sizeof(iree_tokenizer_regex_dfa_range_transition_t)
849 Возвращает size
```

<a id="sym-282675"></a>

## iree_tokenizer_regex_dfa_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/dfa.h, строка 145 · prototype

```
iree_status_t iree_tokenizer_regex_dfa_build(const iree_tokenizer_regex_nfa_t * nfa,iree_arena_allocator_t * arena,iree_tokenizer_regex_dfa_build_t * out_dfa)
```

Комментарий исходника

```
Builds a DFA from an NFA using subset construction.

|nfa| is the source NFA.
|arena| is used for all DFA allocations.
|out_dfa| receives the constructed DFA.

Returns:
- IREE_STATUS_OK on success.
- IREE_STATUS_RESOURCE_EXHAUSTED if state limit exceeded or memory fails.
```

<a id="sym-282676"></a>

## iree_tokenizer_regex_dfa_serialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/dfa.h, строка 163 · prototype

```
iree_status_t iree_tokenizer_regex_dfa_serialize(const iree_tokenizer_regex_dfa_build_t * dfa,iree_allocator_t allocator,uint8_t ** out_data,iree_host_size_t * out_size)
```

Комментарий исходника

```
Serializes a DFA to the binary format defined in exec.h.

|dfa| is the DFA to serialize.
|allocator| is used to allocate the output buffer.
|out_data| receives the serialized data.
|out_size| receives the size of serialized data.

Returns:
- IREE_STATUS_OK on success.
- IREE_STATUS_RESOURCE_EXHAUSTED if memory allocation fails.
```

<a id="sym-282677"></a>

## iree_tokenizer_regex_lexer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/lexer.h, строка 124 · prototype

```
void iree_tokenizer_regex_lexer_initialize(iree_tokenizer_regex_lexer_t * lexer,iree_string_view_t pattern)
```

Комментарий исходника

```
Initializes the lexer with the given pattern.
```

<a id="sym-282678"></a>

## iree_tokenizer_regex_lexer_peek

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/lexer.h, строка 129 · prototype

```
const iree_tokenizer_regex_token_t * iree_tokenizer_regex_lexer_peek(iree_tokenizer_regex_lexer_t * lexer)
```

Комментарий исходника

```
Peeks at the current token without consuming it.
Returns pointer to internal token; valid until next peek/advance.
```

<a id="sym-282679"></a>

## iree_tokenizer_regex_lexer_advance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/lexer.h, строка 133 · prototype

```
void iree_tokenizer_regex_lexer_advance(iree_tokenizer_regex_lexer_t * lexer)
```

Комментарий исходника

```
Advances past the current token.
```

<a id="sym-282680"></a>

## iree_tokenizer_regex_lexer_position

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/lexer.h, строка 136 · prototype

```
iree_host_size_t iree_tokenizer_regex_lexer_position(const iree_tokenizer_regex_lexer_t * lexer)
```

Комментарий исходника

```
Returns the current position in the input for error reporting.
```

<a id="sym-282681"></a>

## iree_tokenizer_regex_nfa_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/nfa.h, строка 187 · prototype

```
iree_status_t iree_tokenizer_regex_nfa_build(const iree_tokenizer_regex_ast_node_t * ast,iree_arena_allocator_t * arena,iree_tokenizer_regex_nfa_t * out_nfa)
```

Комментарий исходника

```
Builds an NFA from an AST using Thompson's construction.

|ast| is the root AST node.
|arena| is used for all NFA state allocations.
|out_nfa| receives the constructed NFA.

Returns:
- IREE_STATUS_OK on success.
- IREE_STATUS_RESOURCE_EXHAUSTED if memory allocation fails.
```

<a id="sym-282682"></a>

## iree_tokenizer_regex_parse

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/regex/internal/parser.h, строка 43 · prototype

```
iree_status_t iree_tokenizer_regex_parse(iree_string_view_t pattern,iree_arena_allocator_t * arena,iree_tokenizer_regex_ast_node_t ** out_ast,iree_tokenizer_regex_parse_error_t * out_error)
```

Комментарий исходника

```
Parses a regex pattern and returns the AST root.

|pattern| is the regex pattern string.
|arena| is used for all AST node allocations (caller manages lifetime).
|out_ast| receives the root AST node on success.
|out_error| receives error details on failure (optional, may be NULL).

Returns:
- IREE_STATUS_OK on success.
- IREE_STATUS_INVALID_ARGUMENT for syntax errors.
- IREE_STATUS_FAILED_PRECONDITION for unsupported features.
```

<a id="sym-282683"></a>

## iree_tokenizer_make_segment_output

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 60 · function

```
iree_tokenizer_segment_output_t iree_tokenizer_make_segment_output(iree_tokenizer_segment_t * values,iree_host_size_t capacity)
```

AST · строки 60–64

```
62 Объявляет — iree_tokenizer_segment_output_t output = {capacity, values};
63 Возвращает output
```

<a id="sym-282684"></a>

## iree_tokenizer_segment_output_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 68 · function

```
iree_tokenizer_segment_output_t iree_tokenizer_segment_output_empty(void)
```

AST · строки 68–71

```
69 Объявляет — iree_tokenizer_segment_output_t output = {0, NULL};
70 Возвращает output
```

<a id="sym-282685"></a>

## iree_tokenizer_segmenter_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 131 · prototype

```
void iree_tokenizer_segmenter_initialize(iree_tokenizer_segmenter_t * segmenter,const iree_tokenizer_segmenter_vtable_t * vtable,iree_host_size_t state_size)
```

Комментарий исходника

```
Initializes base segmenter fields. Called by concrete implementations
after allocating the segmenter struct.
```

<a id="sym-282686"></a>

## iree_tokenizer_segmenter_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 137 · prototype

```
void iree_tokenizer_segmenter_free(iree_tokenizer_segmenter_t * segmenter)
```

Комментарий исходника

```
Frees a segmenter. Safe to call with NULL.
```

<a id="sym-282687"></a>

## iree_tokenizer_segmenter_state_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 140 · function

```
iree_host_size_t iree_tokenizer_segmenter_state_size(const iree_tokenizer_segmenter_t * segmenter)
```

AST · строки 140–143

```
142 Возвращает segmenter->state_size
```

<a id="sym-282688"></a>

## iree_tokenizer_segmenter_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 147 · function

```
iree_status_t iree_tokenizer_segmenter_state_initialize(const iree_tokenizer_segmenter_t * segmenter,void * storage,iree_tokenizer_segmenter_state_t ** out_state)
```

Возвращает результат segmenter->vtable->state_initialize с аргументами segmenter, storage, out_state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–151

```
150 Возвращает segmenter->vtable->state_initialize(segmenter, storage, out_state)
```

<a id="sym-282689"></a>

## iree_tokenizer_segmenter_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 154 · function

```
void iree_tokenizer_segmenter_state_deinitialize(iree_tokenizer_segmenter_state_t * state)
```

AST · строки 154–159

```
156 Если (state && state->segmenter)
157   Вызывает state->segmenter->vtable->state_deinitialize(state)
```

<a id="sym-282690"></a>

## iree_tokenizer_segmenter_state_process

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 171 · function

```
iree_status_t iree_tokenizer_segmenter_state_process(iree_tokenizer_segmenter_state_t * state,iree_string_view_t input,iree_tokenizer_segment_output_t output,iree_host_size_t * out_consumed,iree_host_size_t * out_segment_count)
```

Возвращает результат state->segmenter->vtable->state_process с аргументами  state, input, output, out_consumed, out_segment_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–177

```
175 Возвращает state->segmenter->vtable->state_process( state, input, output, out_consumed, out_segment_count)
```

<a id="sym-282691"></a>

## iree_tokenizer_segmenter_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 183 · function

```
iree_status_t iree_tokenizer_segmenter_state_finalize(iree_tokenizer_segmenter_state_t * state,iree_string_view_t remaining_input,iree_tokenizer_segment_output_t output,iree_host_size_t * out_segment_count)
```

Возвращает результат state->segmenter->vtable->state_finalize с аргументами state, remaining_input, output, out_segment_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–189

```
187 Возвращает state->segmenter->vtable->state_finalize(state, remaining_input, output, out_segment_count)
```

<a id="sym-282692"></a>

## iree_tokenizer_segmenter_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 193 · function

```
bool iree_tokenizer_segmenter_state_has_pending(const iree_tokenizer_segmenter_state_t * state)
```

Возвращает результат state->segmenter->vtable->state_has_pending с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает state->segmenter->vtable->state_has_pending(state)
```

<a id="sym-282693"></a>

## iree_tokenizer_segmenter_state_flush

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter.h, строка 207 · function

```
iree_status_t iree_tokenizer_segmenter_state_flush(iree_tokenizer_segmenter_state_t * state,iree_tokenizer_segment_output_t output,iree_host_size_t * out_segment_count,iree_host_size_t * out_bytes_committed)
```

AST · строки 207–218

```
211 Если (!state->segmenter->vtable->state_flush)
212   Записывает в *out_segment_count значение 0
213   Записывает в *out_bytes_committed значение 0
214   Возвращает iree_ok_status()
216 Возвращает state->segmenter->vtable->state_flush(state, output, out_segment_count, out_bytes_committed)
```

<a id="sym-282694"></a>

## iree_tokenizer_segmenter_bert_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/bert.h, строка 40 · prototype

```
iree_status_t iree_tokenizer_segmenter_bert_allocate(iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a BERT pre-tokenizer segmenter that splits on whitespace and
isolates punctuation characters as individual segments.

Implements HuggingFace's BertPreTokenizer algorithm: split on Unicode
whitespace (removed) then isolate punctuation characters. Each punctuation
character becomes its own segment; whitespace is consumed between segments.

Punctuation is defined as ASCII punctuation (ranges 33-47, 58-64, 91-96,
123-126) OR Unicode general category P. This matches HuggingFace's
tokenizers library definition exactly.

Note: CJK character isolation is NOT part of this segmenter. CJK handling is
performed by the BertNormalizer (handle_chinese_chars=true) which wraps CJK
characters with spaces before this pre-tokenizer runs.

Example: "Hello, world!" -> segments ["Hello", ",", "world", "!"]
Example: "don't" -> ["don", "'", "t"]

Streaming Behavior:
- Decodes UTF-8 codepoints for Unicode whitespace/punctuation detection
- Emits word segments when terminated by whitespace or punctuation
- Emits punctuation characters as isolated single-codepoint segments
- Incomplete UTF-8 sequences at chunk boundaries are deferred to next call
```

<a id="sym-282695"></a>

## iree_tokenizer_segmenter_digits_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/digits.h, строка 37 · prototype

```
iree_status_t iree_tokenizer_segmenter_digits_allocate(bool individual_digits,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a digits segmenter that splits on digit boundaries.
If individual_digits is true, each digit becomes its own segment.
If false, contiguous digit sequences form a single segment.
```

<a id="sym-282696"></a>

## iree_tokenizer_segmenter_metaspace_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/metaspace.h, строка 51 · prototype

```
iree_status_t iree_tokenizer_segmenter_metaspace_allocate(uint32_t replacement_codepoint,bool split_enabled,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a Metaspace segmenter that splits on a replacement character.

The segmenter implements MergedWithNext splitting: each segment includes
the delimiter that precedes it (matching HuggingFace tokenizers behavior).

|replacement_codepoint| is the Unicode codepoint to split on.
Use 0 for default (U+2581, LOWER ONE EIGHTH BLOCK).
|split_enabled| controls splitting behavior:
true: split on delimiter (normal operation)
false: entire input is one segment (delimiter ignored)
|allocator| is used for the segmenter object allocation.
|out_segmenter| receives the allocated segmenter on success.
```

<a id="sym-282697"></a>

## iree_tokenizer_segmenter_passthrough_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/passthrough.h, строка 28 · prototype

```
iree_status_t iree_tokenizer_segmenter_passthrough_allocate(iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a passthrough segmenter that emits one segment per process() call.
For testing vtable dispatch; production uses NULL for no-op.
```

<a id="sym-282698"></a>

## iree_tokenizer_segmenter_punctuation_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/punctuation.h, строка 56 · prototype

```
iree_status_t iree_tokenizer_segmenter_punctuation_allocate(iree_tokenizer_regex_split_behavior_t behavior,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a segmenter that splits text on punctuation characters.
The |behavior| controls how punctuation matches are converted to segments.

Splits text on punctuation characters with configurable split behavior.
Unlike BertPreTokenizer, this only splits on punctuation — whitespace is
treated as regular text (included in non-punctuation segments).

Punctuation is defined as ASCII punctuation (ranges 33-47, 58-64, 91-96,
123-126) OR Unicode general category P. This matches HuggingFace's
tokenizers library definition exactly (char::is_ascii_punctuation || Unicode
P).

The behavior parameter controls how punctuation delimiters interact with
surrounding text:

ISOLATED (default): Each punctuation char is its own segment.
"Hey friend!" -> ["Hey friend", "!"]

REMOVED: Punctuation is discarded.
"Hey friend!" -> ["Hey friend"]

MERGED_WITH_PREVIOUS: Punctuation appended to preceding segment.
"a.b" -> ["a.", "b"]

MERGED_WITH_NEXT: Punctuation prepended to following segment.
"a.b" -> ["a", ".b"]

CONTIGUOUS: Consecutive punctuation chars grouped into one segment.
"a...b" -> ["a", "...", "b"]

Streaming Behavior:
- Decodes UTF-8 codepoints for Unicode punctuation detection
- Emits segments as boundaries are identified
- Incomplete UTF-8 sequences at chunk boundaries are deferred to next call
```

<a id="sym-282699"></a>

## iree::tokenizer::testing::ProcessAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 57 · prototype

```
std::vector<std::string> iree::tokenizer::testing::ProcessAndFinalize(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input,bool expect_pending_after_process)
```

Комментарий исходника

```
Processes input through segmenter and finalizes, returning all segments.
Verifies has_pending() matches |expect_pending_after_process| after process()
and returns false after finalize().
```

<a id="sym-282700"></a>

## iree::tokenizer::testing::ProcessChunkedAndFinalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 62 · prototype

```
std::vector<std::string> iree::tokenizer::testing::ProcessChunkedAndFinalize(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input,size_t chunk_size,bool expect_pending_after_process)
```

Комментарий исходника

```
Same as ProcessAndFinalize but processes input in chunks of |chunk_size|.
```

<a id="sym-282701"></a>

## iree::tokenizer::testing::ProcessChunkedAndFinalizeUtf8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 70 · prototype

```
std::vector<std::string> iree::tokenizer::testing::ProcessChunkedAndFinalizeUtf8(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input,size_t chunk_size,bool expect_pending_after_process)
```

Комментарий исходника

```
Same as ProcessChunkedAndFinalize but respects UTF-8 codepoint boundaries.
This simulates the tokenizer's behavior: chunk sizes are adjusted to avoid
splitting multi-byte UTF-8 sequences. Use this for segmenters that require
complete UTF-8 codepoints (e.g., regex-based segmenters using \p{L}).
```

<a id="sym-282702"></a>

## iree::tokenizer::testing::TestWithAllChunkSizes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 76 · prototype

```
void iree::tokenizer::testing::TestWithAllChunkSizes(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input,const std::vector<std::string> & expected_segments,bool expect_pending_after_process)
```

Комментарий исходника

```
Runs ProcessAndFinalize for all kStandardChunkSizes.
Verifies that all chunk sizes produce identical segment lists.
```

<a id="sym-282703"></a>

## iree::tokenizer::testing::TestWithAllChunkSizesUtf8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 83 · prototype

```
void iree::tokenizer::testing::TestWithAllChunkSizesUtf8(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input,const std::vector<std::string> & expected_segments,bool expect_pending_after_process)
```

Комментарий исходника

```
Same as TestWithAllChunkSizes but uses UTF-8-aware chunking.
Use this for segmenters that require complete UTF-8 codepoints.
```

<a id="sym-282704"></a>

## iree::tokenizer::testing::TestLimitedOutputCapacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 89 · prototype

```
void iree::tokenizer::testing::TestLimitedOutputCapacity(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input,const std::vector<std::string> & expected_segments)
```

Комментарий исходника

```
Tests output buffer overflow handling with capacity=1.
```

<a id="sym-282705"></a>

## iree::tokenizer::testing::TestZeroCapacityOutput

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/segmenter_test_util.h, строка 94 · prototype

```
void iree::tokenizer::testing::TestZeroCapacityOutput(iree_tokenizer_segmenter_t * segmenter,iree_string_view_t input)
```

Комментарий исходника

```
Tests that zero-capacity output produces no segments and consumes nothing.
```

<a id="sym-282706"></a>

## iree_tokenizer_segmenter_sequence_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/sequence.h, строка 58 · prototype

```
iree_status_t iree_tokenizer_segmenter_sequence_allocate(iree_tokenizer_segmenter_t * const * children,iree_host_size_t child_count,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a Sequence segmenter that chains multiple child segmenters.

The sequence processes text through each child segmenter in order, where each
child further subdivides segments from the previous stage. This matches
HuggingFace's Sequence pre-tokenizer behavior exactly.

The |child_count| must be at least 2 (the tokenizer uses single segmenters
directly rather than wrapping in a sequence) and at most
IREE_TOKENIZER_SEGMENTER_SEQUENCE_MAX_DEPTH.

The sequence takes ownership of child segmenters on successful allocation.
Child segmenters are freed when the sequence is destroyed. On allocation
failure, the caller retains ownership of children.

Returns IREE_STATUS_INVALID_ARGUMENT if |child_count| is less than 2, exceeds
the maximum depth, or any child pointer is NULL.
```

<a id="sym-282707"></a>

## iree_tokenizer_segmenter_split_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/split.h, строка 79 · prototype

```
iree_status_t iree_tokenizer_segmenter_split_allocate(iree_tokenizer_regex_dfa_t dfa,uint8_t * dfa_data,iree_tokenizer_regex_split_behavior_t behavior,bool invert,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a segmenter that splits text using a compiled regex DFA pattern.
The |dfa| handle must point into |dfa_data| as returned by the regex
compiler. Ownership of |dfa_data| transfers to the segmenter on success and
the segmenter will free it when destroyed; on failure the caller remains
responsible for freeing |dfa_data|.

The |behavior| controls how regex matches are converted to segments. With
ISOLATED behavior (GPT-2 default) each match becomes its own segment with
gaps between matches also emitted. With REMOVED behavior matches are
discarded. MERGED_WITH_PREVIOUS and MERGED_WITH_NEXT attach the matched
delimiter to the adjacent segment. CONTIGUOUS merges consecutive matches.

When |invert| is true the pattern semantics are flipped: matches become
segment boundaries rather than segment content.
```

<a id="sym-282708"></a>

## iree_tokenizer_segmenter_split_literal_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/split.h, строка 93 · prototype

```
iree_status_t iree_tokenizer_segmenter_split_literal_allocate(iree_string_view_t pattern,iree_tokenizer_regex_split_behavior_t behavior,bool invert,iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a segmenter that splits text on literal string matches.
Unlike the regex version, this uses efficient byte-by-byte substring search.
The |pattern| is copied and owned by the segmenter.

The |behavior| and |invert| flags work identically to the regex version:
- ISOLATED: Each match becomes its own segment (with gaps between)
- REMOVED: Matches are discarded, only gaps are emitted
- MERGED_WITH_PREVIOUS/NEXT: Match merges with adjacent segment
- CONTIGUOUS: Consecutive matches merge into one segment
```

<a id="sym-282709"></a>

## iree_tokenizer_segmenter_whitespace_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/segmenter/whitespace.h, строка 37 · prototype

```
iree_status_t iree_tokenizer_segmenter_whitespace_allocate(iree_allocator_t allocator,iree_tokenizer_segmenter_t ** out_segmenter)
```

Комментарий исходника

```
Allocates a whitespace segmenter that splits on whitespace boundaries.
Non-whitespace runs become segments; whitespace is consumed between them.
```

<a id="sym-282710"></a>

## iree_tokenizer_special_tokens_is_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 127 · function

```
bool iree_tokenizer_special_tokens_is_empty(const iree_tokenizer_special_tokens_t * special_tokens)
```

Результат определяет оператор == для левого операнда special_tokens->count и правого операнда 0.

AST · строки 127–130

```
129 Возвращает special_tokens->count == 0
```

<a id="sym-282711"></a>

## iree_tokenizer_special_tokens_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 135 · prototype

```
void iree_tokenizer_special_tokens_initialize(iree_tokenizer_special_tokens_t * out_special_tokens)
```

Комментарий исходника

```
Initializes an empty special tokens collection.
No allocations are made; the collection can be used immediately but will
match nothing.
```

<a id="sym-282712"></a>

## iree_tokenizer_special_tokens_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 139 · prototype

```
void iree_tokenizer_special_tokens_deinitialize(iree_tokenizer_special_tokens_t * special_tokens)
```

Комментарий исходника

```
Deinitializes a special tokens collection, freeing any allocated memory.
```

<a id="sym-282713"></a>

## iree_tokenizer_special_tokens_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 178 · prototype

```
void iree_tokenizer_special_tokens_builder_initialize(iree_allocator_t allocator,iree_tokenizer_special_tokens_builder_t * out_builder)
```

Комментарий исходника

```
Initializes a special tokens builder.
The builder must be deinitialized with _builder_deinitialize() after use.
```

<a id="sym-282714"></a>

## iree_tokenizer_special_tokens_builder_add

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 187 · prototype

```
iree_status_t iree_tokenizer_special_tokens_builder_add(iree_tokenizer_special_tokens_builder_t * builder,iree_string_view_t content,iree_tokenizer_token_id_t token_id,iree_tokenizer_special_token_flags_t flags)
```

Комментарий исходника

```
Adds a special token to the builder.
|content| is the literal token string (not NUL-terminated).
|token_id| is the vocabulary ID for this token.
|flags| controls matching behavior (lstrip/rstrip/single_word).
Tokens can be added in any order; they will be sorted during build.
```

<a id="sym-282715"></a>

## iree_tokenizer_special_tokens_builder_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 197 · prototype

```
iree_status_t iree_tokenizer_special_tokens_builder_build(iree_tokenizer_special_tokens_builder_t * builder,iree_allocator_t allocator,iree_tokenizer_special_tokens_t * out_special_tokens)
```

Комментарий исходника

```
Builds the final special tokens collection from all added tokens.
|allocator| is used for the output collection's internal allocations.
After this call, the builder can be deinitialized or reset for another build.
The output collection must be deinitialized with
_special_tokens_deinitialize().
```

<a id="sym-282716"></a>

## iree_tokenizer_special_tokens_builder_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 204 · prototype

```
void iree_tokenizer_special_tokens_builder_deinitialize(iree_tokenizer_special_tokens_builder_t * builder)
```

Комментарий исходника

```
Deinitializes the builder, freeing all internal resources.
The builder struct itself is not freed (caller owns the storage).
```

<a id="sym-282717"></a>

## iree_tokenizer_special_tokens_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 250 · prototype

```
iree_tokenizer_special_tokens_match_result_t iree_tokenizer_special_tokens_match(const iree_tokenizer_special_tokens_t * special_tokens,iree_string_view_t input,iree_host_size_t * out_length,iree_tokenizer_token_id_t * out_id,struct iree_tokenizer_special_tokens_encode_state_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-282718"></a>

## iree_tokenizer_special_tokens_safe_prefix_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 270 · function

```
iree_host_size_t iree_tokenizer_special_tokens_safe_prefix_length(const iree_tokenizer_special_tokens_t * special_tokens,iree_string_view_t input)
```

AST · строки 270–296

```
273 Если (special_tokens->count == 0)
273   Возвращает input.size
279 Если (IREE_LIKELY(special_tokens->bucket_count == 1))
280   Объявляет — uint8_t first_byte = special_tokens->buckets[0].prefix[0];
281   Объявляет — const void* found = memchr(input.data, first_byte, input.size);
282   Возвращает found ? (iree_host_size_t)((const char*)found - input.data) : input.size
289 Цикл — for (iree_host_size_t i = 0; i < input.size; ++i)
290   Если (special_tokens->first_byte_to_bucket[(uint8_t)input.data[i]] != IREE_TOKENIZER_SPECIAL_TOKENS_NO_BUCKET)
292     Возвращает i
295 Возвращает input.size
```

<a id="sym-282719"></a>

## iree_tokenizer_special_tokens_encode_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 332 · function

```
void iree_tokenizer_special_tokens_encode_state_initialize(iree_tokenizer_special_tokens_encode_state_t * out_state)
```

AST · строки 332–339

```
334 Записывает в out_state->match_position значение 0
335 Записывает в out_state->partial_token_index значение 0
336 Записывает в out_state->drain_position значение 0
337 Записывает в out_state->prev_byte_plus_one значение 0
338 Записывает в out_state->at_start_of_input значение true
```

<a id="sym-282720"></a>

## iree_tokenizer_special_tokens_encode_state_has_partial

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 342 · function

```
bool iree_tokenizer_special_tokens_encode_state_has_partial(const iree_tokenizer_special_tokens_encode_state_t * state)
```

Результат определяет оператор > для левого операнда state->match_position и правого операнда 0.

AST · строки 342–345

```
344 Возвращает state->match_position > 0
```

<a id="sym-282721"></a>

## iree_tokenizer_special_tokens_encode_state_update_prev_byte

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 349 · function

```
void iree_tokenizer_special_tokens_encode_state_update_prev_byte(iree_tokenizer_special_tokens_encode_state_t * state,uint8_t byte)
```

AST · строки 349–353

```
351 Записывает в state->prev_byte_plus_one значение byte + 1
352 Записывает в state->at_start_of_input значение false
```

<a id="sym-282722"></a>

## iree_tokenizer_is_word_boundary_byte

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 357 · function

```
bool iree_tokenizer_is_word_boundary_byte(uint8_t byte)
```

AST · строки 357–367

```
359 Если (byte <= 0x20)
359   Возвращает true
363 Возвращает (byte >= 0x21 && byte <= 0x2F) || // !"#$%&'()*+,-./ (byte >= 0x3A && byte <= 0x40) || // :;<=>?@ (byte >= 0x5B && byte <= 0x60) || // [\]^_` (byte >= 0x7B && byte <= 0x7E)
```

<a id="sym-282723"></a>

## iree_tokenizer_special_tokens_encode_state_get_partial

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 373 · prototype

```
iree_host_size_t iree_tokenizer_special_tokens_encode_state_get_partial(const iree_tokenizer_special_tokens_encode_state_t * state,const iree_tokenizer_special_tokens_t * special_tokens,uint8_t * out_buffer)
```

Комментарий исходника

```
Gets the partial match prefix bytes for reconstruction on match failure.
Returns the number of bytes written to |out_buffer|.
|out_buffer| must have at least |state->match_position| bytes available.
Only valid when has_partial() returns true.
```

<a id="sym-282724"></a>

## iree_tokenizer_special_tokens_encode_state_clear_partial

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/special_tokens.h, строка 378 · function

```
void iree_tokenizer_special_tokens_encode_state_clear_partial(iree_tokenizer_special_tokens_encode_state_t * state)
```

AST · строки 378–382

```
380 Записывает в state->match_position значение 0
381 Записывает в state->drain_position значение 0
```

<a id="sym-282725"></a>

## iree_tokenizer_fuzz_load_or_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/fuzzing_util.h, строка 62 · prototype

```
iree_status_t iree_tokenizer_fuzz_load_or_build(int * argc,char *** argv,iree_tokenizer_t ** out_tokenizer,int32_t * out_vocab_size)
```

Комментарий исходника

```
Loads a tokenizer for fuzzing, either from a JSON file or by building a
dummy. Scans |*argv| for custom flags, parses them, and removes them so
libfuzzer never sees them.

Custom flags:
--tokenizer_json=<path>  Load HuggingFace tokenizer.json from file.
--track_offsets           Enable offset tracking during encode.

When --tokenizer_json is absent, builds a complete dummy tokenizer with:
- 256 byte-level tokens (IDs 0-255)
- 8 multi-character tokens (IDs 256-263)
- Special tokens: UNK=0, BOS=1, EOS=2
- Whitespace segmenter
- BPE model with FUSE_UNK (no merges, character-level)
- Byte-level decoder

|out_vocab_size| receives the vocab capacity (max_token_id + 1). May be NULL
if the caller doesn't need it.
```

<a id="sym-282726"></a>

## iree_tokenizer_fuzz_track_offsets

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/fuzzing_util.h, строка 68 · prototype

```
bool iree_tokenizer_fuzz_track_offsets(void)
```

Комментарий исходника

```
Returns true if --track_offsets was passed. Only valid after
iree_tokenizer_fuzz_load_or_build has been called.
```

<a id="sym-282727"></a>

## iree::tokenizer::testing::ScopedResource::ScopedResource

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 37 · prototype

```
iree::tokenizer::testing::ScopedResource::ScopedResource()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-282728"></a>

## iree::tokenizer::testing::ScopedResource::ScopedResource

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 38 · function

```
iree::tokenizer::testing::ScopedResource::ScopedResource(T * pointer)
```

AST · строки 38–38

```
38 Инициализирует — : pointer_(pointer)
38 Пустое тело функции.
```

<a id="sym-282729"></a>

## iree::tokenizer::testing::ScopedResource::~ScopedResource

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 39 · function

```
iree::tokenizer::testing::ScopedResource::~ScopedResource()
```

Передаёт управление FreeFn с аргументами pointer_. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает FreeFn(pointer_)
```

<a id="sym-282730"></a>

## iree::tokenizer::testing::ScopedResource::ScopedResource

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 41 · function

```
iree::tokenizer::testing::ScopedResource::ScopedResource(ScopedResource && other)
```

AST · строки 41–42

```
42 Инициализирует — : pointer_(std::exchange(other.pointer_, nullptr))
42 Пустое тело функции.
```

<a id="sym-282731"></a>

## iree::tokenizer::testing::ScopedResource::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 43 · function

```
ScopedResource & iree::tokenizer::testing::ScopedResource::operator =(ScopedResource && other)
```

Границы Ctags · строки 43–49

```
44 Если (this != &other)
45   Вызывает FreeFn(pointer_)
46   Записывает в pointer_ значение std::exchange(other.pointer_, nullptr)
48 Возвращает *this
```

<a id="sym-282732"></a>

## iree::tokenizer::testing::ScopedResource::ScopedResource

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 51 · prototype

```
iree::tokenizer::testing::ScopedResource::ScopedResource(const ScopedResource &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282733"></a>

## iree::tokenizer::testing::ScopedResource::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 52 · prototype

```
ScopedResource & iree::tokenizer::testing::ScopedResource::operator =(const ScopedResource &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282734"></a>

## iree::tokenizer::testing::ScopedResource::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 54 · function

```
T * iree::tokenizer::testing::ScopedResource::get() const
```

AST · строки 54–54

```
54 Возвращает pointer_
```

<a id="sym-282735"></a>

## iree::tokenizer::testing::ScopedResource::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 55 · function

```
T * iree::tokenizer::testing::ScopedResource::operator ->() const
```

AST · строки 55–55

```
55 Возвращает pointer_
```

<a id="sym-282736"></a>

## iree::tokenizer::testing::ScopedResource::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 56 · function

```
iree::tokenizer::testing::ScopedResource::operator bool() const
```

Результат определяет оператор != для левого операнда pointer_ и правого операнда nullptr.

Границы Ctags · строки 56–56

```
56 Возвращает pointer_ != nullptr
```

<a id="sym-282737"></a>

## iree::tokenizer::testing::ScopedResource::release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 58 · function

```
T * iree::tokenizer::testing::ScopedResource::release()
```

Возвращает результат std::exchange с аргументами pointer_, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает std::exchange(pointer_, nullptr)
```

<a id="sym-282738"></a>

## iree::tokenizer::testing::ScopedResource::put

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 62 · function

```
T ** iree::tokenizer::testing::ScopedResource::put()
```

AST · строки 62–66

```
63 Вызывает FreeFn(pointer_)
64 Записывает в pointer_ значение nullptr
65 Возвращает &pointer_
```

<a id="sym-282739"></a>

## iree::tokenizer::testing::ScopedState::ScopedState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 99 · function

```
iree::tokenizer::testing::ScopedState::ScopedState(ComponentT * component)
```

AST · строки 99–104

```
99 Инициализирует — : component_(component)
100 Вызывает IREE_ASSERT_ARGUMENT(component)
101 Объявляет — iree_host_size_t state_size = SizeFn(component);
102 Вызывает storage_.resize(state_size)
103 Вызывает IREE_CHECK_OK(InitFn(component, storage_.data(), &state_))
```

<a id="sym-282740"></a>

## iree::tokenizer::testing::ScopedState::~ScopedState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 106 · function

```
iree::tokenizer::testing::ScopedState::~ScopedState()
```

AST · строки 106–110

```
107 Если (state_)
108   Вызывает DeinitFn(state_)
```

<a id="sym-282741"></a>

## iree::tokenizer::testing::ScopedState::ScopedState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 112 · prototype

```
iree::tokenizer::testing::ScopedState::ScopedState(const ScopedState &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282742"></a>

## iree::tokenizer::testing::ScopedState::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 113 · prototype

```
ScopedState & iree::tokenizer::testing::ScopedState::operator =(const ScopedState &)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282743"></a>

## iree::tokenizer::testing::ScopedState::ScopedState

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 114 · prototype

```
iree::tokenizer::testing::ScopedState::ScopedState(ScopedState &&)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282744"></a>

## iree::tokenizer::testing::ScopedState::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 115 · prototype

```
ScopedState & iree::tokenizer::testing::ScopedState::operator =(ScopedState &&)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282745"></a>

## iree::tokenizer::testing::ScopedState::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 117 · function

```
StateT * iree::tokenizer::testing::ScopedState::get()
```

AST · строки 117–117

```
117 Возвращает state_
```

<a id="sym-282746"></a>

## iree::tokenizer::testing::ScopedState::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/testing/scoped_resource.h, строка 120 · function

```
void iree::tokenizer::testing::ScopedState::Reset()
```

AST · строки 120–125

```
121 Если (state_)
122   Вызывает DeinitFn(state_)
124 Вызывает IREE_CHECK_OK(InitFn(component_, storage_.data(), &state_))
```

<a id="sym-282747"></a>

## iree_tokenizer_offset_run_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 131 · function

```
iree_tokenizer_offset_run_list_t iree_tokenizer_offset_run_list_empty(void)
```

AST · строки 131–134

```
132 Объявляет — iree_tokenizer_offset_run_list_t list = {0, NULL};
133 Возвращает list
```

<a id="sym-282748"></a>

## iree_tokenizer_builder_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 221 · prototype

```
void iree_tokenizer_builder_initialize(iree_allocator_t allocator,iree_tokenizer_builder_t * out_builder)
```

Комментарий исходника

```
Initializes a builder (stack-allocated by caller).
```

<a id="sym-282749"></a>

## iree_tokenizer_builder_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 227 · prototype

```
void iree_tokenizer_builder_deinitialize(iree_tokenizer_builder_t * builder)
```

Комментарий исходника

```
Cleans up builder state.
No-op if build() succeeded (ownership transferred).
Frees partial state if build() was never called or failed.
```

<a id="sym-282750"></a>

## iree_tokenizer_builder_set_normalizer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 231 · prototype

```
void iree_tokenizer_builder_set_normalizer(iree_tokenizer_builder_t * builder,iree_tokenizer_normalizer_t * normalizer)
```

Комментарий исходника

```
Sets the normalizer for the tokenizer. Transfers ownership to the builder.
Optional - if not set, input is copied directly to the transform buffer.
```

<a id="sym-282751"></a>

## iree_tokenizer_builder_set_segmenter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 236 · prototype

```
void iree_tokenizer_builder_set_segmenter(iree_tokenizer_builder_t * builder,iree_tokenizer_segmenter_t * segmenter)
```

Комментарий исходника

```
Sets the segmenter for the tokenizer. Transfers ownership to the builder.
Required - must be set before build().
```

<a id="sym-282752"></a>

## iree_tokenizer_builder_set_model

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 241 · prototype

```
void iree_tokenizer_builder_set_model(iree_tokenizer_builder_t * builder,iree_tokenizer_model_t * model)
```

Комментарий исходника

```
Sets the model for the tokenizer. Transfers ownership to the builder.
Required - must be set before build().
```

<a id="sym-282753"></a>

## iree_tokenizer_builder_set_decoder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 246 · prototype

```
void iree_tokenizer_builder_set_decoder(iree_tokenizer_builder_t * builder,iree_tokenizer_decoder_t * decoder)
```

Комментарий исходника

```
Sets the decoder for the tokenizer. Transfers ownership to the builder.
Optional - if not set, decode operations will fail.
```

<a id="sym-282754"></a>

## iree_tokenizer_builder_set_postprocessor

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 252 · prototype

```
void iree_tokenizer_builder_set_postprocessor(iree_tokenizer_builder_t * builder,iree_tokenizer_postprocessor_t postprocessor)
```

Комментарий исходника

```
Sets the post-processor for the tokenizer. Copies the value into the builder.
Optional - if not set (zero-initialized), postprocessor operations are no-ops
and no special tokens are inserted during encoding.
```

<a id="sym-282755"></a>

## iree_tokenizer_builder_set_special_tokens

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 260 · prototype

```
void iree_tokenizer_builder_set_special_tokens(iree_tokenizer_builder_t * builder,iree_tokenizer_special_tokens_t * special_tokens)
```

Комментарий исходника

```
Sets the special tokens collection for pre-normalization matching.
Moves ownership of the collection's slab into the builder. After this call,
|special_tokens| is left in an empty state and should not be deinitialized.
Optional - if not set (zero-initialized), no special token matching occurs.
```

<a id="sym-282756"></a>

## iree_tokenizer_builder_set_special_tokens_post_norm

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 270 · prototype

```
void iree_tokenizer_builder_set_special_tokens_post_norm(iree_tokenizer_builder_t * builder,iree_tokenizer_special_tokens_t * special_tokens)
```

Комментарий исходника

```
Sets the special tokens collection for post-normalization matching.
These tokens have normalized=true in HuggingFace and are matched after the
normalizer transforms the input. Moves ownership of the collection's slab
into the builder. After this call, |special_tokens| is left in an empty
state and should not be deinitialized.
Optional - if not set (zero-initialized), no post-norm matching occurs.
```

<a id="sym-282757"></a>

## iree_tokenizer_builder_set_vocab

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 277 · prototype

```
void iree_tokenizer_builder_set_vocab(iree_tokenizer_builder_t * builder,iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Sets the vocabulary for the tokenizer. Transfers ownership to the builder.
Required when using models that need vocabulary lookup (BPE, WordPiece, etc).
The vocab must outlive the model as the model references but does not own it.
```

<a id="sym-282758"></a>

## iree_tokenizer_builder_set_string_batch_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 284 · prototype

```
void iree_tokenizer_builder_set_string_batch_size(iree_tokenizer_builder_t * builder,iree_host_size_t batch_size)
```

Комментарий исходника

```
Sets the string batch size for decode operations.
This controls how many token strings are looked up from vocab before feeding
to the decoder. Larger values (up to a few hundred) improve throughput by
amortizing vtable call overhead.
```

<a id="sym-282759"></a>

## iree_tokenizer_builder_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 290 · prototype

```
iree_status_t iree_tokenizer_builder_build(iree_tokenizer_builder_t * builder,iree_tokenizer_t ** out_tokenizer)
```

Комментарий исходника

```
Builds a tokenizer from the builder.
Transfers ownership of all components from builder to tokenizer.
Builder becomes empty after successful build.
```

<a id="sym-282760"></a>

## iree_tokenizer_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 298 · prototype

```
void iree_tokenizer_free(iree_tokenizer_t * tokenizer)
```

Комментарий исходника

```
Frees a tokenizer and all owned components.
```

<a id="sym-282761"></a>

## iree_tokenizer_vocab

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 302 · prototype

```
const iree_tokenizer_vocab_t * iree_tokenizer_vocab(const iree_tokenizer_t * tokenizer)
```

Комментарий исходника

```
Returns the vocabulary owned by the tokenizer.
The returned pointer is valid for the lifetime of the tokenizer.
```

<a id="sym-282762"></a>

## iree_tokenizer_model_type_name

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 307 · prototype

```
iree_string_view_t iree_tokenizer_model_type_name(const iree_tokenizer_t * tokenizer)
```

Комментарий исходника

```
Returns the human-readable model type name (e.g., "BPE").
The returned string_view is valid for the lifetime of the tokenizer.
```

<a id="sym-282763"></a>

## iree_tokenizer_encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 333 · prototype

```
iree_status_t iree_tokenizer_encode(const iree_tokenizer_t * tokenizer,iree_string_view_t text,iree_tokenizer_encode_flags_t flags,iree_tokenizer_token_output_t output,iree_allocator_t allocator,iree_host_size_t * out_token_count)
```

Комментарий исходника

```
Encodes |text| to token IDs using |tokenizer|. This is a convenience wrapper
around the streaming encode API equivalent to: initialize -> feed(text) ->
finalize -> deinitialize.

|flags| controls encoding behavior:
IREE_TOKENIZER_ENCODE_FLAG_ADD_SPECIAL_TOKENS: wraps output with
prefix/suffix special tokens (BOS, EOS, CLS, SEP) per the postprocessor.
AT_INPUT_START and TRACK_OFFSETS (when output.token_offsets is non-NULL) are
set automatically.

Tokens are written to |output|. If output.token_offsets is non-NULL, byte
ranges mapping each token back to the original input are also written. The
actual number of tokens produced is returned in |out_token_count|.

|allocator| is used for temporary state storage during encoding and is
released before return.

Returns IREE_STATUS_RESOURCE_EXHAUSTED if the output would exceed
output.capacity. Callers can retry with a larger buffer.
```

<a id="sym-282764"></a>

## iree_tokenizer_decode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 354 · prototype

```
iree_status_t iree_tokenizer_decode(const iree_tokenizer_t * tokenizer,iree_tokenizer_token_id_list_t tokens,iree_tokenizer_decode_flags_t flags,iree_mutable_string_view_t text_output,iree_allocator_t allocator,iree_host_size_t * out_text_length)
```

Комментарий исходника

```
Decodes |tokens| to text using |tokenizer|.

|flags| controls decode behavior. SKIP_SPECIAL_TOKENS causes tokens with the
SPECIAL attribute to produce no output (matching HuggingFace's default).

Up to |text_output.size| bytes will be written to |text_output.data|. The
output is raw UTF-8 bytes and is not NUL-terminated. The actual number of
bytes produced is returned in |out_text_length|.

|allocator| is used for temporary state storage during decoding and is
released before return.

Returns IREE_STATUS_RESOURCE_EXHAUSTED if the output would exceed
text_output.size. Callers can retry with a larger buffer.
```

<a id="sym-282765"></a>

## iree_tokenizer_encode_batch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 395 · prototype

```
iree_status_t iree_tokenizer_encode_batch(const iree_tokenizer_t * tokenizer,iree_tokenizer_encode_batch_item_t * items,iree_host_size_t item_count,iree_tokenizer_encode_flags_t flags,iree_byte_span_t state_storage,iree_byte_span_t transform_buffer,iree_tokenizer_offset_run_list_t offset_runs)
```

Комментарий исходника

```
Encodes multiple text items in a single call, reusing internal state and
scratch buffers across items for efficiency.

|flags| controls encoding behavior (same as iree_tokenizer_encode).
AT_INPUT_START and TRACK_OFFSETS are set automatically per-item.

Caller provides |state_storage| (at least encode_state_calculate_size bytes)
and |transform_buffer| for scratch space. For offset tracking across all
items, provide |offset_runs| storage; otherwise pass an empty list.

Each item in |items| must have valid text and output.token_ids pointer. If
any item's output.token_offsets is non-NULL, offset tracking is enabled for
that item (requires offset_runs to have sufficient capacity).

On success, each item's out_token_count is set to the number of tokens
produced. Returns IREE_STATUS_RESOURCE_EXHAUSTED if any item's output would
exceed its output.capacity; in this case, processing stops at the failing
item and prior items retain their results.
```

<a id="sym-282766"></a>

## iree_tokenizer_decode_batch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 427 · prototype

```
iree_status_t iree_tokenizer_decode_batch(const iree_tokenizer_t * tokenizer,iree_tokenizer_decode_batch_item_t * items,iree_host_size_t item_count,iree_tokenizer_decode_flags_t flags,iree_byte_span_t state_storage)
```

Комментарий исходника

```
Decodes multiple token sequences in a single call, reusing internal state
across items for efficiency.

|flags| controls decode behavior (same as iree_tokenizer_decode).

Caller provides |state_storage| (at least decode_state_calculate_size bytes).
Each item in |items| must have valid tokens (or empty if no tokens) and a
valid text_output buffer with capacity in text_output.size.

On success, each item's out_text_length is set to the number of bytes
produced. Returns IREE_STATUS_RESOURCE_EXHAUSTED if any item's output would
exceed its text_output.size; in this case, processing stops at the failing
item and prior items retain their results.
```

<a id="sym-282767"></a>

## iree_tokenizer_encode_state_calculate_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 440 · prototype

```
iree_status_t iree_tokenizer_encode_state_calculate_size(const iree_tokenizer_t * tokenizer,iree_host_size_t * out_size)
```

Комментарий исходника

```
Calculates the number of bytes required for encode state storage. Callers
must allocate at least this many bytes and pass them to
iree_tokenizer_encode_state_initialize.
Returns IREE_STATUS_OUT_OF_RANGE on overflow.
```

<a id="sym-282768"></a>

## iree_tokenizer_transform_buffer_recommended_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 458 · function

```
iree_host_size_t iree_tokenizer_transform_buffer_recommended_size(iree_host_size_t text_size)
```

AST · строки 458–477

```
461 Объявляет — iree_host_size_t expanded = text_size <= IREE_TOKENIZER_TRANSFORM_BUFFER_MAX_SIZE / IREE_TOKENIZER_TRANSFORM_BUFFER_EXPANSION_FACTOR ? text_size * IREE_TOKENIZER_TRANSFORM_BUFFER_EXPANSION_FACTOR : IREE_TOKENIZER_TRANSFORM_BUFFER_MAX_SIZE;
467 Если (expanded < IREE_TOKENIZER_TRANSFORM_BUFFER_MIN_SIZE)
468   Записывает в expanded значение IREE_TOKENIZER_TRANSFORM_BUFFER_MIN_SIZE
471 Объявляет — iree_host_size_t size = iree_host_size_next_power_of_two(expanded);
473 Если (size > IREE_TOKENIZER_TRANSFORM_BUFFER_MAX_SIZE)
474   Записывает в size значение IREE_TOKENIZER_TRANSFORM_BUFFER_MAX_SIZE
476 Возвращает size
```

<a id="sym-282769"></a>

## iree_tokenizer_transform_buffer_oneshot_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 484 · function

```
iree_host_size_t iree_tokenizer_transform_buffer_oneshot_size(iree_host_size_t text_size)
```

AST · строки 484–494

```
486 Объявляет — iree_host_size_t expanded = text_size <= SIZE_MAX / IREE_TOKENIZER_TRANSFORM_BUFFER_EXPANSION_FACTOR ? text_size * IREE_TOKENIZER_TRANSFORM_BUFFER_EXPANSION_FACTOR : SIZE_MAX;
490 Если (expanded < IREE_TOKENIZER_TRANSFORM_BUFFER_MIN_SIZE)
491   Записывает в expanded значение IREE_TOKENIZER_TRANSFORM_BUFFER_MIN_SIZE
493 Возвращает iree_host_size_next_power_of_two(expanded)
```

<a id="sym-282770"></a>

## iree_tokenizer_encode_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 508 · prototype

```
iree_status_t iree_tokenizer_encode_state_initialize(const iree_tokenizer_t * tokenizer,iree_byte_span_t state_storage,iree_byte_span_t transform_buffer,iree_tokenizer_offset_run_list_t offset_runs,iree_tokenizer_encode_flags_t flags,iree_tokenizer_encode_state_t ** out_state)
```

Комментарий исходника

```
Initializes encode state for streaming tokenization. The |tokenizer| must
outlive the state.

Caller provides |state_storage| (at least calculate_size bytes) and
|transform_buffer| for scratch space during normalization. For offset
tracking, provide |offset_runs| storage and set
IREE_TOKENIZER_ENCODE_FLAG_TRACK_OFFSETS in |flags|; otherwise pass an empty
list.

The initialized state is returned in |out_state|. The state does not own the
storage buffers; the caller is responsible for keeping them valid until
deinitialize is called.
```

<a id="sym-282771"></a>

## iree_tokenizer_encode_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 517 · prototype

```
void iree_tokenizer_encode_state_deinitialize(iree_tokenizer_encode_state_t * state)
```

Комментарий исходника

```
Cleans up encode state. Does not free |state_storage| or other buffers
provided at initialization as the caller owns them.
```

<a id="sym-282772"></a>

## iree_tokenizer_encode_state_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 526 · prototype

```
void iree_tokenizer_encode_state_reset(iree_tokenizer_encode_state_t * state,iree_tokenizer_encode_flags_t flags)
```

Комментарий исходника

```
Resets encode state for reuse with a new input, preserving the existing
storage layout. This is more efficient than deinitialize+initialize when
processing multiple inputs with the same tokenizer and buffers.

|flags| can change between resets (e.g., different offset tracking per item).
The transform_buffer and offset_runs remain as set during initialization.
```

<a id="sym-282773"></a>

## iree_tokenizer_encode_state_has_pending

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 533 · prototype

```
bool iree_tokenizer_encode_state_has_pending(const iree_tokenizer_encode_state_t * state)
```

Комментарий исходника

```
Returns true if the encode state has pending data that would produce tokens
on finalize. Useful for determining whether to call finalize or whether the
state is "clean" after processing. This is a lightweight query that does not
modify state.
```

<a id="sym-282774"></a>

## iree_tokenizer_encode_state_feed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 554 · prototype

```
iree_status_t iree_tokenizer_encode_state_feed(iree_tokenizer_encode_state_t * state,iree_string_view_t chunk,iree_tokenizer_token_output_t output,iree_host_size_t * out_bytes_consumed,iree_host_size_t * out_token_count)
```

Комментарий исходника

```
Feeds an input |chunk| to the encoder. Tokens that can be definitively
produced are written to |output|. Additional tokens may be produced by
subsequent feed calls or by finalize once all input has been provided.

Pull-based model: Output buffer capacity drives processing. The encoder
pulls data through the pipeline (normalizer → segmenter → model) to
fill the output buffer. Processing stops when output is full or input
is exhausted.

Returns:
- |out_bytes_consumed|: Bytes consumed from |chunk|. May be less than
chunk.size if internal buffers (transform_buffer) fill up. Caller should
retry with remaining bytes: chunk.data + *out_bytes_consumed.
- |out_token_count|: Tokens written to |output|.

The function always makes progress if possible: it will consume input
and/or produce tokens. Returns iree_ok_status() even if not all input
was consumed (check out_bytes_consumed).
```

<a id="sym-282775"></a>

## iree_tokenizer_encode_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 565 · prototype

```
iree_status_t iree_tokenizer_encode_state_finalize(iree_tokenizer_encode_state_t * state,iree_tokenizer_token_output_t output,iree_host_size_t * out_token_count)
```

Комментарий исходника

```
Finalizes encoding by flushing any buffered data through the pipeline. Must
be called after all input chunks have been fed. Any remaining tokens are
written to |output|.

Returns the number of tokens written in |out_token_count|. Returns
IREE_STATUS_RESOURCE_EXHAUSTED if the output would exceed output.capacity.
```

<a id="sym-282776"></a>

## iree_tokenizer_decode_state_calculate_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 583 · prototype

```
iree_status_t iree_tokenizer_decode_state_calculate_size(const iree_tokenizer_t * tokenizer,iree_host_size_t * out_size)
```

Комментарий исходника

```
Calculates the number of bytes required for decode state storage. Callers
must allocate at least this many bytes and pass them to
iree_tokenizer_decode_state_initialize.
Returns IREE_STATUS_OUT_OF_RANGE on overflow.
```

<a id="sym-282777"></a>

## iree_tokenizer_decode_state_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 596 · prototype

```
iree_status_t iree_tokenizer_decode_state_initialize(const iree_tokenizer_t * tokenizer,iree_tokenizer_decode_flags_t flags,iree_byte_span_t state_storage,iree_tokenizer_decode_state_t ** out_state)
```

Комментарий исходника

```
Initializes decode state for streaming detokenization. The |tokenizer| must
outlive the state.

|flags| controls decode behavior (e.g., SKIP_SPECIAL_TOKENS). Flags are
stored in the state and apply to all subsequent feed() calls.

Caller provides |state_storage| (at least calculate_size bytes). The
initialized state is returned in |out_state|. The state does not own the
storage buffer; the caller is responsible for keeping it valid until
deinitialize is called.
```

<a id="sym-282778"></a>

## iree_tokenizer_decode_state_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 602 · prototype

```
void iree_tokenizer_decode_state_deinitialize(iree_tokenizer_decode_state_t * state)
```

Комментарий исходника

```
Cleans up decode state. Does not free |state_storage| provided at
initialization as the caller owns it.
```

<a id="sym-282779"></a>

## iree_tokenizer_decode_state_feed

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 625 · prototype

```
iree_status_t iree_tokenizer_decode_state_feed(iree_tokenizer_decode_state_t * state,iree_tokenizer_token_id_list_t tokens,iree_mutable_string_view_t text_output,iree_host_size_t * out_tokens_consumed,iree_host_size_t * out_text_length)
```

Комментарий исходника

```
Feeds |tokens| to the decoder. Text that can be definitively produced is
written to |text_output| as raw UTF-8 bytes (not NUL-terminated). Additional
text may be produced by subsequent feed calls or by finalize once all tokens
have been provided.

Pull-based model: Output buffer capacity drives processing. The decoder
pulls tokens through the pipeline to fill the text output. Processing
stops when output is full or tokens are exhausted.

Returns iree_ok_status() always (errors are only from internal pipeline
failures). Progress is indicated by the output parameters:
- |out_tokens_consumed|: Tokens consumed from |tokens|. May be less than
tokens.count if text output fills up. Caller should retry with remaining
tokens: tokens.values + *out_tokens_consumed.
- |out_text_length|: Bytes written to |text_output|.

Zero-progress case: If both out_tokens_consumed and out_text_length are 0,
the output buffer is genuinely exhausted (the next token's text does not fit
in |text_output|). Callers must check for this to avoid infinite loops.
Provide a larger output buffer or consume the already-written text.
```

<a id="sym-282780"></a>

## iree_tokenizer_decode_state_finalize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer.h, строка 636 · prototype

```
iree_status_t iree_tokenizer_decode_state_finalize(iree_tokenizer_decode_state_t * state,iree_mutable_string_view_t text_output,iree_host_size_t * out_text_length)
```

Комментарий исходника

```
Finalizes decoding by flushing any buffered data through the pipeline. Must
be called after all tokens have been fed. Any remaining text is written to
|text_output| as raw UTF-8 bytes (not NUL-terminated).

Returns the number of bytes written in |out_text_length|. Returns
IREE_STATUS_RESOURCE_EXHAUSTED if the output would exceed text_output.size.
```

<a id="sym-282781"></a>

## iree::tokenizer::testing::TokenizerDeleter::operator ()

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 33 · function

```
void iree::tokenizer::testing::TokenizerDeleter::operator ()(iree_tokenizer_t * t) const
```

Передаёт управление iree_tokenizer_free с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает iree_tokenizer_free(t)
```

<a id="sym-282782"></a>

## iree::tokenizer::testing::BuildTokenizerOr

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 37 · function

```
iree::StatusOr<TokenizerPtr> iree::tokenizer::testing::BuildTokenizerOr(iree_tokenizer_builder_t * builder)
```

AST · строки 37–46

```
39 Объявляет — iree_tokenizer_t* tokenizer = nullptr;
40 Объявляет — iree_status_t status = iree_tokenizer_builder_build(builder, &tokenizer);
41 Вызывает iree_tokenizer_builder_deinitialize(builder)
42 Если (!iree_status_is_ok(status))
43   Возвращает iree::Status(std::move(status))
45 Возвращает TokenizerPtr(tokenizer)
```

<a id="sym-282783"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 54 · function

```
iree::tokenizer::testing::ScopedVocabBuilder::ScopedVocabBuilder(iree_host_size_t capacity=64)
```

AST · строки 54–58

```
55 Инициализирует — : vocab_builder_(nullptr), built_(false)
56 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_allocate( capacity, iree_allocator_system(), &vocab_builder_))
```

<a id="sym-282784"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::~ScopedVocabBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 60 · function

```
iree::tokenizer::testing::ScopedVocabBuilder::~ScopedVocabBuilder()
```

AST · строки 60–64

```
61 Если (vocab_builder_ && !built_)
62   Вызывает iree_tokenizer_vocab_builder_free(vocab_builder_)
```

<a id="sym-282785"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddToken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 66 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddToken(iree_tokenizer_token_id_t id,const char * text,iree_tokenizer_token_attr_t attrs=IREE_TOKENIZER_TOKEN_ATTR_NONE)
```

AST · строки 66–71

```
69 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_add_token_with_id( vocab_builder_, id, iree_make_cstring_view(text), 0.0f, attrs))
```

<a id="sym-282786"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddTokenWithScore

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 74 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddTokenWithScore(iree_tokenizer_token_id_t id,const char * text,float score,iree_tokenizer_token_attr_t attrs=IREE_TOKENIZER_TOKEN_ATTR_NONE)
```

AST · строки 74–79

```
77 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_add_token_with_id( vocab_builder_, id, iree_make_cstring_view(text), score, attrs))
```

<a id="sym-282787"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::AddMerge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 81 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::AddMerge(iree_tokenizer_token_id_t left,iree_tokenizer_token_id_t right)
```

AST · строки 81–85

```
83 Вызывает IREE_CHECK_OK( iree_tokenizer_vocab_builder_add_merge(vocab_builder_, left, right))
```

<a id="sym-282788"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::SetSpecialToken

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 88 · function

```
void iree::tokenizer::testing::ScopedVocabBuilder::SetSpecialToken(iree_tokenizer_special_token_t type,int32_t id)
```

AST · строки 88–91

```
89 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_set_special_token(vocab_builder_, type, id))
```

<a id="sym-282789"></a>

## iree::tokenizer::testing::ScopedVocabBuilder::Build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 95 · function

```
ScopedVocab iree::tokenizer::testing::ScopedVocabBuilder::Build()
```

AST · строки 95–100

```
96 Объявляет — iree_tokenizer_vocab_t* vocab = nullptr;
97 Вызывает IREE_CHECK_OK(iree_tokenizer_vocab_builder_build(vocab_builder_, &vocab))
98 Записывает в built_ значение true
99 Возвращает ScopedVocab(vocab)
```

<a id="sym-282790"></a>

## iree::tokenizer::testing::ScopedBuilder::ScopedBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 110 · function

```
iree::tokenizer::testing::ScopedBuilder::ScopedBuilder()
```

AST · строки 110–112

```
111 Вызывает iree_tokenizer_builder_initialize(iree_allocator_system(), &builder_)
```

<a id="sym-282791"></a>

## iree::tokenizer::testing::ScopedBuilder::~ScopedBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 113 · function

```
iree::tokenizer::testing::ScopedBuilder::~ScopedBuilder()
```

Передаёт управление iree_tokenizer_builder_deinitialize с аргументами &builder_. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает iree_tokenizer_builder_deinitialize(&builder_)
```

<a id="sym-282792"></a>

## iree::tokenizer::testing::ScopedBuilder::ScopedBuilder

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 115 · prototype

```
iree::tokenizer::testing::ScopedBuilder::ScopedBuilder(const ScopedBuilder &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282793"></a>

## iree::tokenizer::testing::ScopedBuilder::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 116 · prototype

```
ScopedBuilder & iree::tokenizer::testing::ScopedBuilder::operator =(const ScopedBuilder &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282794"></a>

## iree::tokenizer::testing::ScopedBuilder::get

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 118 · function

```
iree_tokenizer_builder_t * iree::tokenizer::testing::ScopedBuilder::get()
```

Применяет унарный оператор & к builder_ и возвращает результат.

AST · строки 118–118

```
118 Возвращает &builder_
```

<a id="sym-282795"></a>

## iree::tokenizer::testing::CreateBPEModel

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 131 · function

```
iree_tokenizer_model_t * iree::tokenizer::testing::CreateBPEModel(const iree_tokenizer_vocab_t * vocab,iree_tokenizer_bpe_flags_t flags=IREE_TOKENIZER_BPE_FLAG_NONE)
```

AST · строки 131–138

```
134 Объявляет — iree_tokenizer_model_t* model = nullptr;
135 Вызывает IREE_CHECK_OK(iree_tokenizer_bpe_model_allocate( vocab, flags, iree_allocator_system(), &model))
137 Возвращает model
```

<a id="sym-282796"></a>

## iree::tokenizer::testing::CreateBPEModelIgnoreMerges

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 143 · function

```
iree_tokenizer_model_t * iree::tokenizer::testing::CreateBPEModelIgnoreMerges(const iree_tokenizer_vocab_t * vocab)
```

Возвращает результат CreateBPEModel с аргументами vocab, IREE_TOKENIZER_BPE_FLAG_IGNORE_MERGES. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает CreateBPEModel(vocab, IREE_TOKENIZER_BPE_FLAG_IGNORE_MERGES)
```

<a id="sym-282797"></a>

## iree::tokenizer::testing::CreateWhitespaceSegmenter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 149 · function

```
iree_tokenizer_segmenter_t * iree::tokenizer::testing::CreateWhitespaceSegmenter()
```

AST · строки 149–154

```
150 Объявляет — iree_tokenizer_segmenter_t* segmenter = nullptr;
151 Вызывает IREE_CHECK_OK(iree_tokenizer_segmenter_whitespace_allocate( iree_allocator_system(), &segmenter))
153 Возвращает segmenter
```

<a id="sym-282798"></a>

## iree::tokenizer::testing::CreateWordPieceModel

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 161 · function

```
iree_tokenizer_model_t * iree::tokenizer::testing::CreateWordPieceModel(const iree_tokenizer_vocab_t * vocab,iree_string_view_t continuing_subword_prefix=IREE_SV ("##"),iree_host_size_t max_input_chars_per_word=200,iree_tokenizer_wordpiece_flags_t flags=IREE_TOKENIZER_WORDPIECE_FLAG_NONE)
```

AST · строки 161–172

```
167 Объявляет — iree_tokenizer_model_t* model = nullptr;
168 Вызывает IREE_CHECK_OK(iree_tokenizer_wordpiece_model_allocate( vocab, continuing_subword_prefix, max_input_chars_per_word, flags, iree_allocator_system(), &model))
171 Возвращает model
```

<a id="sym-282799"></a>

## iree::tokenizer::testing::CreateBertNormalizer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 178 · function

```
iree_tokenizer_normalizer_t * iree::tokenizer::testing::CreateBertNormalizer(iree_tokenizer_bert_normalizer_flags_t flags=IREE_TOKENIZER_BERT_NORMALIZER_FLAG_DEFAULT)
```

AST · строки 178–185

```
181 Объявляет — iree_tokenizer_normalizer_t* normalizer = nullptr;
182 Вызывает IREE_CHECK_OK(iree_tokenizer_normalizer_bert_allocate( flags, iree_allocator_system(), &normalizer))
184 Возвращает normalizer
```

<a id="sym-282800"></a>

## iree::tokenizer::testing::CreateBertSegmenter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 188 · function

```
iree_tokenizer_segmenter_t * iree::tokenizer::testing::CreateBertSegmenter()
```

AST · строки 188–193

```
189 Объявляет — iree_tokenizer_segmenter_t* segmenter = nullptr;
190 Вызывает IREE_CHECK_OK(iree_tokenizer_segmenter_bert_allocate(iree_allocator_system(), &segmenter))
192 Возвращает segmenter
```

<a id="sym-282801"></a>

## iree::tokenizer::testing::CreatePunctuationSegmenter

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 196 · function

```
iree_tokenizer_segmenter_t * iree::tokenizer::testing::CreatePunctuationSegmenter(iree_tokenizer_regex_split_behavior_t behavior=IREE_TOKENIZER_UTIL_REGEX_SPLIT_ISOLATED)
```

AST · строки 196–203

```
199 Объявляет — iree_tokenizer_segmenter_t* segmenter = nullptr;
200 Вызывает IREE_CHECK_OK(iree_tokenizer_segmenter_punctuation_allocate( behavior, iree_allocator_system(), &segmenter))
202 Возвращает segmenter
```

<a id="sym-282802"></a>

## iree::tokenizer::testing::BuildTokenizer

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 206 · function

```
iree_tokenizer_t * iree::tokenizer::testing::BuildTokenizer(iree_tokenizer_builder_t * builder)
```

AST · строки 206–215

```
208 Объявляет — iree_tokenizer_t* tokenizer = nullptr;
209 Объявляет — iree_status_t status = iree_tokenizer_builder_build(builder, &tokenizer);
210 Если (!iree_status_is_ok(status))
211   Вызывает iree_status_free(status)
212   Возвращает nullptr
214 Возвращает tokenizer
```

<a id="sym-282803"></a>

## iree::tokenizer::testing::Encode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 218 · function

```
std::vector<iree_tokenizer_token_id_t> iree::tokenizer::testing::Encode(iree_tokenizer_t * tokenizer,const char * text)
```

AST · строки 218–236

```
220 Объявляет — std::vector<iree_tokenizer_token_id_t> token_ids(256);
221 Объявляет — iree_host_size_t token_count = 0;
223 Объявляет — iree_status_t status = iree_tokenizer_encode( tokenizer, iree_make_cstring_view(text), IREE_TOKENIZER_ENCODE_FLAG_NONE, iree_tokenizer_make_token_output(token_ids.data(), NULL, NULL, token_ids.size()), iree_allocator_system(), &token_count);
229 Если (!iree_status_is_ok(status))
230   Вызывает iree_status_free(status)
231   Возвращает {}
234 Вызывает token_ids.resize(token_count)
235 Возвращает token_ids
```

<a id="sym-282804"></a>

## iree::tokenizer::testing::EncodeStateStorage::~EncodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 244 · function

```
iree::tokenizer::testing::EncodeStateStorage::~EncodeStateStorage()
```

AST · строки 244–248

```
245 Если (state_)
246   Вызывает iree_tokenizer_encode_state_deinitialize(state_)
```

<a id="sym-282805"></a>

## iree::tokenizer::testing::EncodeStateStorage::EncodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 250 · function

```
iree::tokenizer::testing::EncodeStateStorage::EncodeStateStorage(EncodeStateStorage && other)
```

AST · строки 250–256

```
251 Инициализирует — : storage_(std::move(other.storage_)), transform_buffer_(std::move(other.transform_buffer_)), offset_runs_(std::move(other.offset_runs_)), state_(other.state_)
255 Записывает в other.state_ значение nullptr
```

<a id="sym-282806"></a>

## iree::tokenizer::testing::EncodeStateStorage::state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 258 · function

```
iree_tokenizer_encode_state_t * iree::tokenizer::testing::EncodeStateStorage::state() const
```

AST · строки 258–258

```
258 Возвращает state_
```

<a id="sym-282807"></a>

## iree::tokenizer::testing::EncodeStateStorage::Allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 260 · function

```
iree::StatusOr<EncodeStateStorage> iree::tokenizer::testing::EncodeStateStorage::Allocate(const iree_tokenizer_t * tokenizer,iree_host_size_t transform_buffer_capacity,iree_host_size_t offset_run_capacity,iree_tokenizer_encode_flags_t flags)
```

AST · строки 260–287

```
265 Объявляет — EncodeStateStorage storage;
266 Вызывает storage.transform_buffer_.resize(transform_buffer_capacity)
267 Вызывает storage.offset_runs_.resize(offset_run_capacity)
269 Объявляет — iree_host_size_t state_size = 0;
270 Вызывает IREE_RETURN_IF_ERROR( iree_tokenizer_encode_state_calculate_size(tokenizer, &state_size))
272 Вызывает storage.storage_.resize(state_size)
274 Объявляет — iree_tokenizer_offset_run_list_t offset_runs = { /*.capacity=*/storage.offset_runs_.size(), /*.values=*/storage.offset_runs_.empty() ? nullptr : storage.offset_runs_.data(), };
279 Вызывает IREE_RETURN_IF_ERROR(iree_tokenizer_encode_state_initialize( tokenizer, iree_make_byte_span(storage.storage_.data(), storage.storage_.size()), iree_make_byte_span(storage.transform_buffer_.data(), storage.transform_buffer_.size()), offset_runs, flags, &storage.state_))
286 Возвращает storage
```

<a id="sym-282808"></a>

## iree::tokenizer::testing::EncodeStateStorage::EncodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 289 · prototype

```
iree::tokenizer::testing::EncodeStateStorage::EncodeStateStorage(const EncodeStateStorage &)
```

Явное объявление · строки 289–289

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282809"></a>

## iree::tokenizer::testing::EncodeStateStorage::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 290 · prototype

```
EncodeStateStorage & iree::tokenizer::testing::EncodeStateStorage::operator =(const EncodeStateStorage &)
```

Явное объявление · строки 290–290

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282810"></a>

## iree::tokenizer::testing::EncodeStateStorage::EncodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 293 · prototype

```
iree::tokenizer::testing::EncodeStateStorage::EncodeStateStorage()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-282811"></a>

## iree::tokenizer::testing::DecodeStateStorage::~DecodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 303 · function

```
iree::tokenizer::testing::DecodeStateStorage::~DecodeStateStorage()
```

AST · строки 303–307

```
304 Если (state_)
305   Вызывает iree_tokenizer_decode_state_deinitialize(state_)
```

<a id="sym-282812"></a>

## iree::tokenizer::testing::DecodeStateStorage::DecodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 309 · function

```
iree::tokenizer::testing::DecodeStateStorage::DecodeStateStorage(DecodeStateStorage && other)
```

AST · строки 309–312

```
310 Инициализирует — : storage_(std::move(other.storage_)), state_(other.state_)
311 Записывает в other.state_ значение nullptr
```

<a id="sym-282813"></a>

## iree::tokenizer::testing::DecodeStateStorage::state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 314 · function

```
iree_tokenizer_decode_state_t * iree::tokenizer::testing::DecodeStateStorage::state() const
```

AST · строки 314–314

```
314 Возвращает state_
```

<a id="sym-282814"></a>

## iree::tokenizer::testing::DecodeStateStorage::Allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 316 · function

```
iree::StatusOr<DecodeStateStorage> iree::tokenizer::testing::DecodeStateStorage::Allocate(const iree_tokenizer_t * tokenizer,iree_tokenizer_decode_flags_t flags=IREE_TOKENIZER_DECODE_FLAG_NONE)
```

AST · строки 316–332

```
319 Объявляет — DecodeStateStorage storage;
321 Объявляет — iree_host_size_t state_size = 0;
322 Вызывает IREE_RETURN_IF_ERROR( iree_tokenizer_decode_state_calculate_size(tokenizer, &state_size))
324 Вызывает storage.storage_.resize(state_size)
326 Вызывает IREE_RETURN_IF_ERROR(iree_tokenizer_decode_state_initialize( tokenizer, flags, iree_make_byte_span(storage.storage_.data(), storage.storage_.size()), &storage.state_))
331 Возвращает storage
```

<a id="sym-282815"></a>

## iree::tokenizer::testing::DecodeStateStorage::DecodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 334 · prototype

```
iree::tokenizer::testing::DecodeStateStorage::DecodeStateStorage(const DecodeStateStorage &)
```

Явное объявление · строки 334–334

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-282816"></a>

## iree::tokenizer::testing::DecodeStateStorage::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 335 · prototype

```
DecodeStateStorage & iree::tokenizer::testing::DecodeStateStorage::operator =(const DecodeStateStorage &)
```

Явное объявление · строки 335–335

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-282817"></a>

## iree::tokenizer::testing::DecodeStateStorage::DecodeStateStorage

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 338 · prototype

```
iree::tokenizer::testing::DecodeStateStorage::DecodeStateStorage()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-282818"></a>

## iree::tokenizer::testing::Decode

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/tokenizer_test_util.h, строка 346 · function

```
iree::StatusOr<std::string> iree::tokenizer::testing::Decode(iree_tokenizer_t * tokenizer,const std::vector<int32_t> & token_ids,iree_tokenizer_decode_flags_t flags=IREE_TOKENIZER_DECODE_FLAG_NONE)
```

AST с фрагментами · строки 346–381

```
349 Фрагмент с неоднозначным синтаксисом — IREE_ASSIGN_OR_RETURN(auto state, DecodeStateStorage::Allocate(tokenizer, flags))
350 Операция — ;
352 Объявляет — std::vector<char> output(token_ids.size() * 32 + 256);
353 Объявляет — iree_host_size_t tokens_consumed = 0;
354 Объявляет — iree_host_size_t text_length = 0;
356 Объявляет — iree_tokenizer_token_id_list_t id_list = { /*.count=*/token_ids.size(), /*.values=*/token_ids.data(), };
360 Вызывает IREE_RETURN_IF_ERROR(iree_tokenizer_decode_state_feed( state.state(), id_list, iree_make_mutable_string_view(output.data(), output.size()), &tokens_consumed, &text_length))
365 Если (tokens_consumed != token_ids.size())
366   Возвращает iree_make_status(IREE_STATUS_RESOURCE_EXHAUSTED, "only consumed %" PRIhsz " of %" PRIhsz " tokens", tokens_consumed, (iree_host_size_t)token_ids.size())
373 Объявляет — iree_host_size_t finalize_length = 0;
374 Вызывает IREE_RETURN_IF_ERROR(iree_tokenizer_decode_state_finalize( state.state(), iree_make_mutable_string_view(output.data() + text_length, output.size() - text_length), &finalize_length))
380 Возвращает std::string(output.data(), text_length + finalize_length)
```

<a id="sym-282819"></a>

## iree_tokenizer_token_id_list_empty

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/types.h, строка 46 · function

```
iree_tokenizer_token_id_list_t iree_tokenizer_token_id_list_empty(void)
```

AST · строки 46–50

```
48 Объявляет — iree_tokenizer_token_id_list_t list = {0, NULL};
49 Возвращает list
```

<a id="sym-282820"></a>

## iree_tokenizer_make_token_id_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/types.h, строка 53 · function

```
iree_tokenizer_token_id_list_t iree_tokenizer_make_token_id_list(const iree_tokenizer_token_id_t * values,iree_host_size_t count)
```

AST · строки 53–57

```
55 Объявляет — iree_tokenizer_token_id_list_t list = {count, values};
56 Возвращает list
```

<a id="sym-282821"></a>

## iree_tokenizer_make_token_output

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/types.h, строка 94 · function

```
iree_tokenizer_token_output_t iree_tokenizer_make_token_output(iree_tokenizer_token_id_t * token_ids,iree_tokenizer_offset_t * token_offsets,uint8_t * type_ids,iree_host_size_t capacity)
```

AST · строки 94–101

```
98 Объявляет — iree_tokenizer_token_output_t output = {capacity, token_ids, token_offsets, type_ids};
100 Возвращает output
```

<a id="sym-282822"></a>

## iree_tokenizer_special_ids_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/token.h, строка 92 · function

```
iree_tokenizer_special_ids_t iree_tokenizer_special_ids_none(void)
```

AST · строки 92–96

```
94 Объявляет — iree_tokenizer_special_ids_t ids = {-1, -1, -1, -1, -1, -1, -1};
95 Возвращает ids
```

<a id="sym-282823"></a>

## iree_tokenizer_vocab_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 41 · prototype

```
int32_t iree_tokenizer_vocab_lookup(const iree_tokenizer_vocab_t * vocab,iree_string_view_t text)
```

Комментарий исходника

```
Looks up a string in the vocabulary.
Returns the token ID if found, or -1 if not found.
```

<a id="sym-282824"></a>

## iree_tokenizer_vocab_token_text

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 46 · prototype

```
iree_string_view_t iree_tokenizer_vocab_token_text(const iree_tokenizer_vocab_t * vocab,int32_t token_id)
```

Комментарий исходника

```
Returns the text for a token ID.
Returns an empty string view if token_id is out of range.
```

<a id="sym-282825"></a>

## iree_tokenizer_vocab_token_score

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 51 · prototype

```
float iree_tokenizer_vocab_token_score(const iree_tokenizer_vocab_t * vocab,int32_t token_id)
```

Комментарий исходника

```
Returns the score for a token ID (BPE priority, 0.0 for unscored).
Returns 0.0 if token_id is out of range.
```

<a id="sym-282826"></a>

## iree_tokenizer_vocab_token_attrs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 56 · prototype

```
iree_tokenizer_token_attr_t iree_tokenizer_vocab_token_attrs(const iree_tokenizer_vocab_t * vocab,int32_t token_id)
```

Комментарий исходника

```
Returns the attributes for a token ID.
Returns ATTR_NONE if token_id is out of range.
```

<a id="sym-282827"></a>

## iree_tokenizer_vocab_capacity

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 63 · prototype

```
iree_host_size_t iree_tokenizer_vocab_capacity(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the capacity of the vocabulary (max_token_id + 1).
This is the size of the token array, suitable for bounds checking and
iteration. For sparse vocabularies, this may be larger than the actual
token count due to gap slots marked ATTR_UNUSED.
```

<a id="sym-282828"></a>

## iree_tokenizer_vocab_token_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 68 · prototype

```
iree_host_size_t iree_tokenizer_vocab_token_count(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the number of active tokens in the vocabulary.
For sparse vocabularies, this excludes gap slots (ATTR_UNUSED entries).
```

<a id="sym-282829"></a>

## iree_tokenizer_vocab_tokens

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 75 · prototype

```
const iree_tokenizer_token_t * iree_tokenizer_vocab_tokens(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the token array for building index structures (trie, etc.).
The returned pointer is valid for the lifetime of the vocab.
Models that need to build their own index structures (e.g., BPE trie for
greedy encoding) use these accessors rather than depending on vocab_internal.
```

<a id="sym-282830"></a>

## iree_tokenizer_vocab_special_ids

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 79 · prototype

```
iree_tokenizer_special_ids_t iree_tokenizer_vocab_special_ids(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the special token IDs for the vocabulary.
```

<a id="sym-282831"></a>

## iree_tokenizer_vocab_merge_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 83 · prototype

```
iree_host_size_t iree_tokenizer_vocab_merge_count(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the number of BPE merge rules (0 for non-BPE vocabs).
```

<a id="sym-282832"></a>

## iree_tokenizer_vocab_string_table

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 88 · prototype

```
iree_const_byte_span_t iree_tokenizer_vocab_string_table(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the string table as a byte span for building index structures.
The returned span is valid for the lifetime of the vocab.
```

<a id="sym-282833"></a>

## iree_tokenizer_vocab_merge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 93 · prototype

```
iree_tokenizer_merge_t iree_tokenizer_vocab_merge(const iree_tokenizer_vocab_t * vocab,iree_host_size_t rank)
```

Комментарий исходника

```
Returns a merge rule by rank (0 = highest priority).
Returns {0, 0} if rank is out of range or vocab has no merges.
```

<a id="sym-282834"></a>

## iree_tokenizer_vocab_max_token_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 99 · prototype

```
iree_host_size_t iree_tokenizer_vocab_max_token_length(const iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Returns the maximum token text length in bytes.
This is the longest string_length across all tokens in the vocabulary.
Useful for buffer sizing (e.g., BPE sliding window bounds).
```

<a id="sym-282835"></a>

## iree_tokenizer_vocab_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab.h, строка 107 · prototype

```
void iree_tokenizer_vocab_free(iree_tokenizer_vocab_t * vocab)
```

Комментарий исходника

```
Frees a vocabulary.

Note: This is typically called by iree_tokenizer_free() when the tokenizer
owns the vocab. Direct calls are only needed when a vocab is created but
not transferred to a tokenizer (e.g., on error paths before allocation).
```

<a id="sym-282836"></a>

## iree_tokenizer_vocab_builder_allocate

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 43 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_allocate(iree_host_size_t capacity_hint,iree_allocator_t allocator,iree_tokenizer_vocab_builder_t ** out_builder)
```

Комментарий исходника

```
Allocates an empty vocab builder.

|capacity_hint| pre-sizes internal arrays to avoid reallocation during
token addition. Use 0 if the final size is unknown.
|allocator| is used for all allocations during building.
|out_builder| receives the allocated builder on success.
```

<a id="sym-282837"></a>

## iree_tokenizer_vocab_builder_add_token

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 55 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_add_token(iree_tokenizer_vocab_builder_t * builder,iree_string_view_t text,float score,iree_tokenizer_token_attr_t attrs)
```

Комментарий исходника

```
Adds a token to the vocabulary with implicit sequential ID.

Tokens are assigned IDs in the order added (0, 1, 2, ...).
Use this for sources where tokens are already ordered by ID.

|text| is the token string (copied into the builder's string table).
|score| is the BPE priority score (use 0.0 for WordPiece/unscored).
|attrs| are attribute flags for the token.
```

<a id="sym-282838"></a>

## iree_tokenizer_vocab_builder_add_token_with_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 69 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_add_token_with_id(iree_tokenizer_vocab_builder_t * builder,int32_t token_id,iree_string_view_t text,float score,iree_tokenizer_token_attr_t attrs)
```

Комментарий исходника

```
Adds a token with an explicit ID (for out-of-order insertion).

Use this when importing from sources where tokens aren't ordered by ID
(e.g., JSON objects). Can be mixed freely with add_token() - the builder
automatically sorts tokens by ID during build() when explicit IDs are used.

|token_id| is the target ID for this token.
|text| is the token string (copied into the builder's string table).
|score| is the BPE priority score (use 0.0 for WordPiece/unscored).
|attrs| are attribute flags for the token.
```

<a id="sym-282839"></a>

## iree_tokenizer_vocab_builder_set_special_token

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 80 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_set_special_token(iree_tokenizer_vocab_builder_t * builder,iree_tokenizer_special_token_t type,int32_t token_id)
```

Комментарий исходника

```
Sets a special token ID.

Can be called anytime before build(). Multiple calls for the same type
will overwrite the previous value.

|type| identifies which special token (UNK, BOS, EOS, etc.).
|token_id| is the ID of the token to mark as special (-1 to clear).
```

<a id="sym-282840"></a>

## iree_tokenizer_vocab_builder_add_token_attrs

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 94 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_add_token_attrs(iree_tokenizer_vocab_builder_t * builder,int32_t token_id,iree_tokenizer_token_attr_t attrs)
```

Комментарий исходника

```
Sets attributes on an existing token by ID.

Use this to update attributes on a token that was already added.
This is useful for fallback special token detection where the token is
added first and then later discovered to be a special token.

|token_id| is the target ID of the token to update.
|attrs| are attribute flags to OR into the token's existing attributes.

Returns NOT_FOUND if the token ID hasn't been added to the builder yet.
```

<a id="sym-282841"></a>

## iree_tokenizer_vocab_builder_ensure_token

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 112 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_ensure_token(iree_tokenizer_vocab_builder_t * builder,int32_t token_id,iree_string_view_t text,float score,iree_tokenizer_token_attr_t attrs)
```

Комментарий исходника

```
Ensures a token exists with the given ID and attributes.

This is an "upsert" operation:
- If the token ID already exists: ORs in |attrs| to existing attributes.
- If the token ID doesn't exist: inserts with given |text|, |score|, |attrs|.

Use this when merging tokens from multiple sources where some tokens may
already exist in the vocabulary (e.g., special tokens that may or may not
overlap with the base vocabulary).

|token_id| is the target ID for this token.
|text| is the token string (only used if inserting; copied into string
table). |score| is the BPE priority score (only used if inserting). |attrs|
are attribute flags to set/add on the token.
```

<a id="sym-282842"></a>

## iree_tokenizer_vocab_builder_add_merge

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 124 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_add_merge(iree_tokenizer_vocab_builder_t * builder,uint32_t left_id,uint32_t right_id)
```

Комментарий исходника

```
Adds a BPE merge rule.

Merges are stored in the order added (rank order). Index 0 = highest
priority merge (applied first during encoding).

|left_id| and |right_id| are the token IDs to merge. The result token ID
is implicitly determined by the vocabulary (the token whose text is the
concatenation of left and right).
```

<a id="sym-282843"></a>

## iree_tokenizer_vocab_builder_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 134 · prototype

```
iree_status_t iree_tokenizer_vocab_builder_build(iree_tokenizer_vocab_builder_t * builder,iree_tokenizer_vocab_t ** out_vocab)
```

Комментарий исходника

```
Finalizes the vocabulary and transfers ownership.

This consumes the builder: the builder is freed and must not be used after
this call. On failure, the builder is also freed.

|out_vocab| receives the constructed vocabulary on success.
```

<a id="sym-282844"></a>

## iree_tokenizer_vocab_builder_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_builder.h, строка 142 · prototype

```
void iree_tokenizer_vocab_builder_free(iree_tokenizer_vocab_builder_t * builder)
```

Комментарий исходника

```
Frees a builder without building a vocabulary.

Only call this if build() will not be called (e.g., on error during token
addition). After build() is called, the builder is already freed.
```

<a id="sym-282845"></a>

## iree_tokenizer_vocab_hash_storage_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_hash.h, строка 37 · prototype

```
iree_status_t iree_tokenizer_vocab_hash_storage_size(iree_host_size_t token_count,uint8_t load_percent,iree_host_size_t * out_size)
```

Комментарий исходника

```
Calculates the storage size required for a hash table.
Returns IREE_STATUS_OUT_OF_RANGE if size calculation overflows.
```

<a id="sym-282846"></a>

## iree_tokenizer_vocab_hash_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_hash.h, строка 45 · prototype

```
void iree_tokenizer_vocab_hash_initialize(const iree_tokenizer_token_t * tokens,iree_host_size_t token_count,iree_const_byte_span_t string_table,uint8_t load_percent,iree_tokenizer_vocab_hash_t * out_hash)
```

Комментарий исходника

```
Initializes a hash table in pre-allocated storage.
|out_hash| must point to storage of at least the size returned by
iree_tokenizer_vocab_hash_storage_size.
The hash table references but does not own |tokens| and |string_table|.
```

<a id="sym-282847"></a>

## iree_tokenizer_vocab_hash_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_hash.h, строка 51 · prototype

```
void iree_tokenizer_vocab_hash_deinitialize(iree_tokenizer_vocab_hash_t * hash)
```

Комментарий исходника

```
Deinitializes a hash table.
```

<a id="sym-282848"></a>

## iree_tokenizer_vocab_hash_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_hash.h, строка 65 · prototype

```
iree_status_t iree_tokenizer_vocab_hash_build(const iree_tokenizer_token_t * tokens,iree_host_size_t token_count,iree_const_byte_span_t string_table,uint8_t load_percent,iree_allocator_t allocator,iree_tokenizer_vocab_hash_t ** out_hash)
```

Комментарий исходника

```
Builds an immutable hash table from token array and string table.

The hash table references but does not own |tokens| and |string_table|.
These must remain valid for the lifetime of the hash table.

|tokens| is the array of token entries.
|token_count| is the number of tokens in the array.
|string_table| contains the UTF-8 string data referenced by tokens.
|load_percent| is the target load factor (1-100). Use
IREE_TOKENIZER_VOCAB_HASH_DEFAULT_LOAD_PERCENT for typical usage.
|allocator| is used for hash table storage allocation.
|out_hash| receives the built hash table on success.
```

<a id="sym-282849"></a>

## iree_tokenizer_vocab_hash_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_hash.h, строка 71 · prototype

```
void iree_tokenizer_vocab_hash_free(iree_tokenizer_vocab_hash_t * hash)
```

Комментарий исходника

```
Frees a hash table built by iree_tokenizer_vocab_hash_build.
```

<a id="sym-282850"></a>

## iree_tokenizer_vocab_hash_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_hash.h, строка 75 · prototype

```
int32_t iree_tokenizer_vocab_hash_lookup(const iree_tokenizer_vocab_hash_t * hash,iree_string_view_t text)
```

Комментарий исходника

```
Looks up a string in the hash table.
Returns the token ID if found, or -1 if not found.
```

<a id="sym-282851"></a>

## iree_tokenizer_merge_hash_result_none

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 34 · function

```
iree_tokenizer_merge_hash_result_t iree_tokenizer_merge_hash_result_none(void)
```

AST · строки 34–37

```
35 Объявляет — iree_tokenizer_merge_hash_result_t result = {UINT32_MAX, -1};
36 Возвращает result
```

<a id="sym-282852"></a>

## iree_tokenizer_merge_hash_result_is_valid

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 40 · function

```
bool iree_tokenizer_merge_hash_result_is_valid(iree_tokenizer_merge_hash_result_t result)
```

Результат определяет оператор != для левого операнда result.rank и правого операнда UINT32_MAX.

AST · строки 40–43

```
42 Возвращает result.rank != UINT32_MAX
```

<a id="sym-282853"></a>

## iree_tokenizer_vocab_merge_hash_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 84 · prototype

```
iree_status_t iree_tokenizer_vocab_merge_hash_build(const struct iree_tokenizer_vocab_t * vocab,iree_allocator_t allocator,iree_tokenizer_vocab_merge_hash_t ** out_hash)
```

Комментарий исходника

```
Builds a merge hash table from a vocabulary's merge rules.
The vocab's merges are stored in rank order where index 0 is the highest
priority merge. The result token for each merge is looked up from the vocab.
```

<a id="sym-282854"></a>

## iree_tokenizer_merge_hash_pack_key

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 89 · function

```
uint64_t iree_tokenizer_merge_hash_pack_key(int32_t left_id,int32_t right_id)
```

AST · строки 89–92

```
91 Возвращает ((uint64_t)(uint32_t)left_id << 32) | (uint64_t)(uint32_t)right_id
```

<a id="sym-282855"></a>

## iree_tokenizer_merge_hash_fn

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 97 · function

```
iree_host_size_t iree_tokenizer_merge_hash_fn(uint64_t key)
```

AST · строки 97–105

```
98 Объявляет — uint64_t x = key;
99 Обновляет x операцией ^= с x >> 33
100 Обновляет x операцией *= с 0xff51afd7ed558ccdULL
101 Обновляет x операцией ^= с x >> 33
102 Обновляет x операцией *= с 0xc4ceb9fe1a85ec53ULL
103 Обновляет x операцией ^= с x >> 33
104 Возвращает (iree_host_size_t)x
```

<a id="sym-282856"></a>

## iree_tokenizer_vocab_merge_hash_lookup

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 111 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE iree_tokenizer_merge_hash_result_t iree_tokenizer_vocab_merge_hash_lookup(const iree_tokenizer_vocab_merge_hash_t * hash,int32_t left_token_id,int32_t right_token_id)
```

AST · строки 111–136

```
114 Если (!hash || hash->capacity == 0)
115   Возвращает iree_tokenizer_merge_hash_result_none()
118 Объявляет — uint64_t key = iree_tokenizer_merge_hash_pack_key(left_token_id, right_token_id);
120 Объявляет — iree_host_size_t mask = hash->capacity - 1;
121 Объявляет — iree_host_size_t index = iree_tokenizer_merge_hash_fn(key) & mask;
124 Цикл с условием — while (hash->entries[index].key != IREE_TOKENIZER_MERGE_HASH_EMPTY_KEY)
125   Если (hash->entries[index].key == key)
126     Объявляет — iree_tokenizer_merge_hash_result_t result = { hash->entries[index].rank, hash->entries[index].result_id, };
130     Возвращает result
132   Записывает в index значение (index + 1) & mask
135 Возвращает iree_tokenizer_merge_hash_result_none()
```

<a id="sym-282857"></a>

## iree_tokenizer_vocab_merge_hash_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_merge_hash.h, строка 139 · prototype

```
void iree_tokenizer_vocab_merge_hash_free(iree_tokenizer_vocab_merge_hash_t * hash)
```

Комментарий исходника

```
Frees a merge hash table and all associated memory.
```

<a id="sym-282858"></a>

## iree_tokenizer_vocab_trie_build

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 78 · prototype

```
iree_status_t iree_tokenizer_vocab_trie_build(const iree_tokenizer_token_t * tokens,iree_host_size_t token_count,iree_const_byte_span_t string_table,iree_allocator_t allocator,iree_tokenizer_vocab_trie_t ** out_trie)
```

Комментарий исходника

```
Builds an immutable prefix trie from token array and string table.

The trie references but does not own |tokens| and |string_table|.
These must remain valid for the lifetime of the trie.

|tokens| is the array of token entries.
|token_count| is the number of tokens in the array.
|string_table| contains the UTF-8 string data referenced by tokens.
|allocator| is used for trie storage allocation.
|out_trie| receives the built trie on success.
```

<a id="sym-282859"></a>

## iree_tokenizer_vocab_trie_free

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 84 · prototype

```
void iree_tokenizer_vocab_trie_free(iree_tokenizer_vocab_trie_t * trie)
```

Комментарий исходника

```
Frees a trie built by iree_tokenizer_vocab_trie_build.
```

<a id="sym-282860"></a>

## iree_tokenizer_vocab_trie_max_depth

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 88 · function

```
iree_host_size_t iree_tokenizer_vocab_trie_max_depth(const iree_tokenizer_vocab_trie_t * trie)
```

Выбирает возвращаемое выражение по условию trie. При истинном условии вычисляется trie->max_depth, при ложном — 0.

AST · строки 88–91

```
90 Возвращает trie ? trie->max_depth : 0
```

<a id="sym-282861"></a>

## iree_tokenizer_vocab_trie_node_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 95 · function

```
iree_host_size_t iree_tokenizer_vocab_trie_node_count(const iree_tokenizer_vocab_trie_t * trie)
```

Выбирает возвращаемое выражение по условию trie. При истинном условии вычисляется trie->node_count, при ложном — 0.

AST · строки 95–98

```
97 Возвращает trie ? trie->node_count : 0
```

<a id="sym-282862"></a>

## iree_tokenizer_trie_cursor_depth

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 126 · function

```
iree_host_size_t iree_tokenizer_trie_cursor_depth(const iree_tokenizer_trie_cursor_t * cursor)
```

AST · строки 126–129

```
128 Возвращает cursor->depth
```

<a id="sym-282863"></a>

## iree_tokenizer_trie_cursor_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 134 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE void iree_tokenizer_trie_cursor_reset(iree_tokenizer_trie_cursor_t * cursor,const iree_tokenizer_vocab_trie_t * trie)
```

AST · строки 134–139

```
136 Записывает в cursor->trie значение trie
137 Записывает в cursor->node_index значение 0
138 Записывает в cursor->depth значение 0
```

<a id="sym-282864"></a>

## iree_tokenizer_trie_cursor_advance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 151 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE bool iree_tokenizer_trie_cursor_advance(iree_tokenizer_trie_cursor_t * cursor,uint8_t byte)
```

AST · строки 151–174

```
153 Объявляет — const iree_tokenizer_vocab_trie_t* trie = cursor->trie;
154 Если (IREE_UNLIKELY(!trie))
154   Возвращает false
156 Объявляет — int32_t current = (int32_t)cursor->node_index;
157 Объявляет — int32_t base = trie->base[current];
160 Если (base < 0 || base > INT32_MAX - 255)
161   Возвращает false
163 Объявляет — int32_t next_signed = base + (int32_t)byte;
164 Объявляет — iree_host_size_t next = (iree_host_size_t)next_signed;
167 Если (next >= trie->array_size || trie->check[next] != current)
168   Возвращает false
171 Записывает в cursor->node_index значение (uint32_t)next
172 Операция — ++cursor->depth
173 Возвращает true
```

<a id="sym-282865"></a>

## iree_tokenizer_trie_cursor_token_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tokenizer/vocab/vocab_trie.h, строка 182 · function

```
IREE_ATTRIBUTE_ALWAYS_INLINE int32_t iree_tokenizer_trie_cursor_token_id(const iree_tokenizer_trie_cursor_t * cursor)
```

AST · строки 182–187

```
184 Объявляет — const iree_tokenizer_vocab_trie_t* trie = cursor->trie;
185 Если (IREE_UNLIKELY(!trie))
185   Возвращает -1
186 Возвращает trie->output[cursor->node_index]
```

<a id="sym-282866"></a>

## iree_hal_make_buffer_element_i8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 72 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_i8(int8_t value)
```

AST · строки 72–78

```
74 Объявляет — iree_hal_buffer_element_t element;
75 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_INT_8
76 Записывает в element.i8 значение value
77 Возвращает element
```

<a id="sym-282867"></a>

## iree_hal_make_buffer_element_i16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 80 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_i16(int16_t value)
```

AST · строки 80–86

```
82 Объявляет — iree_hal_buffer_element_t element;
83 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_INT_16
84 Записывает в element.i16 значение value
85 Возвращает element
```

<a id="sym-282868"></a>

## iree_hal_make_buffer_element_i32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 88 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_i32(int32_t value)
```

AST · строки 88–94

```
90 Объявляет — iree_hal_buffer_element_t element;
91 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_INT_32
92 Записывает в element.i32 значение value
93 Возвращает element
```

<a id="sym-282869"></a>

## iree_hal_make_buffer_element_i64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 96 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_i64(int64_t value)
```

AST · строки 96–102

```
98 Объявляет — iree_hal_buffer_element_t element;
99 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_INT_64
100 Записывает в element.i64 значение value
101 Возвращает element
```

<a id="sym-282870"></a>

## iree_hal_make_buffer_element_f16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 104 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_f16(float value)
```

AST · строки 104–110

```
106 Объявляет — iree_hal_buffer_element_t element;
107 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_FLOAT_16
108 Записывает в element.i16 значение iree_math_f32_to_f16(value)
109 Возвращает element
```

<a id="sym-282871"></a>

## iree_hal_make_buffer_element_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 112 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_f32(float value)
```

AST · строки 112–118

```
114 Объявляет — iree_hal_buffer_element_t element;
115 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_FLOAT_32
116 Записывает в element.f32 значение value
117 Возвращает element
```

<a id="sym-282872"></a>

## iree_hal_make_buffer_element_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 120 · function

```
iree_hal_buffer_element_t iree_hal_make_buffer_element_f64(double value)
```

AST · строки 120–126

```
122 Объявляет — iree_hal_buffer_element_t element;
123 Записывает в element.type значение IREE_HAL_ELEMENT_TYPE_FLOAT_64
124 Записывает в element.f64 значение value
125 Возвращает element
```

<a id="sym-282873"></a>

## iree_hal_compare_buffer_elements_broadcast

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 130 · prototype

```
bool iree_hal_compare_buffer_elements_broadcast(iree_hal_buffer_equality_t equality,iree_hal_buffer_element_t expected_element,iree_host_size_t element_count,iree_const_byte_span_t actual_elements,iree_host_size_t * out_index)
```

Комментарий исходника

```
Returns true if all elements match the uniform value based on |equality|.
|out_index| will contain the first index that does not match.
```

<a id="sym-282874"></a>

## iree_hal_compare_buffer_elements_elementwise

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 137 · prototype

```
bool iree_hal_compare_buffer_elements_elementwise(iree_hal_buffer_equality_t equality,iree_hal_element_type_t element_type,iree_host_size_t element_count,iree_const_byte_span_t expected_elements,iree_const_byte_span_t actual_elements,iree_host_size_t * out_index)
```

Комментарий исходника

```
Returns true if all elements match based on |equality|.
|out_index| will contain the first index that does not match.
```

<a id="sym-282875"></a>

## iree_hal_buffer_view_metadata_matcher_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 153 · prototype

```
iree_status_t iree_hal_buffer_view_metadata_matcher_initialize(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_hal_buffer_view_metadata_matcher_t * out_matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282876"></a>

## iree_hal_buffer_view_metadata_matcher_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 158 · prototype

```
void iree_hal_buffer_view_metadata_matcher_deinitialize(iree_hal_buffer_view_metadata_matcher_t * matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282877"></a>

## iree_hal_buffer_view_metadata_matcher_describe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 160 · prototype

```
iree_status_t iree_hal_buffer_view_metadata_matcher_describe(iree_hal_buffer_view_metadata_matcher_t * matcher,iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282878"></a>

## iree_hal_buffer_view_metadata_matcher_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 163 · prototype

```
iree_status_t iree_hal_buffer_view_metadata_matcher_match(iree_hal_buffer_view_metadata_matcher_t * matcher,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Реализация для этой записи пока не установлена.

<a id="sym-282879"></a>

## iree_hal_buffer_view_match_metadata

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 171 · prototype

```
iree_status_t iree_hal_buffer_view_match_metadata(iree_host_size_t shape_rank,const iree_hal_dim_t * shape,iree_hal_element_type_t element_type,iree_hal_encoding_type_t encoding_type,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Комментарий исходника

```
Matches |matchee| against the given metadata.
Use IREE_HAL_ELEMENT_TYPE_NONE to ignore |element_type| and
use IREE_HAL_ENCODING_TYPE_OPAQUE to ignore |encoding_type|.
```

<a id="sym-282880"></a>

## iree_hal_buffer_view_match_metadata_like

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 179 · prototype

```
iree_status_t iree_hal_buffer_view_match_metadata_like(iree_hal_buffer_view_t * expected,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Комментарий исходника

```
Matches |matchee| against |expected| if all metadata (shape, encoding, etc)
is equivalent.
```

<a id="sym-282881"></a>

## iree_hal_buffer_view_element_matcher_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 192 · prototype

```
iree_status_t iree_hal_buffer_view_element_matcher_initialize(iree_hal_buffer_equality_t equality,iree_hal_buffer_element_t value,iree_hal_buffer_view_element_matcher_t * out_matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282882"></a>

## iree_hal_buffer_view_element_matcher_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 195 · prototype

```
void iree_hal_buffer_view_element_matcher_deinitialize(iree_hal_buffer_view_element_matcher_t * matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282883"></a>

## iree_hal_buffer_view_element_matcher_describe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 197 · prototype

```
iree_status_t iree_hal_buffer_view_element_matcher_describe(iree_hal_buffer_view_element_matcher_t * matcher,iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282884"></a>

## iree_hal_buffer_view_element_matcher_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 200 · prototype

```
iree_status_t iree_hal_buffer_view_element_matcher_match(iree_hal_buffer_view_element_matcher_t * matcher,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Реализация для этой записи пока не установлена.

<a id="sym-282885"></a>

## iree_hal_buffer_view_match_elements

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 206 · prototype

```
iree_status_t iree_hal_buffer_view_match_elements(iree_hal_buffer_equality_t equality,iree_hal_buffer_element_t value,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Комментарий исходника

```
Matches all elements of |matchee| against |value|.
```

<a id="sym-282886"></a>

## iree_hal_buffer_view_array_matcher_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 223 · prototype

```
iree_status_t iree_hal_buffer_view_array_matcher_initialize(iree_hal_buffer_equality_t equality,iree_hal_element_type_t element_type,iree_host_size_t element_count,iree_const_byte_span_t elements,iree_hal_buffer_view_array_matcher_t * out_matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282887"></a>

## iree_hal_buffer_view_array_matcher_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 227 · prototype

```
void iree_hal_buffer_view_array_matcher_deinitialize(iree_hal_buffer_view_array_matcher_t * matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282888"></a>

## iree_hal_buffer_view_array_matcher_describe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 229 · prototype

```
iree_status_t iree_hal_buffer_view_array_matcher_describe(iree_hal_buffer_view_array_matcher_t * matcher,iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282889"></a>

## iree_hal_buffer_view_array_matcher_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 232 · prototype

```
iree_status_t iree_hal_buffer_view_array_matcher_match(iree_hal_buffer_view_array_matcher_t * matcher,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Реализация для этой записи пока не установлена.

<a id="sym-282890"></a>

## iree_hal_buffer_view_match_array

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 239 · prototype

```
iree_status_t iree_hal_buffer_view_match_array(iree_hal_buffer_equality_t equality,iree_hal_element_type_t element_type,iree_host_size_t element_count,iree_const_byte_span_t elements,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Комментарий исходника

```
Matches |matchee| against all |element_count| elements in |elements|.
The element count of |matchee| must be equal to |element_count|.
```

<a id="sym-282891"></a>

## iree_hal_buffer_view_matcher_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 254 · prototype

```
iree_status_t iree_hal_buffer_view_matcher_initialize(iree_hal_buffer_equality_t equality,iree_hal_buffer_view_t * expected,iree_hal_buffer_view_matcher_t * out_matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282892"></a>

## iree_hal_buffer_view_matcher_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 257 · prototype

```
void iree_hal_buffer_view_matcher_deinitialize(iree_hal_buffer_view_matcher_t * matcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-282893"></a>

## iree_hal_buffer_view_matcher_describe

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 259 · prototype

```
iree_status_t iree_hal_buffer_view_matcher_describe(iree_hal_buffer_view_matcher_t * matcher,iree_string_builder_t * builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-282894"></a>

## iree_hal_buffer_view_matcher_match

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 261 · prototype

```
iree_status_t iree_hal_buffer_view_matcher_match(iree_hal_buffer_view_matcher_t * matcher,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Реализация для этой записи пока не установлена.

<a id="sym-282895"></a>

## iree_hal_buffer_view_match_equal

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/buffer_view_matchers.h, строка 266 · prototype

```
iree_status_t iree_hal_buffer_view_match_equal(iree_hal_buffer_equality_t equality,iree_hal_buffer_view_t * expected,iree_hal_buffer_view_t * matchee,iree_string_builder_t * builder,bool * out_matched)
```

Комментарий исходника

```
Matches |matchee| against |expected| for both metadata and elements.
```

<a id="sym-282896"></a>

## iree_tooling_compare_variant_lists_and_append

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/comparison.h, строка 24 · prototype

```
bool iree_tooling_compare_variant_lists_and_append(iree_vm_list_t * expected_list,iree_vm_list_t * actual_list,iree_allocator_t host_allocator,iree_string_builder_t * builder)
```

Комментарий исходника

```
Compares expected vs actual results and appends to |builder|.
Returns true if all values match and false otherwise.
Errors when performing comparison will abort the process.
When all list elements match no output is written and otherwise
newline-separated strings detailing the differing elements is appended.
```

<a id="sym-282897"></a>

## iree_tooling_compare_variant_lists

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/comparison.h, строка 30 · prototype

```
bool iree_tooling_compare_variant_lists(iree_vm_list_t * expected_list,iree_vm_list_t * actual_list,iree_allocator_t host_allocator,FILE * file)
```

Комментарий исходника

```
Compares expected vs actual results and appends to |file|.
Refer to iree_tooling_compare_variant_lists_and_append for details.
```

<a id="sym-282898"></a>

## iree_tooling_module_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 31 · prototype

```
void iree_tooling_module_list_initialize(iree_tooling_module_list_t * out_list)
```

Комментарий исходника

```
Initializes |out_list| to empty.
```

<a id="sym-282899"></a>

## iree_tooling_module_list_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 34 · prototype

```
void iree_tooling_module_list_clone(const iree_tooling_module_list_t * source_list,iree_tooling_module_list_t * out_list)
```

Комментарий исходника

```
Copies |source_list| to |out_list| and retains all modules.
```

<a id="sym-282900"></a>

## iree_tooling_module_list_reset

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 39 · prototype

```
void iree_tooling_module_list_reset(iree_tooling_module_list_t * list)
```

Комментарий исходника

```
Resets |list|, releasing all retained modules.
```

<a id="sym-282901"></a>

## iree_tooling_module_list_push_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 42 · prototype

```
iree_status_t iree_tooling_module_list_push_back(iree_tooling_module_list_t * list,iree_vm_module_t * module)
```

Комментарий исходника

```
Pushes |module| onto the end of |list| and retains a reference.
```

<a id="sym-282902"></a>

## iree_tooling_module_list_back

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 46 · prototype

```
iree_vm_module_t * iree_tooling_module_list_back(const iree_tooling_module_list_t * list)
```

Комментарий исходника

```
Returns the last module in the module list or NULL if the list is empty.
```

<a id="sym-282903"></a>

## iree_tooling_resolve_modules

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 60 · prototype

```
iree_status_t iree_tooling_resolve_modules(iree_vm_instance_t * instance,iree_host_size_t user_module_count,iree_vm_module_t ** user_modules,iree_string_view_t default_device_uri,iree_allocator_t host_allocator,iree_tooling_module_list_t * resolved_list,iree_hal_device_t ** out_device,iree_hal_allocator_t ** out_device_allocator)
```

Комментарий исходника

```
Resolves module dependencies required by |user_modules| and produces a
flattened list of all resolved modules.

|default_device_uri| can be specified to provide a default if a device flag
is not provided by the user.
|out_device| will contain the first created device if using the full HAL.
|out_device_allocator| can be used to allocate buffers for use with the
context and is available in all execution models.

If multiple devices are created the one returned (and it's corresponding
allocator) are considered the 'lead' device for bookkeeping purposes.
```

<a id="sym-282904"></a>

## iree_tooling_load_modules_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 69 · prototype

```
iree_status_t iree_tooling_load_modules_from_flags(iree_vm_instance_t * instance,iree_allocator_t host_allocator,iree_tooling_module_list_t * list)
```

Комментарий исходника

```
Loads modules in the order specified by the --module= flag.
Appends the modules to the |list|.
```

<a id="sym-282905"></a>

## iree_tooling_find_single_exported_function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 75 · prototype

```
iree_status_t iree_tooling_find_single_exported_function(iree_vm_module_t * module,iree_vm_function_t * out_function)
```

Комментарий исходника

```
Returns the single exported user function from |module| in |out_function| or
an error if zero or more than one function are present.
```

<a id="sym-282906"></a>

## iree_tooling_create_instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 83 · prototype

```
iree_status_t iree_tooling_create_instance(iree_allocator_t host_allocator,iree_vm_instance_t ** out_instance)
```

Комментарий исходника

```
Creates a VM instance and registers types.
```

<a id="sym-282907"></a>

## iree_tooling_create_context_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/context_util.h, строка 98 · prototype

```
iree_status_t iree_tooling_create_context_from_flags(iree_vm_instance_t * instance,iree_host_size_t user_module_count,iree_vm_module_t ** user_modules,iree_string_view_t default_device_uri,iree_allocator_t host_allocator,iree_vm_context_t ** out_context,iree_hal_device_t ** out_device,iree_hal_allocator_t ** out_device_allocator)
```

Комментарий исходника

```
Creates a new VM context with the provided |user_modules| and dependent
system modules. The provided user module order is preserved.
The context is returned frozen.

|default_device_uri| can be specified to provide a default if a device flag
is not provided by the user.
|out_device| will contain the first created device if using the full HAL.
|out_device_allocator| can be used to allocate buffers for use with the
context and is available in all execution models.

If multiple devices are created the one returned (and it's corresponding
allocator) are considered the 'lead' device for bookkeeping purposes.
```

<a id="sym-282908"></a>

## iree_hal_available_driver_registry

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 18 · prototype

```
iree_hal_driver_registry_t * iree_hal_available_driver_registry(void)
```

Комментарий исходника

```
Returns a driver registry initialized with all linked driver registered.
```

<a id="sym-282909"></a>

## iree_hal_default_device_uri

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 23 · prototype

```
iree_string_view_t iree_hal_default_device_uri(void)
```

Комментарий исходника

```
Returns a device URI for a default device to be used when no other devices
are specified by the user. It may not work; it's always better to specify
flags and tools should encourage that.
```

<a id="sym-282910"></a>

## iree_hal_device_flag_list

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 27 · prototype

```
iree_string_view_list_t iree_hal_device_flag_list(void)
```

Комментарий исходника

```
Returns a reference to the storage of the --device= flag.
Changes to flags invalidate the storage.
```

<a id="sym-282911"></a>

## iree_hal_create_device_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 32 · prototype

```
iree_status_t iree_hal_create_device_from_flags(iree_hal_driver_registry_t * driver_registry,iree_string_view_t default_device,iree_allocator_t host_allocator,iree_hal_device_t ** out_device)
```

Комментарий исходника

```
Creates a single device from the --device= flag.
Uses the |default_device| if no flags were specified.
Fails if more than one device was specified.
```

<a id="sym-282912"></a>

## iree_hal_create_devices_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 39 · prototype

```
iree_status_t iree_hal_create_devices_from_flags(iree_hal_driver_registry_t * driver_registry,iree_string_view_t default_device,iree_allocator_t host_allocator,iree_hal_device_list_t ** out_device_list)
```

Комментарий исходника

```
Creates one or more devices from the repeatable --device= flag.
Uses the |default_device| if no flags were specified.
```

<a id="sym-282913"></a>

## iree_hal_device_set_default_channel_provider

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 50 · prototype

```
iree_status_t iree_hal_device_set_default_channel_provider(iree_hal_device_t * device)
```

Комментарий исходника

```
Configures the |device| channel provider based on the current environment.
Today this simply checks to see if the process is running under MPI and
initializes that unconditionally.

WARNING: not thread-safe and must only be called immediately after device
creation.
```

<a id="sym-282914"></a>

## iree_hal_begin_profiling_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 56 · prototype

```
iree_status_t iree_hal_begin_profiling_from_flags(iree_hal_device_t * device)
```

Комментарий исходника

```
Equivalent to iree_hal_device_profiling_begin with options sourced from
command line flags. No-op if profiling is not enabled.
Must be matched with a call to iree_hal_end_profiling_from_flags.
```

<a id="sym-282915"></a>

## iree_hal_end_profiling_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/device_util.h, строка 60 · prototype

```
iree_status_t iree_hal_end_profiling_from_flags(iree_hal_device_t * device)
```

Комментарий исходника

```
Equivalent to iree_hal_device_profiling_end with options sourced from
command line flags. No-op if profiling is not enabled.
```

<a id="sym-282916"></a>

## iree_tooling_parse_variants

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/function_io.h, строка 47 · prototype

```
iree_status_t iree_tooling_parse_variants(iree_string_view_t cconv,iree_string_view_list_t specs,iree_hal_device_t * device,iree_hal_allocator_t * device_allocator,iree_allocator_t host_allocator,iree_vm_list_t ** out_list)
```

Комментарий исходника

```
Parses zero or more variants from the provided |specs| list.
|device_allocator| is used for any HAL buffers required and on devices that
require it an optional |device| will be used for transfer operations.

Supported input string specifiers (and examples):
- Special values:
`(null)` (a null vm ref)
- Primitive value types:
`123` (i32)
`3.14` (f32)
- Shaped tensor types (using HAL buffer view parsing):
`f32=1.2` (tensor<f32>)
`2x2xf32=1,2,3,4` (tensor<2x2xf32>)
`2x2xi32=[[1 2][3 4]]` (tensor<2x2xi32>)
- Numpy files:
`@file.npy` (first array from the file)
`+file.npy` (next array from the file)
`*file.npy` (all following arrays from the file)
- Binary files:
`2x2xf32=@file.ext` (dense tensor<2x2xf32> at the start of the file)
`4xf32=+file.ext` (dense tensor<4xf32> following the prior input)
- Storage buffers for output arguments (shape/type used for sizing):
`&4xf32` (tensor<4xf32> as a HAL buffer for output operands)
`&4xf32=1,2,3,4` (tensor<4xf32> storage with an initial value)
```

<a id="sym-282917"></a>

## iree_tooling_format_variants

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/function_io.h, строка 67 · prototype

```
iree_status_t iree_tooling_format_variants(iree_string_view_t list_name,iree_vm_list_t * list,iree_host_size_t max_element_count,iree_string_builder_t * builder)
```

Комментарий исходника

```
Formats a variant list to |builder| as strings with newlines between them.
|list_name| will be printed alongside each element ordinal. When printing
|max_element_count| is used to limit the number of buffer view elements.
The textual format of this is subject to change.

Prints scalars in the format:
value
Prints buffers in the IREE standard shaped buffer format:
[shape]xtype=[value]
described in
https://github.com/iree-org/iree/tree/main/runtime/src/iree/hal/api.h
```

<a id="sym-282918"></a>

## iree_tooling_print_variants

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/function_io.h, строка 83 · prototype

```
iree_status_t iree_tooling_print_variants(iree_string_view_t list_name,iree_vm_list_t * list,iree_host_size_t max_element_count,iree_io_stream_t * stream,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Prints a variant list to |stream|.
|list_name| will be printed alongside each element ordinal. When printing
|max_element_count| is used to limit the number of buffer view elements.
The textual format of this is subject to change.

Prints scalars in the format:
value
Prints buffers in the IREE standard shaped buffer format:
[shape]xtype=[value]
described in
https://github.com/iree-org/iree/tree/main/runtime/src/iree/hal/api.h
```

<a id="sym-282919"></a>

## iree_tooling_write_variants

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/function_io.h, строка 110 · prototype

```
iree_status_t iree_tooling_write_variants(iree_vm_list_t * list,iree_string_view_list_t specs,iree_host_size_t max_element_count,iree_io_stream_t * default_stream,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Outputs a variant list to |stream| or the targets defined by |specs|.
If provided values will be printed to |default_stream| ala
iree_tooling_print_variants if their spec is `-`. When printing
|max_element_count| is used to limit the number of buffer
view elements. The textual format of this is subject to change.

Supported string output specifiers (and examples):
- Ignore a list element (don't output):
``
- Print to the specified |default_stream| ala iree_tooling_print_variants:
`-`
- Numpy files:
`@file.npy` (write array from the specified file, discarding)
`+file.npy` (append array to the specified file)
- Binary files:
`@file.ext` (write buffer contents to the specified file, discarding)
`+file.ext` (append buffer contents to the specified file)
```

<a id="sym-282920"></a>

## iree_tooling_append_async_fences

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/function_util.h, строка 24 · prototype

```
iree_status_t iree_tooling_append_async_fences(iree_vm_list_t * list,iree_vm_function_t function,iree_hal_device_t * device,iree_hal_fence_t * wait_fence,iree_hal_fence_t ** out_signal_fence)
```

Комментарий исходника

```
Appends fences to |list| if the invocation model of |function| requires them
(has the `iree.abi.model` as `coarse-fences`).
If no |wait_fence| is provided then the invocation will begin immediately.
Upon return if |out_signal_fence| is not NULL the caller must wait on the
returned |out_signal_fence| before accessing the contents of any buffers
returned from the invocation.
```

<a id="sym-282921"></a>

## iree_tooling_transfer_variants

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/function_util.h, строка 33 · prototype

```
iree_status_t iree_tooling_transfer_variants(iree_vm_list_t * list,iree_hal_device_t * target_device,iree_hal_allocator_t * target_allocator,iree_hal_buffer_params_t target_params,iree_hal_fence_t * wait_fence,iree_hal_fence_t * signal_fence)
```

Комментарий исходника

```
Transfers all buffers in |list| to ones using |target_params|.
If no |wait_fence| is provided then the transfer will begin immediately.
If no |signal_fence| is provided then the call will block until the transfer
completes.
```

<a id="sym-282922"></a>

## iree_tooling_process_instrument_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/instrument_util.h, строка 23 · prototype

```
iree_status_t iree_tooling_process_instrument_data(iree_vm_context_t * context,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Processes instrument data in |context| based on command line flags.
No-op if there's no instrument data available.
```

<a id="sym-282923"></a>

## iree_tooling_register_all_module_types

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/modules/resolver.h, строка 23 · prototype

```
iree_status_t iree_tooling_register_all_module_types(iree_vm_instance_t * instance)
```

Комментарий исходника

```
Registers all types used by available modules.
NOTE: this is only required as a separate step in the tooling as we perform
dynamic module resolution and in order to load modules to find their
dependencies their dependent types must be registered first. This could be
fixed in the future to only resolve types when a module is instantiated in
a context instead of when loaded but is TBD.
```

<a id="sym-282924"></a>

## iree_tooling_resolve_module_dependency

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/modules/resolver.h, строка 28 · prototype

```
iree_status_t iree_tooling_resolve_module_dependency(iree_vm_instance_t * instance,const iree_vm_module_dependency_t * dependency,iree_allocator_t host_allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Resolves a module dependency to an initialized module.
Returns OK if the dependency is optional and not found.
```

<a id="sym-282925"></a>

## iree_numpy_npy_load_ndarray

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/numpy_io.h, строка 85 · prototype

```
IREE_API_EXPORT iree_status_t iree_numpy_npy_load_ndarray(iree_io_stream_t * stream,iree_numpy_npy_load_options_t options,iree_hal_buffer_params_t buffer_params,iree_hal_device_t * device,iree_hal_allocator_t * device_allocator,iree_hal_buffer_view_t ** out_buffer_view)
```

Комментарий исходника

```
Loads a single value from a .npy |stream| into a buffer view.
On success |out_buffer_view| will have a buffer view matching the parameters
in the npy file allocated from the given |device_allocator|.

If IREE_NUMPY_NPY_LOAD_OPTION_MAP_FILE is set and the
|device_allocator| supports mapping then the file will be mapped into the
host process. Otherwise the file will be loaded into a new allocation.

Upon return the |stream| will be positioned immediately following the
ndarray contents, which may be end-of-stream.
Fails if the contents of the npy cannot be mapped to IREE HAL types or is
not an ndarray.

See `numpy.load`:
https://numpy.org/doc/stable/reference/generated/numpy.load.html
```

<a id="sym-282926"></a>

## iree_numpy_npy_save_ndarray

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/numpy_io.h, строка 96 · prototype

```
IREE_API_EXPORT iree_status_t iree_numpy_npy_save_ndarray(iree_io_stream_t * stream,iree_numpy_npy_save_options_t options,iree_hal_buffer_view_t * buffer_view,iree_allocator_t host_allocator)
```

Комментарий исходника

```
Saves |buffer_view| to a .npy |stream|.
The ndarray will be appended to the stream to produce a concatenated file.

See `numpy.save`:
https://numpy.org/doc/stable/reference/generated/numpy.save.html
```

<a id="sym-282927"></a>

## iree_tooling_build_parameter_indices_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/parameter_util.h, строка 21 · prototype

```
iree_status_t iree_tooling_build_parameter_indices_from_flags(iree_io_scope_map_t * scope_map)
```

Комментарий исходника

```
Populates |scope_map| with parameter indices as specified by flags.
```

<a id="sym-282928"></a>

## iree_tooling_create_parameters_module_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/parameter_util.h, строка 31 · prototype

```
iree_status_t iree_tooling_create_parameters_module_from_flags(iree_vm_instance_t * instance,iree_host_size_t additional_provider_count,iree_io_parameter_provider_t ** additional_providers,iree_allocator_t host_allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Builds an I/O parameters module based on the runtime flags provided.
If |additional_provider_count| is non-zero then |additional_providers|
contains providers that will be added to the module in addition to those
parsed from --parameters= flags. Additional providers are retained by the
module and can be released by the caller after this call returns.
```

<a id="sym-282929"></a>

## iree_tooling_run_module_from_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/run_module.h, строка 28 · prototype

```
iree_status_t iree_tooling_run_module_from_flags(iree_vm_instance_t * instance,iree_allocator_t host_allocator,int * out_exit_code)
```

Комментарий исходника

```
Runs the module/function specified on the command line with inputs/outputs.
Returns the process result code in |out_exit_code| (0 for success).

One or more --module= flags can be used to specify all required modules.
--function= is used to specify which function in the last module registered
is to be executed. One --input= flag per function input can be used to
provide function inputs from textual or file sources. One --output= flag per
function output can be used to write outputs to a file. Optionally
--expected_output= flags can be used to perform basic comparisons against
the actual function outputs. See --help for more information.
```

<a id="sym-282930"></a>

## iree_tooling_run_module_with_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/tooling/run_module.h, строка 39 · prototype

```
iree_status_t iree_tooling_run_module_with_data(iree_vm_instance_t * instance,iree_string_view_t default_device_uri,iree_const_byte_span_t module_contents,iree_allocator_t host_allocator,int * out_exit_code)
```

Комментарий исходника

```
Runs the module/function specified on the command line with the given
in-memory main module. Equivalent to iree_tooling_run_module_from_flags but
the provided |module_contents| are registered with the context prior to
execution.

Optionally |default_device_uri| can be used to specify which device should
be used if no --device= flag is provided by the user.
```

<a id="sym-282931"></a>

## iree_vm_buffer_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 83 · prototype

```
IREE_API_EXPORT void iree_vm_buffer_initialize(iree_vm_buffer_access_t access,iree_byte_span_t data,iree_allocator_t allocator,iree_vm_buffer_t * out_buffer)
```

Комментарий исходника

```
Initializes a buffer in-place with the given byte contents.
This can be used to avoid buffer allocation overhead when wrapping existing
buffers for API interop but buffer lifetime must be observed carefully by
the caller.

Some systems may assume that the data is aligned to at least the natural
word size of the machine. If possible align to iree_max_align_t.

|data| will be freed with |allocator| when the buffer is deinitialized.
If the data is not owned then iree_allocator_null can be used to no-op the
free.

|access| can be used to control who (guest, host, etc) and how (read/write)
the buffer may be accessed. If the allocation being wrapped has its own
access requirements (read-only, etc) the caller must specify those flags.
```

<a id="sym-282932"></a>

## iree_vm_buffer_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 92 · prototype

```
IREE_API_EXPORT void iree_vm_buffer_deinitialize(iree_vm_buffer_t * buffer)
```

Комментарий исходника

```
Deinitializes a buffer previously initialized in-place with
iree_vm_buffer_initialize. Invalid to call on a buffer that was allocated
on the heap via iree_vm_buffer_create. Aborts if there are still references
remaining.
```

<a id="sym-282933"></a>

## iree_vm_buffer_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 101 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_create(iree_vm_buffer_access_t access,iree_host_size_t length,iree_host_size_t alignment,iree_allocator_t allocator,iree_vm_buffer_t ** out_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-282934"></a>

## iree_vm_buffer_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 106 · prototype

```
IREE_API_EXPORT void iree_vm_buffer_retain(iree_vm_buffer_t * buffer)
```

Комментарий исходника

```
Retains the given |buffer| for the caller.
```

<a id="sym-282935"></a>

## iree_vm_buffer_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 109 · prototype

```
IREE_API_EXPORT void iree_vm_buffer_release(iree_vm_buffer_t * buffer)
```

Комментарий исходника

```
Releases the given |buffer| from the caller.
```

<a id="sym-282936"></a>

## iree_vm_buffer_clone

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 117 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_clone(iree_vm_buffer_access_t access,const iree_vm_buffer_t * source_buffer,iree_host_size_t source_offset,iree_host_size_t length,iree_host_size_t alignment,iree_allocator_t allocator,iree_vm_buffer_t ** out_buffer)
```

Комментарий исходника

```
Clones a range of bytes in |source| to a new buffer.
The allocated data will be aligned to |alignment| or iree_max_align_t if 0.

|access| can be used to control who (guest, host, etc) and how (read/write)
the buffer may be accessed. As this returns a newly allocated buffer the
new access may be more permissive than the source buffer.
```

<a id="sym-282937"></a>

## iree_vm_buffer_length

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 125 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_vm_buffer_length(const iree_vm_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-282938"></a>

## iree_vm_buffer_data

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 131 · prototype

```
IREE_API_EXPORT uint8_t * iree_vm_buffer_data(const iree_vm_buffer_t * buffer)
```

Комментарий исходника

```
Returns the underlying data storage for the buffer.
WARNING: this performs no validation of the access allowance on the buffer
and the caller is responsible for all range checking. Use with caution and
prefer the utility methods instead.
```

<a id="sym-282939"></a>

## iree_vm_buffer_contents

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 136 · prototype

```
IREE_API_EXPORT iree_byte_span_t iree_vm_buffer_contents(const iree_vm_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-282940"></a>

## iree_vm_buffer_const_contents

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 140 · prototype

```
IREE_API_EXPORT iree_const_byte_span_t iree_vm_buffer_const_contents(const iree_vm_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-282941"></a>

## iree_vm_buffer_copy_bytes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 143 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_copy_bytes(const iree_vm_buffer_t * source_buffer,iree_host_size_t source_offset,const iree_vm_buffer_t * target_buffer,iree_host_size_t target_offset,iree_host_size_t length)
```

Комментарий исходника

```
Copies a byte range from |source_buffer| to |target_buffer|.
```

<a id="sym-282942"></a>

## iree_vm_buffer_compare_bytes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 150 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_compare_bytes(const iree_vm_buffer_t * lhs_buffer,iree_host_size_t lhs_offset,const iree_vm_buffer_t * rhs_buffer,iree_host_size_t rhs_offset,iree_host_size_t length,bool * out_result)
```

Комментарий исходника

```
Compares |lhs_buffer| to |rhs_buffer| for bitwise equality.
|out_result| will receive 1 if the byte ranges are equal and 0 otherwise.
```

<a id="sym-282943"></a>

## iree_vm_buffer_fill_bytes

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 156 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_fill_bytes(const iree_vm_buffer_t * target_buffer,iree_host_size_t target_offset,iree_host_size_t length,uint8_t value)
```

Комментарий исходника

```
Fills a byte range of |target_buffer| with the byte pattern.
```

<a id="sym-282944"></a>

## iree_vm_buffer_fill_elements

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 163 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_fill_elements(const iree_vm_buffer_t * target_buffer,iree_host_size_t target_offset,iree_host_size_t element_count,iree_host_size_t element_length,const void * value)
```

Комментарий исходника

```
Fills an element range of |buffer| with the given pattern.
Only |pattern_length| values with 1, 2, 4, or 8 bytes are supported.
The |target_offset|, in bytes, must match the alignment of the pattern.
```

<a id="sym-282945"></a>

## iree_vm_buffer_map_ro

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 172 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_map_ro(const iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,iree_host_size_t alignment,iree_const_byte_span_t * out_span)
```

Реализация для этой записи пока не установлена.

<a id="sym-282946"></a>

## iree_vm_buffer_map_rw

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 180 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_map_rw(const iree_vm_buffer_t * buffer,iree_host_size_t offset,iree_host_size_t length,iree_host_size_t alignment,iree_byte_span_t * out_span)
```

Реализация для этой записи пока не установлена.

<a id="sym-282947"></a>

## iree_vm_buffer_read_elements

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 188 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_read_elements(const iree_vm_buffer_t * source_buffer,iree_host_size_t source_offset,void * target_ptr,iree_host_size_t element_count,iree_host_size_t element_length)
```

Комментарий исходника

```
Reads |element_count| elements each of |element_length| bytes from the
|source_buffer| into |out_target_ptr|. The |source_offset|, in bytes, must be
aligned to at least the |element_length|.
This routine performs checks on bounds, alignment, and access rights.
```

<a id="sym-282948"></a>

## iree_vm_buffer_write_elements

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 197 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_write_elements(const void * source_ptr,const iree_vm_buffer_t * target_buffer,iree_host_size_t target_offset,iree_host_size_t element_count,iree_host_size_t element_length)
```

Комментарий исходника

```
Writes |element_count| elements each of |element_length| bytes to the
|target_buffer| from |source_ptr|. The |target_offset|, in bytes, must be
aligned to at least the |element_length|.
This routine performs checks on bounds, alignment, and access rights.
```

<a id="sym-282949"></a>

## iree_vm_buffer_hash

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 204 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_buffer_hash(const iree_vm_buffer_t * source_buffer,iree_host_size_t source_offset,iree_host_size_t length,int64_t * result)
```

Комментарий исходника

```
Computes the SipHash-2-4 of the source buffer along the byte range starting
as |source_offset| of |length| bytes. Uses 128-bit key `0x00010203...0e0f`.
```

<a id="sym-282950"></a>

## iree_vm_buffer_as_const_byte_span

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 267 · function

```
iree_const_byte_span_t iree_vm_buffer_as_const_byte_span(const iree_vm_buffer_t * value)
```

AST · строки 267–272

```
269 Возвращает value ? iree_make_const_byte_span(value->data.data, value->data.data_length) : iree_const_byte_span_empty()
```

<a id="sym-282951"></a>

## iree_vm_buffer_as_string

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 276 · function

```
iree_string_view_t iree_vm_buffer_as_string(const iree_vm_buffer_t * value)
```

AST · строки 276–281

```
278 Возвращает value ? iree_make_string_view((const char*)value->data.data, value->data.data_length) : iree_string_view_empty()
```

<a id="sym-282952"></a>

## IREE_VM_DECLARE_TYPE_ADAPTERS

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/buffer.h, строка 287 · prototype

```
IREE_VM_DECLARE_TYPE_ADAPTERS(iree_vm_buffer,iree_vm_buffer_t)
```

[Одноимённые определения макроса](macros.md#macro-703)

<a id="sym-282953"></a>

## iree_vm_bytecode_archive_parse_header

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/archive.h, строка 26 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_bytecode_archive_parse_header(iree_const_byte_span_t archive_contents,iree_const_byte_span_t * out_flatbuffer_contents,iree_host_size_t * out_rodata_offset)
```

Комментарий исходника

```
Parses the module archive header in |archive_contents|.
The subrange containing the FlatBuffer data is returned as well as the
offset where external rodata begins. Note that archives may have
non-contiguous layouts!
```

<a id="sym-282954"></a>

## iree_vm_bytecode_archive_infer_size

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/archive.h, строка 35 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_bytecode_archive_infer_size(iree_const_byte_span_t archive_contents,iree_host_size_t * out_inferred_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-282955"></a>

## iree_vm_bytecode_disassemble_op

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/disassembler.h, строка 35 · prototype

```
iree_status_t iree_vm_bytecode_disassemble_op(iree_vm_bytecode_module_t * module,iree_vm_bytecode_module_state_t * module_state,uint16_t function_ordinal,iree_vm_source_offset_t pc,const iree_vm_registers_t * regs,iree_vm_bytecode_disassembly_format_t format,iree_string_builder_t * string_builder)
```

Комментарий исходника

```
Disassembles the bytecode operation at |pc| using the provided module state.
Appends the disassembled op to |string_builder| in a format based on
|format|. If |regs| are available then values can be added using the format
mode.

Example: `%i0 <= ShrI32U %i2, %i3`

WARNING: this does not currently perform any verification on the bytecode;
it's assumed all bytecode is valid. This is a debug tool: you shouldn't be
running this in production on untrusted inputs anyway.
```

<a id="sym-282956"></a>

## iree_vm_bytecode_trace_disassembly

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/disassembler.h, строка 42 · prototype

```
iree_status_t iree_vm_bytecode_trace_disassembly(iree_vm_stack_frame_t * frame,iree_vm_source_offset_t pc,const iree_vm_registers_t * regs,FILE * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-282957"></a>

## iree_vm_bytecode_disassemble_function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/disassembler.h, строка 51 · prototype

```
iree_status_t iree_vm_bytecode_disassemble_function(iree_vm_bytecode_module_t * module,iree_vm_bytecode_module_state_t * module_state,uint16_t function_ordinal,iree_vm_bytecode_disassembly_format_t format,iree_string_builder_t * string_builder)
```

Комментарий исходника

```
Disassembles an entire function's bytecode.
|module_state| may be NULL for static disassembly (no inline values).
Output mostly matches --trace_execution format:
[00000000]    <block>
[00000001]    %i0 = vm.const.i32 9  // 0x00000009
```

<a id="sym-282958"></a>

## iree_vm_map_type

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/dispatch_util.h, строка 98 · function

```
iree_vm_type_def_t iree_vm_map_type(iree_vm_bytecode_module_t * module,int32_t type_id)
```

AST · строки 98–102

```
100 Записывает в type_id значение type_id >= module->type_count ? 0 : type_id
101 Возвращает module->type_table[type_id]
```

<a id="sym-282959"></a>

## iree_vm_bytecode_module_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/module.h, строка 30 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_bytecode_module_create(iree_vm_instance_t * instance,iree_vm_bytecode_module_flags_t flags,iree_const_byte_span_t archive_contents,iree_allocator_t archive_allocator,iree_allocator_t allocator,iree_vm_module_t ** out_module)
```

Комментарий исходника

```
Creates a VM module from an in-memory ModuleDef FlatBuffer archive.
If a |archive_allocator| is provided then it will be used to free the
|archive_contents| when the module is destroyed and otherwise the ownership
of the memory remains with the caller.
```

<a id="sym-282960"></a>

## iree_vm_bytecode_module_disassemble_function

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/module.h, строка 39 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_bytecode_module_disassemble_function(iree_vm_module_t * module,uint16_t function_ordinal,iree_string_builder_t * string_builder)
```

Комментарий исходника

```
Disassembles an entire function's bytecode.
Output mostly matches --trace_execution format:
[00000000]    <block>
[00000001]    %i0 = vm.const.i32 9  // 0x00000009
```

<a id="sym-282961"></a>

## iree_vm_bytecode_dispatch_begin

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/module_impl.h, строка 101 · prototype

```
iree_status_t iree_vm_bytecode_dispatch_begin(iree_vm_stack_t * stack,iree_vm_bytecode_module_t * module,const iree_vm_function_call_t call,iree_string_view_t cconv_arguments,iree_string_view_t cconv_results)
```

Комментарий исходника

```
Begins execution of the current frame and continues until either a yield or
return.
```

<a id="sym-282962"></a>

## iree_vm_bytecode_dispatch_resume

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/module_impl.h, строка 108 · prototype

```
iree_status_t iree_vm_bytecode_dispatch_resume(iree_vm_stack_t * stack,iree_vm_bytecode_module_t * module,iree_byte_span_t call_results)
```

Комментарий исходника

```
Resumes execution of an in-progress frame and continues until either a yield
or return.
```

<a id="sym-282963"></a>

## iree_vm_bytecode_block_list_initialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/block_list.h, строка 54 · prototype

```
iree_status_t iree_vm_bytecode_block_list_initialize(uint32_t capacity,iree_allocator_t allocator,iree_vm_bytecode_block_list_t * out_block_list)
```

Комментарий исходника

```
Initializes a block list with the expected count of |capacity|.
The same |allocator| must be passed to
iree_vm_bytecode_block_list_deinitialize; the expectation is that the hosting
data structure already has a reference to the allocator.
```

<a id="sym-282964"></a>

## iree_vm_bytecode_block_list_deinitialize

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/block_list.h, строка 61 · prototype

```
void iree_vm_bytecode_block_list_deinitialize(iree_vm_bytecode_block_list_t * block_list,iree_allocator_t allocator)
```

Комментарий исходника

```
Deinitializes a block list using |allocator| if any heap allocations were
required (must be the same as passed to
iree_vm_bytecode_block_list_initialize).
```

<a id="sym-282965"></a>

## iree_vm_bytecode_block_list_insert

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/block_list.h, строка 67 · prototype

```
iree_status_t iree_vm_bytecode_block_list_insert(iree_vm_bytecode_block_list_t * block_list,uint32_t pc,iree_vm_bytecode_block_t ** out_block)
```

Комментарий исходника

```
Looks up a block at |pc| in the |block_list|. If not found the block is
inserted as declared. Returns the block. Fails if capacity is exceeded.
The returned |out_block| pointer is only valid until the next insertion.
```

<a id="sym-282966"></a>

## iree_vm_bytecode_block_list_find

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/block_list.h, строка 76 · prototype

```
iree_status_t iree_vm_bytecode_block_list_find(const iree_vm_bytecode_block_list_t * block_list,uint32_t pc,iree_host_size_t * out_ordinal)
```

Комментарий исходника

```
Finds the ordinal of the block with the given |pc| within the block list.
Note that these ordinals will change with each insertion and this is
generally only safe to use after the list has been completed.
If NOT_FOUND then |out_ordinal| will contain the index into the list of where
the block would be inserted.
```

<a id="sym-282967"></a>

## iree_vm_bytecode_block_list_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/block_list.h, строка 82 · prototype

```
iree_status_t iree_vm_bytecode_block_list_verify(const iree_vm_bytecode_block_list_t * block_list,iree_const_byte_span_t bytecode_data)
```

Комментарий исходника

```
Verifies that all blocks in the block list were defined and have proper
tracking in |bytecode_data|.
```

<a id="sym-282968"></a>

## iree_vm_bytecode_features_format

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/features.h, строка 20 · prototype

```
iree_string_view_t iree_vm_bytecode_features_format(iree_vm_FeatureBits_enum_t value,iree_bitfield_string_temp_t * out_temp)
```

Комментарий исходника

```
Formats a buffer usage bitfield as a string.
See iree_bitfield_format for usage.
```

<a id="sym-282969"></a>

## iree_vm_bytecode_available_features

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/features.h, строка 24 · prototype

```
iree_vm_FeatureBits_enum_t iree_vm_bytecode_available_features(void)
```

Комментарий исходника

```
Returns the features available in this build of the runtime.
```

<a id="sym-282970"></a>

## iree_vm_check_feature_mismatch

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/features.h, строка 29 · prototype

```
iree_status_t iree_vm_check_feature_mismatch(const char * file,int line,iree_vm_FeatureBits_enum_t required_features,iree_vm_FeatureBits_enum_t available_features)
```

Комментарий исходника

```
Returns a pretty status reported at |file|/|line| when one or more features
from |required_features| is missing from |available_features|.
Returns OK if all required features are available.
```

<a id="sym-282971"></a>

## iree_vm_isa_function_ordinal_is_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa.h, строка 74 · function

```
bool iree_vm_isa_function_ordinal_is_import(uint32_t ordinal)
```

AST · строки 74–76

```
75 Возвращает (ordinal & IREE_VM_ISA_FUNCTION_ORDINAL_IMPORT_BIT) != 0
```

<a id="sym-282972"></a>

## iree_vm_isa_function_ordinal_as_import

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa.h, строка 78 · function

```
uint32_t iree_vm_isa_function_ordinal_as_import(uint32_t ordinal)
```

AST · строки 78–81

```
80 Возвращает ordinal & ~IREE_VM_ISA_FUNCTION_ORDINAL_IMPORT_BIT
```

<a id="sym-282973"></a>

## iree_alignof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa.h, строка 93 · prototype

```
static_assert (==2,"Expecting byte alignment (to avoid padding)") iree_alignof(iree_vm_register_remap_list_t)
```

[Одноимённые определения макроса](macros.md#macro-2306)

<a id="sym-282974"></a>

## offsetof

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa.h, строка 95 · prototype

```
static_assert (==2,"Expect no padding in the struct") offsetof(iree_vm_register_remap_list_t,pairs)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-282975"></a>

## iree_vm_isa_align_pc

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 25 · function

```
iree_vm_source_offset_t iree_vm_isa_align_pc(iree_vm_source_offset_t pc,int alignment)
```

AST · строки 25–28

```
27 Возвращает (pc + (alignment - 1)) & ~(alignment - 1)
```

<a id="sym-282976"></a>

## iree_vm_isa_decode_u8

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 34 · function

```
uint8_t iree_vm_isa_decode_u8(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 34–38

```
37 Возвращает data[(*pc)++]
```

<a id="sym-282977"></a>

## iree_vm_isa_decode_u16

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 40 · function

```
uint16_t iree_vm_isa_decode_u16(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 40–46

```
43 Объявляет — const uint16_t v = iree_unaligned_load_le((const uint16_t*)&data[*pc]);
44 Обновляет *pc операцией += с 2
45 Возвращает v
```

<a id="sym-282978"></a>

## iree_vm_isa_decode_u32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 48 · function

```
uint32_t iree_vm_isa_decode_u32(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 48–54

```
51 Объявляет — const uint32_t v = iree_unaligned_load_le((const uint32_t*)&data[*pc]);
52 Обновляет *pc операцией += с 4
53 Возвращает v
```

<a id="sym-282979"></a>

## iree_vm_isa_decode_u64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 56 · function

```
uint64_t iree_vm_isa_decode_u64(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 56–62

```
59 Объявляет — const uint64_t v = iree_unaligned_load_le((const uint64_t*)&data[*pc]);
60 Обновляет *pc операцией += с 8
61 Возвращает v
```

<a id="sym-282980"></a>

## iree_vm_isa_decode_f32

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 64 · function

```
float iree_vm_isa_decode_f32(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 64–70

```
67 Объявляет — const float v = iree_unaligned_load_le((const float*)&data[*pc]);
68 Обновляет *pc операцией += с 4
69 Возвращает v
```

<a id="sym-282981"></a>

## iree_vm_isa_decode_f64

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 72 · function

```
double iree_vm_isa_decode_f64(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 72–78

```
75 Объявляет — const double v = iree_unaligned_load_le((const double*)&data[*pc]);
76 Обновляет *pc операцией += с 8
77 Возвращает v
```

<a id="sym-282982"></a>

## iree_vm_isa_decode_string_view

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 80 · function

```
iree_string_view_t iree_vm_isa_decode_string_view(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 80–87

```
83 Объявляет — const uint16_t n = iree_vm_isa_decode_u16(data, pc);
84 Объявляет — iree_string_view_t v = iree_make_string_view((const char*)&data[*pc], n);
85 Обновляет *pc операцией += с n
86 Возвращает v
```

<a id="sym-282983"></a>

## iree_vm_isa_decode_register_list_unchecked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 96 · function

```
const iree_vm_register_list_t * iree_vm_isa_decode_register_list_unchecked(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 96–105

```
99 Записывает в *pc значение iree_vm_isa_align_pc(*pc, IREE_REGISTER_ORDINAL_SIZE)
100 Объявляет — const iree_vm_register_list_t* list = (const iree_vm_register_list_t*)&data[*pc];
102 Записывает в *pc значение *pc + IREE_REGISTER_ORDINAL_SIZE + list->size * IREE_REGISTER_ORDINAL_SIZE
104 Возвращает list
```

<a id="sym-282984"></a>

## iree_vm_isa_decode_register_remap_list_unchecked

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/utils/isa_decoder.h, строка 110 · function

```
const iree_vm_register_remap_list_t * iree_vm_isa_decode_register_remap_list_unchecked(const uint8_t * IREE_RESTRICT data,iree_vm_source_offset_t * IREE_RESTRICT pc)
```

AST · строки 110–119

```
113 Записывает в *pc значение iree_vm_isa_align_pc(*pc, IREE_REGISTER_ORDINAL_SIZE)
114 Объявляет — const iree_vm_register_remap_list_t* list = (const iree_vm_register_remap_list_t*)&data[*pc];
116 Записывает в *pc значение *pc + IREE_REGISTER_ORDINAL_SIZE + list->size * 2 * IREE_REGISTER_ORDINAL_SIZE
118 Возвращает list
```

<a id="sym-282985"></a>

## iree_vm_bytecode_module_flatbuffer_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/verifier.h, строка 18 · prototype

```
iree_status_t iree_vm_bytecode_module_flatbuffer_verify(iree_const_byte_span_t archive_contents,iree_const_byte_span_t flatbuffer_contents,iree_host_size_t archive_rodata_offset)
```

Комментарий исходника

```
Verifies the structure of the FlatBuffer so that we can avoid doing so during
runtime. There are still some conditions we must be aware of (such as omitted
names on functions with internal linkage), however we shouldn't need to
bounds check anything within the FlatBuffer after this succeeds.
```

<a id="sym-282986"></a>

## iree_vm_bytecode_function_verify

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/bytecode/verifier.h, строка 34 · prototype

```
iree_status_t iree_vm_bytecode_function_verify(iree_vm_bytecode_module_t * module,uint16_t function_ordinal,iree_allocator_t scratch_allocator)
```

Комментарий исходника

```
Verifies the bytecode contained within the given |function_ordinal|.
Assumes that all information on |module| has been verified and only function
information requires verification.

NOTE: verification only checks that the function is well-formed and not that
it is correct or will execute successfully. The only thing this tries to
guarantee is that executing the bytecode won't cause a crash.

If verification requires transient allocations for tracking they will be made
from |scratch_allocator|. No allocation will live outside of the function and
callers may provide stack-based arenas.
```

<a id="sym-282987"></a>

## iree_vm_context_create

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 58 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_create(iree_vm_instance_t * instance,iree_vm_context_flags_t flags,iree_allocator_t allocator,iree_vm_context_t ** out_context)
```

Комментарий исходника

```
Creates a new context that uses the given |instance| for device management.
|out_context| must be released by the caller.
```

<a id="sym-282988"></a>

## iree_vm_context_create_with_modules

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 67 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_create_with_modules(iree_vm_instance_t * instance,iree_vm_context_flags_t flags,iree_host_size_t module_count,iree_vm_module_t ** modules,iree_allocator_t allocator,iree_vm_context_t ** out_context)
```

Комментарий исходника

```
Creates a new context with the given static set of modules.
This is equivalent to iree_vm_context_create+iree_vm_context_register_modules
but may be more efficient to allocate. Contexts created in this way cannot
have additional modules registered after creation.
|out_context| must be released by the caller.
```

<a id="sym-282989"></a>

## iree_vm_context_fork

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 76 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_fork(const iree_vm_context_t * parent_context,iree_allocator_t allocator,iree_vm_context_t ** out_child_context)
```

Комментарий исходника

```
Forks the provided |parent_context| into |out_child_context|.
The new context will have all of the same modules loaded and a shallow copy
of the per-module state. Modules may decide to retain subresources
by-reference or completely reinitialize themselves.
```

<a id="sym-282990"></a>

## iree_vm_context_retain

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 81 · prototype

```
IREE_API_EXPORT void iree_vm_context_retain(iree_vm_context_t * context)
```

Комментарий исходника

```
Retains the given |context| for the caller.
```

<a id="sym-282991"></a>

## iree_vm_context_release

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 84 · prototype

```
IREE_API_EXPORT void iree_vm_context_release(iree_vm_context_t * context)
```

Комментарий исходника

```
Releases the given |context| from the caller.
```

<a id="sym-282992"></a>

## iree_vm_context_instance

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 87 · prototype

```
IREE_API_EXPORT iree_vm_instance_t * iree_vm_context_instance(const iree_vm_context_t * context)
```

Комментарий исходника

```
Returns the instance this context was created within.
```

<a id="sym-282993"></a>

## iree_vm_context_id

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 92 · prototype

```
IREE_API_EXPORT iree_vm_context_id_t iree_vm_context_id(const iree_vm_context_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-282994"></a>

## iree_vm_context_flags

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 96 · prototype

```
IREE_API_EXPORT iree_vm_context_flags_t iree_vm_context_flags(const iree_vm_context_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-282995"></a>

## iree_vm_context_module_count

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 100 · prototype

```
IREE_API_EXPORT iree_host_size_t iree_vm_context_module_count(const iree_vm_context_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-282996"></a>

## iree_vm_context_module_at

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 103 · prototype

```
IREE_API_EXPORT iree_vm_module_t * iree_vm_context_module_at(const iree_vm_context_t * context,iree_host_size_t i)
```

Комментарий исходника

```
Returns the module registered at index |i| in |context|.
```

<a id="sym-282997"></a>

## iree_vm_context_register_modules

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 109 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_register_modules(iree_vm_context_t * context,iree_host_size_t module_count,iree_vm_module_t ** modules)
```

Комментарий исходника

```
Registers a list of modules with the context and resolves imports in the
order provided.
The modules will be retained by the context until destruction.
```

<a id="sym-282998"></a>

## iree_vm_context_freeze

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 118 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_freeze(iree_vm_context_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-282999"></a>

## iree_vm_context_state_resolver

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 123 · prototype

```
IREE_API_EXPORT iree_vm_state_resolver_t iree_vm_context_state_resolver(const iree_vm_context_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-283000"></a>

## iree_vm_context_resolve_module_state

Plugins/Experimental/NNERuntimeIREE/Source/ThirdParty/IREE/Include/iree/vm/context.h, строка 128 · prototype

```
IREE_API_EXPORT iree_status_t iree_vm_context_resolve_module_state(const iree_vm_context_t * context,iree_vm_module_t * module,iree_vm_module_state_t ** out_module_state)
```

Комментарий исходника

```
Sets |out_module_state| to the context-specific state for the given |module|.
The state is owned by the context and will only be live for as long as the
context is.
```

