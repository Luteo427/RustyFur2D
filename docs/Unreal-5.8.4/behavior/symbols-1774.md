# Записи 1773001–1774000

[По модулям](README.md) · [Предыдущий том](symbols-1773.md) · [Следующий том](symbols-1775.md)

<a id="sym-1773001"></a>

## cef_run_main_with_preferred_stack_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_app_win.h, строка 84 · prototype

```
CEF_EXPORT int cef_run_main_with_preferred_stack_size(mainPtr main,int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1773002"></a>

## cef_set_osmodal_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_app_win.h, строка 93 · prototype

```
CEF_EXPORT void cef_set_osmodal_loop(int osModalLoop)
```

Комментарий исходника

```

Set to true (1) before calling Windows APIs like TrackPopupMenu that enter a
modal message loop. Set to false (0) after exiting the modal message loop.
```

<a id="sym-1773003"></a>

## cef_dump_without_crashing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_dump_without_crashing_internal.h, строка 51 · prototype

```
CEF_EXPORT int cef_dump_without_crashing(long long mseconds_between_dumps,const char * function_name,const char * file_name,int line_number)
```

Комментарий исходника

```

cef_dump_without_crashing allows for capturing crash dumps in a throttled
manner. This function should only be called after CefInitialize has been
successfully called. For detailed behavior, usage instructions, and
considerations, refer to the documentation of DumpWithoutCrashing in
base/debug/dump_without_crashing.h.
```

<a id="sym-1773004"></a>

## cef_dump_without_crashing_unthrottled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_dump_without_crashing_internal.h, строка 62 · prototype

```
CEF_EXPORT int cef_dump_without_crashing_unthrottled()
```

Комментарий исходника

```

cef_dump_without_crashing_unthrottled allows for capturing crash dumps
without any throttling constraints. This function should also only be called
after CefInitialize has been successfully called. For detailed behavior,
usage instructions, and considerations, refer to the documentation of
DumpWithoutCrashingUnthrottled in base/debug/dump_without_crashing.h.
```

<a id="sym-1773005"></a>

## cef_get_min_log_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_logging_internal.h, строка 47 · prototype

```
CEF_EXPORT int cef_get_min_log_level(void)
```

Комментарий исходника

```

Gets the current log level.
```

<a id="sym-1773006"></a>

## cef_get_vlog_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_logging_internal.h, строка 53 · prototype

```
CEF_EXPORT int cef_get_vlog_level(const char * file_start,size_t N)
```

Комментарий исходника

```

Gets the current vlog level for the given file (usually taken from
__FILE__). Note that |N| is the size *with* the null terminator.
```

<a id="sym-1773007"></a>

## cef_log

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_logging_internal.h, строка 59 · prototype

```
CEF_EXPORT void cef_log(const char * file,int line,int severity,const char * message)
```

Комментарий исходника

```

Add a log message. See the LogSeverity defines for supported |severity|
values.
```

<a id="sym-1773008"></a>

## cef_string_list_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 49 · prototype

```
CEF_EXPORT cef_string_list_t cef_string_list_alloc(void)
```

Комментарий исходника

```

Allocate a new string map.
```

<a id="sym-1773009"></a>

## cef_string_list_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 54 · prototype

```
CEF_EXPORT size_t cef_string_list_size(cef_string_list_t list)
```

Комментарий исходника

```

Return the number of elements in the string list.
```

<a id="sym-1773010"></a>

## cef_string_list_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 60 · prototype

```
CEF_EXPORT int cef_string_list_value(cef_string_list_t list,size_t index,cef_string_t * value)
```

Комментарий исходника

```

Retrieve the value at the specified zero-based string list index. Returns
true (1) if the value was successfully retrieved.
```

<a id="sym-1773011"></a>

## cef_string_list_append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 67 · prototype

```
CEF_EXPORT void cef_string_list_append(cef_string_list_t list,const cef_string_t * value)
```

Комментарий исходника

```

Append a new value at the end of the string list.
```

<a id="sym-1773012"></a>

## cef_string_list_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 73 · prototype

```
CEF_EXPORT void cef_string_list_clear(cef_string_list_t list)
```

Комментарий исходника

```

Clear the string list.
```

<a id="sym-1773013"></a>

## cef_string_list_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 78 · prototype

```
CEF_EXPORT void cef_string_list_free(cef_string_list_t list)
```

Комментарий исходника

```

Free the string list.
```

<a id="sym-1773014"></a>

## cef_string_list_copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_list.h, строка 83 · prototype

```
CEF_EXPORT cef_string_list_t cef_string_list_copy(cef_string_list_t list)
```

Комментарий исходника

```

Creates a copy of an existing string list.
```

<a id="sym-1773015"></a>

## cef_string_map_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 49 · prototype

```
CEF_EXPORT cef_string_map_t cef_string_map_alloc(void)
```

Комментарий исходника

```

Allocate a new string map.
```

<a id="sym-1773016"></a>

## cef_string_map_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 54 · prototype

```
CEF_EXPORT size_t cef_string_map_size(cef_string_map_t map)
```

Комментарий исходника

```

Return the number of elements in the string map.
```

<a id="sym-1773017"></a>

## cef_string_map_find

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 59 · prototype

```
CEF_EXPORT int cef_string_map_find(cef_string_map_t map,const cef_string_t * key,cef_string_t * value)
```

Комментарий исходника

```

Return the value assigned to the specified key.
```

<a id="sym-1773018"></a>

## cef_string_map_key

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 66 · prototype

```
CEF_EXPORT int cef_string_map_key(cef_string_map_t map,size_t index,cef_string_t * key)
```

Комментарий исходника

```

Return the key at the specified zero-based string map index.
```

<a id="sym-1773019"></a>

## cef_string_map_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 73 · prototype

```
CEF_EXPORT int cef_string_map_value(cef_string_map_t map,size_t index,cef_string_t * value)
```

Комментарий исходника

```

Return the value at the specified zero-based string map index.
```

<a id="sym-1773020"></a>

## cef_string_map_append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 81 · prototype

```
CEF_EXPORT int cef_string_map_append(cef_string_map_t map,const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Append a new key/value pair at the end of the string map. If the key exists,
overwrite the existing value with a new value w/o changing the pair order.
```

<a id="sym-1773021"></a>

## cef_string_map_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 88 · prototype

```
CEF_EXPORT void cef_string_map_clear(cef_string_map_t map)
```

Комментарий исходника

```

Clear the string map.
```

<a id="sym-1773022"></a>

## cef_string_map_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_map.h, строка 93 · prototype

```
CEF_EXPORT void cef_string_map_free(cef_string_map_t map)
```

Комментарий исходника

```

Free the string map.
```

<a id="sym-1773023"></a>

## cef_string_multimap_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 50 · prototype

```
CEF_EXPORT cef_string_multimap_t cef_string_multimap_alloc(void)
```

Комментарий исходника

```

Allocate a new string multimap.
```

<a id="sym-1773024"></a>

## cef_string_multimap_size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 55 · prototype

```
CEF_EXPORT size_t cef_string_multimap_size(cef_string_multimap_t map)
```

Комментарий исходника

```

Return the number of elements in the string multimap.
```

<a id="sym-1773025"></a>

## cef_string_multimap_find_count

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 60 · prototype

```
CEF_EXPORT size_t cef_string_multimap_find_count(cef_string_multimap_t map,const cef_string_t * key)
```

Комментарий исходника

```

Return the number of values with the specified key.
```

<a id="sym-1773026"></a>

## cef_string_multimap_enumerate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 66 · prototype

```
CEF_EXPORT int cef_string_multimap_enumerate(cef_string_multimap_t map,const cef_string_t * key,size_t value_index,cef_string_t * value)
```

Комментарий исходника

```

Return the value_index-th value with the specified key.
```

<a id="sym-1773027"></a>

## cef_string_multimap_key

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 74 · prototype

```
CEF_EXPORT int cef_string_multimap_key(cef_string_multimap_t map,size_t index,cef_string_t * key)
```

Комментарий исходника

```

Return the key at the specified zero-based string multimap index.
```

<a id="sym-1773028"></a>

## cef_string_multimap_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 81 · prototype

```
CEF_EXPORT int cef_string_multimap_value(cef_string_multimap_t map,size_t index,cef_string_t * value)
```

Комментарий исходника

```

Return the value at the specified zero-based string multimap index.
```

<a id="sym-1773029"></a>

## cef_string_multimap_append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 88 · prototype

```
CEF_EXPORT int cef_string_multimap_append(cef_string_multimap_t map,const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Append a new key/value pair at the end of the string multimap.
```

<a id="sym-1773030"></a>

## cef_string_multimap_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 95 · prototype

```
CEF_EXPORT void cef_string_multimap_clear(cef_string_multimap_t map)
```

Комментарий исходника

```

Clear the string multimap.
```

<a id="sym-1773031"></a>

## cef_string_multimap_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_multimap.h, строка 100 · prototype

```
CEF_EXPORT void cef_string_multimap_free(cef_string_multimap_t map)
```

Комментарий исходника

```

Free the string multimap.
```

<a id="sym-1773032"></a>

## cef_string_wide_set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 95 · prototype

```
CEF_EXPORT int cef_string_wide_set(const wchar_t * src,size_t src_len,cef_string_wide_t * output,int copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773033"></a>

## cef_string_utf8_set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 99 · prototype

```
CEF_EXPORT int cef_string_utf8_set(const char * src,size_t src_len,cef_string_utf8_t * output,int copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773034"></a>

## cef_string_utf16_set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 103 · prototype

```
CEF_EXPORT int cef_string_utf16_set(const char16_t * src,size_t src_len,cef_string_utf16_t * output,int copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773035"></a>

## cef_string_wide_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 123 · prototype

```
CEF_EXPORT void cef_string_wide_clear(cef_string_wide_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773036"></a>

## cef_string_utf8_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 124 · prototype

```
CEF_EXPORT void cef_string_utf8_clear(cef_string_utf8_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773037"></a>

## cef_string_utf16_clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 125 · prototype

```
CEF_EXPORT void cef_string_utf16_clear(cef_string_utf16_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773038"></a>

## cef_string_wide_cmp

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 131 · prototype

```
CEF_EXPORT int cef_string_wide_cmp(const cef_string_wide_t * str1,const cef_string_wide_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773039"></a>

## cef_string_utf8_cmp

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 133 · prototype

```
CEF_EXPORT int cef_string_utf8_cmp(const cef_string_utf8_t * str1,const cef_string_utf8_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773040"></a>

## cef_string_utf16_cmp

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 135 · prototype

```
CEF_EXPORT int cef_string_utf16_cmp(const cef_string_utf16_t * str1,const cef_string_utf16_t * str2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773041"></a>

## cef_string_wide_to_utf8

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 145 · prototype

```
CEF_EXPORT int cef_string_wide_to_utf8(const wchar_t * src,size_t src_len,cef_string_utf8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773042"></a>

## cef_string_utf8_to_wide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 148 · prototype

```
CEF_EXPORT int cef_string_utf8_to_wide(const char * src,size_t src_len,cef_string_wide_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773043"></a>

## cef_string_wide_to_utf16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 152 · prototype

```
CEF_EXPORT int cef_string_wide_to_utf16(const wchar_t * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773044"></a>

## cef_string_utf16_to_wide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 155 · prototype

```
CEF_EXPORT int cef_string_utf16_to_wide(const char16_t * src,size_t src_len,cef_string_wide_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773045"></a>

## cef_string_utf8_to_utf16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 159 · prototype

```
CEF_EXPORT int cef_string_utf8_to_utf16(const char * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773046"></a>

## cef_string_utf16_to_utf8

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 162 · prototype

```
CEF_EXPORT int cef_string_utf16_to_utf8(const char16_t * src,size_t src_len,cef_string_utf8_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773047"></a>

## cef_string_ascii_to_wide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 172 · prototype

```
CEF_EXPORT int cef_string_ascii_to_wide(const char * src,size_t src_len,cef_string_wide_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773048"></a>

## cef_string_ascii_to_utf16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 175 · prototype

```
CEF_EXPORT int cef_string_ascii_to_utf16(const char * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773049"></a>

## cef_string_userfree_wide_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 194 · prototype

```
CEF_EXPORT cef_string_userfree_wide_t cef_string_userfree_wide_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773050"></a>

## cef_string_userfree_utf8_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 195 · prototype

```
CEF_EXPORT cef_string_userfree_utf8_t cef_string_userfree_utf8_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773051"></a>

## cef_string_userfree_utf16_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 196 · prototype

```
CEF_EXPORT cef_string_userfree_utf16_t cef_string_userfree_utf16_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773052"></a>

## cef_string_userfree_wide_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 203 · prototype

```
CEF_EXPORT void cef_string_userfree_wide_free(cef_string_userfree_wide_t str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773053"></a>

## cef_string_userfree_utf8_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 204 · prototype

```
CEF_EXPORT void cef_string_userfree_utf8_free(cef_string_userfree_utf8_t str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773054"></a>

## cef_string_userfree_utf16_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 205 · prototype

```
CEF_EXPORT void cef_string_userfree_utf16_free(cef_string_userfree_utf16_t str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773055"></a>

## cef_string_utf16_to_lower

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 212 · prototype

```
CEF_EXPORT int cef_string_utf16_to_lower(const char16_t * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773056"></a>

## cef_string_utf16_to_upper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_types.h, строка 215 · prototype

```
CEF_EXPORT int cef_string_utf16_to_upper(const char16_t * src,size_t src_len,cef_string_utf16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773057"></a>

## CefStringTraitsWide::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 51 · function

```
void CefStringTraitsWide::clear(struct_type * s)
```

Передаёт управление cef_string_wide_clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает cef_string_wide_clear(s)
```

<a id="sym-1773058"></a>

## CefStringTraitsWide::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 52 · function

```
int CefStringTraitsWide::set(const char_type * src,size_t src_size,struct_type * output,int copy)
```

Возвращает результат cef_string_wide_set с аргументами src, src_size, output, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–57

```
56 Возвращает cef_string_wide_set(src, src_size, output, copy)
```

<a id="sym-1773059"></a>

## CefStringTraitsWide::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 58 · function

```
int CefStringTraitsWide::compare(const struct_type * s1,const struct_type * s2)
```

Возвращает результат cef_string_wide_cmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает cef_string_wide_cmp(s1, s2)
```

<a id="sym-1773060"></a>

## CefStringTraitsWide::userfree_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 61 · function

```
userfree_struct_type CefStringTraitsWide::userfree_alloc()
```

Возвращает результат cef_string_userfree_wide_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает cef_string_userfree_wide_alloc()
```

<a id="sym-1773061"></a>

## CefStringTraitsWide::userfree_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 64 · function

```
void CefStringTraitsWide::userfree_free(userfree_struct_type ufs)
```

Возвращает результат cef_string_userfree_wide_free с аргументами ufs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает cef_string_userfree_wide_free(ufs)
```

<a id="sym-1773062"></a>

## CefStringTraitsWide::from_ascii

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 69 · function

```
bool CefStringTraitsWide::from_ascii(const char * str,size_t len,struct_type * s)
```

AST · строки 69–71

```
70 Возвращает cef_string_ascii_to_wide(str, len, s) ? true : false
```

<a id="sym-1773063"></a>

## CefStringTraitsWide::to_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 72 · function

```
std::string CefStringTraitsWide::to_string(const struct_type * s)
```

AST · строки 72–82

```
73 Объявляет — cef_string_utf8_t cstr;
74 Вызывает memset(&cstr, 0, sizeof(cstr))
75 Вызывает cef_string_wide_to_utf8(s->str, s->length, &cstr)
76 Объявляет — std::string str;
77 Если (cstr.length > 0)
78   Записывает в str значение std::string(cstr.str, cstr.length)
80 Вызывает cef_string_utf8_clear(&cstr)
81 Возвращает str
```

<a id="sym-1773064"></a>

## CefStringTraitsWide::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 83 · function

```
bool CefStringTraitsWide::from_string(const std::string::value_type * data,size_t length,struct_type * s)
```

AST · строки 83–87

```
86 Возвращает cef_string_utf8_to_wide(data, length, s) ? true : false
```

<a id="sym-1773065"></a>

## CefStringTraitsWide::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 88 · function

```
bool CefStringTraitsWide::from_string(const std::string & str,struct_type * s)
```

AST · строки 88–90

```
89 Возвращает from_string(str.data(), str.length(), s)
```

<a id="sym-1773066"></a>

## CefStringTraitsWide::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 91 · function

```
std::wstring CefStringTraitsWide::to_wstring(const struct_type * s)
```

Возвращает результат std::wstring с аргументами s->str, s->length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает std::wstring(s->str, s->length)
```

<a id="sym-1773067"></a>

## CefStringTraitsWide::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 94 · function

```
bool CefStringTraitsWide::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 94–98

```
97 Возвращает cef_string_wide_set(data, length, s, true) ? true : false
```

<a id="sym-1773068"></a>

## CefStringTraitsWide::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 99 · function

```
bool CefStringTraitsWide::from_wstring(const std::wstring & str,struct_type * s)
```

AST · строки 99–101

```
100 Возвращает from_wstring(str.data(), str.length(), s)
```

<a id="sym-1773069"></a>

## CefStringTraitsWide::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 103 · function

```
std::u16string CefStringTraitsWide::to_string16(const struct_type * s)
```

AST · строки 103–114

```
104 Объявляет — cef_string_utf16_t cstr;
105 Вызывает memset(&cstr, 0, sizeof(cstr))
106 Вызывает cef_string_wide_to_utf16(s->str, s->length, &cstr)
107 Объявляет — std::u16string str;
108 Если (cstr.length > 0)
109   Записывает в str значение std::u16string( reinterpret_cast<std::u16string::value_type*>(cstr.str), cstr.length)
112 Вызывает cef_string_utf16_clear(&cstr)
113 Возвращает str
```

<a id="sym-1773070"></a>

## CefStringTraitsWide::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 115 · function

```
bool CefStringTraitsWide::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 115–122

```
118 Возвращает cef_string_utf16_to_wide(reinterpret_cast<const char16_t*>(data), length, s) ? true : false
```

<a id="sym-1773071"></a>

## CefStringTraitsWide::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 124 · function

```
std::u16string CefStringTraitsWide::to_string16(const struct_type * s)
```

AST · строки 124–127

```
125 Возвращает std::u16string( reinterpret_cast<const std::u16string::value_type*>(s->str), s->length)
```

<a id="sym-1773072"></a>

## CefStringTraitsWide::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 128 · function

```
bool CefStringTraitsWide::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 128–135

```
131 Возвращает cef_string_wide_set(reinterpret_cast<const wchar_t*>(data), length, s, true) ? true : false
```

<a id="sym-1773073"></a>

## CefStringTraitsWide::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 137 · function

```
bool CefStringTraitsWide::from_string16(const std::u16string & str,struct_type * s)
```

AST · строки 137–139

```
138 Возвращает from_string16(str.data(), str.length(), s)
```

<a id="sym-1773074"></a>

## CefStringTraitsUTF8::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 150 · function

```
void CefStringTraitsUTF8::clear(struct_type * s)
```

Передаёт управление cef_string_utf8_clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает cef_string_utf8_clear(s)
```

<a id="sym-1773075"></a>

## CefStringTraitsUTF8::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 151 · function

```
int CefStringTraitsUTF8::set(const char_type * src,size_t src_size,struct_type * output,int copy)
```

Возвращает результат cef_string_utf8_set с аргументами src, src_size, output, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–156

```
155 Возвращает cef_string_utf8_set(src, src_size, output, copy)
```

<a id="sym-1773076"></a>

## CefStringTraitsUTF8::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 157 · function

```
int CefStringTraitsUTF8::compare(const struct_type * s1,const struct_type * s2)
```

Возвращает результат cef_string_utf8_cmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–159

```
158 Возвращает cef_string_utf8_cmp(s1, s2)
```

<a id="sym-1773077"></a>

## CefStringTraitsUTF8::userfree_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 160 · function

```
userfree_struct_type CefStringTraitsUTF8::userfree_alloc()
```

Возвращает результат cef_string_userfree_utf8_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает cef_string_userfree_utf8_alloc()
```

<a id="sym-1773078"></a>

## CefStringTraitsUTF8::userfree_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 163 · function

```
void CefStringTraitsUTF8::userfree_free(userfree_struct_type ufs)
```

Возвращает результат cef_string_userfree_utf8_free с аргументами ufs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает cef_string_userfree_utf8_free(ufs)
```

<a id="sym-1773079"></a>

## CefStringTraitsUTF8::from_ascii

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 168 · function

```
bool CefStringTraitsUTF8::from_ascii(const char * str,size_t len,struct_type * s)
```

AST · строки 168–170

```
169 Возвращает cef_string_utf8_copy(str, len, s) ? true : false
```

<a id="sym-1773080"></a>

## CefStringTraitsUTF8::to_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 171 · function

```
std::string CefStringTraitsUTF8::to_string(const struct_type * s)
```

Возвращает результат std::string с аргументами s->str, s->length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает std::string(s->str, s->length)
```

<a id="sym-1773081"></a>

## CefStringTraitsUTF8::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 174 · function

```
bool CefStringTraitsUTF8::from_string(const std::string::value_type * data,size_t length,struct_type * s)
```

AST · строки 174–178

```
177 Возвращает cef_string_utf8_copy(data, length, s) ? true : false
```

<a id="sym-1773082"></a>

## CefStringTraitsUTF8::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 179 · function

```
bool CefStringTraitsUTF8::from_string(const std::string & str,struct_type * s)
```

AST · строки 179–181

```
180 Возвращает from_string(str.c_str(), str.length(), s)
```

<a id="sym-1773083"></a>

## CefStringTraitsUTF8::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 182 · function

```
std::wstring CefStringTraitsUTF8::to_wstring(const struct_type * s)
```

AST · строки 182–192

```
183 Объявляет — cef_string_wide_t cstr;
184 Вызывает memset(&cstr, 0, sizeof(cstr))
185 Вызывает cef_string_utf8_to_wide(s->str, s->length, &cstr)
186 Объявляет — std::wstring str;
187 Если (cstr.length > 0)
188   Записывает в str значение std::wstring(cstr.str, cstr.length)
190 Вызывает cef_string_wide_clear(&cstr)
191 Возвращает str
```

<a id="sym-1773084"></a>

## CefStringTraitsUTF8::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 193 · function

```
bool CefStringTraitsUTF8::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 193–197

```
196 Возвращает cef_string_wide_to_utf8(data, length, s) ? true : false
```

<a id="sym-1773085"></a>

## CefStringTraitsUTF8::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 198 · function

```
bool CefStringTraitsUTF8::from_wstring(const std::wstring & str,struct_type * s)
```

AST · строки 198–200

```
199 Возвращает from_wstring(str.data(), str.length(), s)
```

<a id="sym-1773086"></a>

## CefStringTraitsUTF8::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 201 · function

```
std::u16string CefStringTraitsUTF8::to_string16(const struct_type * s)
```

AST · строки 201–212

```
202 Объявляет — cef_string_utf16_t cstr;
203 Вызывает memset(&cstr, 0, sizeof(cstr))
204 Вызывает cef_string_utf8_to_utf16(s->str, s->length, &cstr)
205 Объявляет — std::u16string str;
206 Если (cstr.length > 0)
207   Записывает в str значение std::u16string( reinterpret_cast<std::u16string::value_type*>(cstr.str), cstr.length)
210 Вызывает cef_string_utf16_clear(&cstr)
211 Возвращает str
```

<a id="sym-1773087"></a>

## CefStringTraitsUTF8::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 213 · function

```
bool CefStringTraitsUTF8::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 213–220

```
216 Возвращает cef_string_utf16_to_utf8(reinterpret_cast<const char16_t*>(data), length, s) ? true : false
```

<a id="sym-1773088"></a>

## CefStringTraitsUTF8::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 221 · function

```
bool CefStringTraitsUTF8::from_string16(const std::u16string & str,struct_type * s)
```

AST · строки 221–223

```
222 Возвращает from_string16(str.data(), str.length(), s)
```

<a id="sym-1773089"></a>

## CefStringTraitsUTF16::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 234 · function

```
void CefStringTraitsUTF16::clear(struct_type * s)
```

Передаёт управление cef_string_utf16_clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает cef_string_utf16_clear(s)
```

<a id="sym-1773090"></a>

## CefStringTraitsUTF16::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 235 · function

```
int CefStringTraitsUTF16::set(const char_type * src,size_t src_size,struct_type * output,int copy)
```

Возвращает результат cef_string_utf16_set с аргументами src, src_size, output, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–240

```
239 Возвращает cef_string_utf16_set(src, src_size, output, copy)
```

<a id="sym-1773091"></a>

## CefStringTraitsUTF16::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 241 · function

```
int CefStringTraitsUTF16::compare(const struct_type * s1,const struct_type * s2)
```

Возвращает результат cef_string_utf16_cmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–243

```
242 Возвращает cef_string_utf16_cmp(s1, s2)
```

<a id="sym-1773092"></a>

## CefStringTraitsUTF16::userfree_alloc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 244 · function

```
userfree_struct_type CefStringTraitsUTF16::userfree_alloc()
```

Возвращает результат cef_string_userfree_utf16_alloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–246

```
245 Возвращает cef_string_userfree_utf16_alloc()
```

<a id="sym-1773093"></a>

## CefStringTraitsUTF16::userfree_free

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 247 · function

```
void CefStringTraitsUTF16::userfree_free(userfree_struct_type ufs)
```

Возвращает результат cef_string_userfree_utf16_free с аргументами ufs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает cef_string_userfree_utf16_free(ufs)
```

<a id="sym-1773094"></a>

## CefStringTraitsUTF16::from_ascii

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 252 · function

```
bool CefStringTraitsUTF16::from_ascii(const char * str,size_t len,struct_type * s)
```

AST · строки 252–254

```
253 Возвращает cef_string_ascii_to_utf16(str, len, s) ? true : false
```

<a id="sym-1773095"></a>

## CefStringTraitsUTF16::to_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 255 · function

```
std::string CefStringTraitsUTF16::to_string(const struct_type * s)
```

AST · строки 255–265

```
256 Объявляет — cef_string_utf8_t cstr;
257 Вызывает memset(&cstr, 0, sizeof(cstr))
258 Вызывает cef_string_utf16_to_utf8(s->str, s->length, &cstr)
259 Объявляет — std::string str;
260 Если (cstr.length > 0)
261   Записывает в str значение std::string(cstr.str, cstr.length)
263 Вызывает cef_string_utf8_clear(&cstr)
264 Возвращает str
```

<a id="sym-1773096"></a>

## CefStringTraitsUTF16::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 266 · function

```
bool CefStringTraitsUTF16::from_string(const std::string::value_type * data,size_t length,struct_type * s)
```

AST · строки 266–270

```
269 Возвращает cef_string_utf8_to_utf16(data, length, s) ? true : false
```

<a id="sym-1773097"></a>

## CefStringTraitsUTF16::from_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 271 · function

```
bool CefStringTraitsUTF16::from_string(const std::string & str,struct_type * s)
```

AST · строки 271–273

```
272 Возвращает from_string(str.data(), str.length(), s)
```

<a id="sym-1773098"></a>

## CefStringTraitsUTF16::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 275 · function

```
std::wstring CefStringTraitsUTF16::to_wstring(const struct_type * s)
```

AST · строки 275–285

```
276 Объявляет — cef_string_wide_t cstr;
277 Вызывает memset(&cstr, 0, sizeof(cstr))
278 Вызывает cef_string_utf16_to_wide(s->str, s->length, &cstr)
279 Объявляет — std::wstring str;
280 Если (cstr.length > 0)
281   Записывает в str значение std::wstring(cstr.str, cstr.length)
283 Вызывает cef_string_wide_clear(&cstr)
284 Возвращает str
```

<a id="sym-1773099"></a>

## CefStringTraitsUTF16::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 286 · function

```
bool CefStringTraitsUTF16::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 286–290

```
289 Возвращает cef_string_wide_to_utf16(data, length, s) ? true : false
```

<a id="sym-1773100"></a>

## CefStringTraitsUTF16::to_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 292 · function

```
std::wstring CefStringTraitsUTF16::to_wstring(const struct_type * s)
```

AST · строки 292–294

```
293 Возвращает std::wstring(reinterpret_cast<wchar_t*>(s->str), s->length)
```

<a id="sym-1773101"></a>

## CefStringTraitsUTF16::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 295 · function

```
bool CefStringTraitsUTF16::from_wstring(const std::wstring::value_type * data,size_t length,struct_type * s)
```

AST · строки 295–302

```
298 Возвращает cef_string_utf16_set(reinterpret_cast<const char16_t*>(data), length, s, true) ? true : false
```

<a id="sym-1773102"></a>

## CefStringTraitsUTF16::from_wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 304 · function

```
bool CefStringTraitsUTF16::from_wstring(const std::wstring & str,struct_type * s)
```

AST · строки 304–306

```
305 Возвращает from_wstring(str.data(), str.length(), s)
```

<a id="sym-1773103"></a>

## CefStringTraitsUTF16::to_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 307 · function

```
std::u16string CefStringTraitsUTF16::to_string16(const struct_type * s)
```

AST · строки 307–310

```
308 Возвращает std::u16string( reinterpret_cast<const std::u16string::value_type*>(s->str), s->length)
```

<a id="sym-1773104"></a>

## CefStringTraitsUTF16::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 311 · function

```
bool CefStringTraitsUTF16::from_string16(const std::u16string::value_type * data,size_t length,struct_type * s)
```

AST · строки 311–318

```
314 Возвращает cef_string_utf16_set(reinterpret_cast<const char16_t*>(data), length, s, true) ? true : false
```

<a id="sym-1773105"></a>

## CefStringTraitsUTF16::from_string16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 319 · function

```
bool CefStringTraitsUTF16::from_string16(const std::u16string & str,struct_type * s)
```

AST · строки 319–321

```
320 Возвращает from_string16(str.data(), str.length(), s)
```

<a id="sym-1773106"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 365 · function

```
CefStringBase::CefStringBase()
```

AST · строки 365–365

```
365 Инициализирует — : string_(NULL), owner_(false)
365 Пустое тело функции.
```

<a id="sym-1773107"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 370 · function

```
CefStringBase::CefStringBase(const CefStringBase & str)
```

AST · строки 370–372

```
370 Инициализирует — : string_(NULL), owner_(false)
371 Вызывает FromString(str.c_str(), str.length(), true)
```

<a id="sym-1773108"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 379 · function

```
CefStringBase::CefStringBase(const std::string & src)
```

AST · строки 379–381

```
379 Инициализирует — : string_(NULL), owner_(false)
380 Вызывает FromString(src)
```

<a id="sym-1773109"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 382 · function

```
CefStringBase::CefStringBase(const char * src,size_t length=0)
```

AST · строки 382–387

```
383 Инициализирует — : string_(NULL), owner_(false)
384 Если (src)
385   Вызывает FromString(src, length)
```

<a id="sym-1773110"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 394 · function

```
CefStringBase::CefStringBase(const std::wstring & src)
```

AST · строки 394–396

```
394 Инициализирует — : string_(NULL), owner_(false)
395 Вызывает FromWString(src)
```

<a id="sym-1773111"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 397 · function

```
CefStringBase::CefStringBase(const wchar_t * src,size_t length=0)
```

AST · строки 397–402

```
398 Инициализирует — : string_(NULL), owner_(false)
399 Если (src)
400   Вызывает FromWString(src, length)
```

<a id="sym-1773112"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 409 · function

```
CefStringBase::CefStringBase(const std::u16string & src)
```

AST · строки 409–411

```
409 Инициализирует — : string_(NULL), owner_(false)
410 Вызывает FromString16(src)
```

<a id="sym-1773113"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 412 · function

```
CefStringBase::CefStringBase(const std::u16string::value_type * src,size_t length=0)
```

AST · строки 412–417

```
413 Инициализирует — : string_(NULL), owner_(false)
414 Если (src)
415   Вызывает FromString16(src, length)
```

<a id="sym-1773114"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 425 · function

```
CefStringBase::CefStringBase(const char_type * src,size_t src_len,bool copy)
```

AST · строки 425–430

```
426 Инициализирует — : string_(NULL), owner_(false)
427 Если (src && src_len > 0)
428   Вызывает FromString(src, src_len, copy)
```

<a id="sym-1773115"></a>

## CefStringBase::CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 437 · function

```
CefStringBase::CefStringBase(const struct_type * src)
```

AST · строки 437–443

```
437 Инициализирует — : string_(NULL), owner_(false)
438 Если (!src)
439   Завершает вызов без значения
442 Вызывает Attach(const_cast<struct_type*>(src), false)
```

<a id="sym-1773116"></a>

## CefStringBase::~CefStringBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 445 · function

```
CefStringBase::~CefStringBase()
```

Передаёт управление ClearAndFree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–445

```
445 Вызывает ClearAndFree()
```

<a id="sym-1773117"></a>

## CefStringBase::c_str

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 453 · function

```
const char_type * CefStringBase::c_str() const
```

AST · строки 453–453

```
453 Возвращает (string_ ? string_->str : NULL)
```

<a id="sym-1773118"></a>

## CefStringBase::length

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 458 · function

```
size_t CefStringBase::length() const
```

AST · строки 458–458

```
458 Возвращает (string_ ? string_->length : 0)
```

<a id="sym-1773119"></a>

## CefStringBase::size

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 463 · function

```
size_t CefStringBase::size() const
```

Возвращает результат length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает length()
```

<a id="sym-1773120"></a>

## CefStringBase::empty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 468 · function

```
bool CefStringBase::empty() const
```

AST · строки 468–468

```
468 Возвращает (string_ == NULL || string_->length == 0)
```

<a id="sym-1773121"></a>

## CefStringBase::compare

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 473 · function

```
int CefStringBase::compare(const CefStringBase & str) const
```

AST · строки 473–484

```
474 Если (empty() && str.empty())
475   Возвращает 0
477 Если (empty())
478   Возвращает -1
480 Если (str.empty())
481   Возвращает 1
483 Возвращает traits::compare(string_, str.GetStruct())
```

<a id="sym-1773122"></a>

## CefStringBase::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 489 · function

```
void CefStringBase::clear()
```

AST · строки 489–493

```
490 Если (string_)
491   Вызывает traits::clear(string_)
```

<a id="sym-1773123"></a>

## CefStringBase::swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 498 · function

```
void CefStringBase::swap(CefStringBase & str)
```

AST · строки 498–505

```
499 Объявляет — struct_type* tmp_string = string_;
500 Объявляет — bool tmp_owner = owner_;
501 Записывает в string_ значение str.string_
502 Записывает в owner_ значение str.owner_
503 Записывает в str.string_ значение tmp_string
504 Записывает в str.owner_ значение tmp_owner
```

<a id="sym-1773124"></a>

## CefStringBase::IsOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 512 · function

```
bool CefStringBase::IsOwner() const
```

AST · строки 512–512

```
512 Возвращает owner_
```

<a id="sym-1773125"></a>

## CefStringBase::GetStruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 518 · function

```
const struct_type * CefStringBase::GetStruct() const
```

AST · строки 518–518

```
518 Возвращает string_
```

<a id="sym-1773126"></a>

## CefStringBase::GetWritableStruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 524 · function

```
struct_type * CefStringBase::GetWritableStruct()
```

AST · строки 524–527

```
525 Вызывает AllocIfNeeded()
526 Возвращает string_
```

<a id="sym-1773127"></a>

## CefStringBase::ClearAndFree

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 533 · function

```
void CefStringBase::ClearAndFree()
```

AST · строки 533–543

```
534 Если (!string_)
535   Завершает вызов без значения
537 Если (owner_)
538   Вызывает clear()
539   Операция — delete string_
541 Записывает в string_ значение NULL
542 Записывает в owner_ значение false
```

<a id="sym-1773128"></a>

## CefStringBase::Attach

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 549 · function

```
void CefStringBase::Attach(struct_type * str,bool owner)
```

AST · строки 549–555

```
551 Вызывает ClearAndFree()
553 Записывает в string_ значение str
554 Записывает в owner_ значение owner
```

<a id="sym-1773129"></a>

## CefStringBase::AttachToUserFree

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 562 · function

```
void CefStringBase::AttachToUserFree(userfree_struct_type str)
```

AST · строки 562–577

```
564 Вызывает ClearAndFree()
566 Если (!str)
567   Завершает вызов без значения
570 Вызывает AllocIfNeeded()
571 Записывает в owner_ значение true
572 Вызывает memcpy(string_, str, sizeof(struct_type))
575 Вызывает memset(str, 0, sizeof(struct_type))
576 Вызывает traits::userfree_free(str)
```

<a id="sym-1773130"></a>

## CefStringBase::Detach

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 584 · function

```
void CefStringBase::Detach()
```

AST · строки 584–587

```
585 Записывает в string_ значение NULL
586 Записывает в owner_ значение false
```

<a id="sym-1773131"></a>

## CefStringBase::DetachToUserFree

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 594 · function

```
userfree_struct_type CefStringBase::DetachToUserFree()
```

AST · строки 594–613

```
595 Если (empty())
596   Возвращает NULL
599 Объявляет — userfree_struct_type str = traits::userfree_alloc();
600 Если (owner_)
602   Вызывает memcpy(str, string_, sizeof(struct_type))
604   Вызывает memset(string_, 0, sizeof(struct_type))
605 Иначе
607   Вызывает traits::set(string_->str, string_->length, str, /*copy=*/true)
610 Вызывает ClearAndFree()
612 Возвращает str
```

<a id="sym-1773132"></a>

## CefStringBase::FromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 621 · function

```
bool CefStringBase::FromString(const char_type * src,size_t src_len,bool copy)
```

AST · строки 621–628

```
622 Если (src == NULL || src_len == 0)
623   Вызывает clear()
624   Возвращает true
626 Вызывает AllocIfNeeded()
627 Возвращает traits::set(src, src_len, string_, copy) ? true : false
```

<a id="sym-1773133"></a>

## CefStringBase::FromASCII

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 635 · function

```
bool CefStringBase::FromASCII(const char * str)
```

AST · строки 635–643

```
636 Объявляет — size_t len = str ? strlen(str) : 0;
637 Если (len == 0)
638   Вызывает clear()
639   Возвращает true
641 Вызывает AllocIfNeeded()
642 Возвращает traits::from_ascii(str, len, string_)
```

<a id="sym-1773134"></a>

## CefStringBase::ToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 649 · function

```
std::string CefStringBase::ToString() const
```

AST · строки 649–654

```
650 Если (empty())
651   Возвращает std::string()
653 Возвращает traits::to_string(string_)
```

<a id="sym-1773135"></a>

## CefStringBase::FromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 661 · function

```
bool CefStringBase::FromString(const std::string & str)
```

AST · строки 661–668

```
662 Если (str.empty())
663   Вызывает clear()
664   Возвращает true
666 Вызывает AllocIfNeeded()
667 Возвращает traits::from_string(str, string_)
```

<a id="sym-1773136"></a>

## CefStringBase::FromString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 675 · function

```
bool CefStringBase::FromString(const std::string::value_type * data,size_t length=0)
```

AST · строки 675–685

```
676 Если (data && length == 0)
677   Записывает в length значение std::char_traits<std::string::value_type>::length(data)
679 Если (!data || length == 0)
680   Вызывает clear()
681   Возвращает true
683 Вызывает AllocIfNeeded()
684 Возвращает traits::from_string(data, length, string_)
```

<a id="sym-1773137"></a>

## CefStringBase::ToWString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 691 · function

```
std::wstring CefStringBase::ToWString() const
```

AST · строки 691–696

```
692 Если (empty())
693   Возвращает std::wstring()
695 Возвращает traits::to_wstring(string_)
```

<a id="sym-1773138"></a>

## CefStringBase::FromWString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 703 · function

```
bool CefStringBase::FromWString(const std::wstring & str)
```

AST · строки 703–710

```
704 Если (str.empty())
705   Вызывает clear()
706   Возвращает true
708 Вызывает AllocIfNeeded()
709 Возвращает traits::from_wstring(str, string_)
```

<a id="sym-1773139"></a>

## CefStringBase::FromWString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 717 · function

```
bool CefStringBase::FromWString(const std::wstring::value_type * data,size_t length=0)
```

AST · строки 717–727

```
718 Если (data && length == 0)
719   Записывает в length значение std::char_traits<std::wstring::value_type>::length(data)
721 Если (!data || length == 0)
722   Вызывает clear()
723   Возвращает true
725 Вызывает AllocIfNeeded()
726 Возвращает traits::from_wstring(data, length, string_)
```

<a id="sym-1773140"></a>

## CefStringBase::ToString16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 733 · function

```
std::u16string CefStringBase::ToString16() const
```

AST · строки 733–738

```
734 Если (empty())
735   Возвращает std::u16string()
737 Возвращает traits::to_string16(string_)
```

<a id="sym-1773141"></a>

## CefStringBase::FromString16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 745 · function

```
bool CefStringBase::FromString16(const std::u16string & str)
```

AST · строки 745–752

```
746 Если (str.empty())
747   Вызывает clear()
748   Возвращает true
750 Вызывает AllocIfNeeded()
751 Возвращает traits::from_string16(str, string_)
```

<a id="sym-1773142"></a>

## CefStringBase::FromString16

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 759 · function

```
bool CefStringBase::FromString16(const std::u16string::value_type * data,size_t length=0)
```

AST · строки 759–769

```
760 Если (data && length == 0)
761   Записывает в length значение std::char_traits<std::u16string::value_type>::length(data)
763 Если (!data || length == 0)
764   Вызывает clear()
765   Возвращает true
767 Вызывает AllocIfNeeded()
768 Возвращает traits::from_string16(data, length, string_)
```

<a id="sym-1773143"></a>

## CefStringBase::operator <

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 774 · function

```
bool CefStringBase::operator <(const CefStringBase & str) const
```

AST · строки 774–774

```
774 Возвращает (compare(str) < 0)
```

<a id="sym-1773144"></a>

## CefStringBase::operator <=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 775 · function

```
bool CefStringBase::operator <=(const CefStringBase & str) const
```

AST · строки 775–777

```
776 Возвращает (compare(str) <= 0)
```

<a id="sym-1773145"></a>

## CefStringBase::operator >

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 778 · function

```
bool CefStringBase::operator >(const CefStringBase & str) const
```

AST · строки 778–778

```
778 Возвращает (compare(str) > 0)
```

<a id="sym-1773146"></a>

## CefStringBase::operator >=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 779 · function

```
bool CefStringBase::operator >=(const CefStringBase & str) const
```

AST · строки 779–781

```
780 Возвращает (compare(str) >= 0)
```

<a id="sym-1773147"></a>

## CefStringBase::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 782 · function

```
bool CefStringBase::operator ==(const CefStringBase & str) const
```

AST · строки 782–784

```
783 Возвращает (compare(str) == 0)
```

<a id="sym-1773148"></a>

## CefStringBase::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 785 · function

```
bool CefStringBase::operator !=(const CefStringBase & str) const
```

AST · строки 785–787

```
786 Возвращает (compare(str) != 0)
```

<a id="sym-1773149"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 792 · function

```
CefStringBase & CefStringBase::operator =(const CefStringBase & str)
```

Границы Ctags · строки 792–795

```
793 Вызывает FromString(str.c_str(), str.length(), true)
794 Возвращает *this
```

<a id="sym-1773150"></a>

## CefStringBase::operator std::string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 796 · function

```
CefStringBase::operator std::string() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 796–796

```
796 Возвращает ToString()
```

<a id="sym-1773151"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 797 · function

```
CefStringBase & CefStringBase::operator =(const std::string & str)
```

Границы Ctags · строки 797–800

```
798 Вызывает FromString(str)
799 Возвращает *this
```

<a id="sym-1773152"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 801 · function

```
CefStringBase & CefStringBase::operator =(const std::string::value_type * str)
```

Границы Ctags · строки 801–804

```
802 Вызывает FromString(str)
803 Возвращает *this
```

<a id="sym-1773153"></a>

## CefStringBase::operator std::wstring

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 805 · function

```
CefStringBase::operator std::wstring() const
```

Возвращает результат ToWString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 805–805

```
805 Возвращает ToWString()
```

<a id="sym-1773154"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 806 · function

```
CefStringBase & CefStringBase::operator =(const std::wstring & str)
```

Границы Ctags · строки 806–809

```
807 Вызывает FromWString(str)
808 Возвращает *this
```

<a id="sym-1773155"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 810 · function

```
CefStringBase & CefStringBase::operator =(const std::wstring::value_type * str)
```

Границы Ctags · строки 810–813

```
811 Вызывает FromWString(str)
812 Возвращает *this
```

<a id="sym-1773156"></a>

## CefStringBase::operator std::u16string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 814 · function

```
CefStringBase::operator std::u16string() const
```

Возвращает результат ToString16 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 814–814

```
814 Возвращает ToString16()
```

<a id="sym-1773157"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 815 · function

```
CefStringBase & CefStringBase::operator =(const std::u16string & str)
```

Границы Ctags · строки 815–818

```
816 Вызывает FromString16(str)
817 Возвращает *this
```

<a id="sym-1773158"></a>

## CefStringBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 819 · function

```
CefStringBase & CefStringBase::operator =(const std::u16string::value_type * str)
```

Границы Ctags · строки 819–822

```
820 Вызывает FromString16(str)
821 Возвращает *this
```

<a id="sym-1773159"></a>

## CefStringBase::operator base::FilePath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 826 · function

```
CefStringBase::operator base::FilePath() const
```

Границы Ctags · строки 826–832

```
827 Ветка препроцессора — #if defined(OS_WIN)
828   Возвращает base::FilePath(ToWString())
829   Ветка препроцессора — #else
830     Возвращает base::FilePath(ToString())
```

<a id="sym-1773160"></a>

## CefStringBase::AllocIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_string_wrappers.h, строка 837 · function

```
void CefStringBase::AllocIfNeeded()
```

AST · строки 837–843

```
838 Если (string_ == NULL)
839   Записывает в string_ значение new struct_type
840   Вызывает memset(string_, 0, sizeof(struct_type))
841   Записывает в owner_ значение true
```

<a id="sym-1773161"></a>

## cef_get_current_platform_thread_id

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_thread_internal.h, строка 58 · prototype

```
CEF_EXPORT cef_platform_thread_id_t cef_get_current_platform_thread_id(void)
```

Комментарий исходника

```

Returns the current platform thread ID.
```

<a id="sym-1773162"></a>

## cef_get_current_platform_thread_handle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_thread_internal.h, строка 72 · prototype

```
CEF_EXPORT cef_platform_thread_handle_t cef_get_current_platform_thread_handle(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773163"></a>

## cef_time_to_timet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 105 · prototype

```
CEF_EXPORT int cef_time_to_timet(const cef_time_t * cef_time,time_t * time)
```

Комментарий исходника

```

Converts cef_time_t to/from time_t. Returns true (1) on success and false
(0) on failure.
```

<a id="sym-1773164"></a>

## cef_time_from_timet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 106 · prototype

```
CEF_EXPORT int cef_time_from_timet(time_t time,cef_time_t * cef_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773165"></a>

## cef_time_to_doublet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 114 · prototype

```
CEF_EXPORT int cef_time_to_doublet(const cef_time_t * cef_time,double * time)
```

Комментарий исходника

```

Converts cef_time_t to/from a double which is the number of seconds since
epoch (Jan 1, 1970). Webkit uses this format to represent time. A value of 0
means "not initialized". Returns true (1) on success and false (0) on
failure.
```

<a id="sym-1773166"></a>

## cef_time_from_doublet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 115 · prototype

```
CEF_EXPORT int cef_time_from_doublet(double time,cef_time_t * cef_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773167"></a>

## cef_time_now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 121 · prototype

```
CEF_EXPORT int cef_time_now(cef_time_t * cef_time)
```

Комментарий исходника

```

Retrieve the current system time. Returns true (1) on success and false (0)
on failure.
```

<a id="sym-1773168"></a>

## cef_basetime_now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 126 · prototype

```
CEF_EXPORT cef_basetime_t cef_basetime_now(void)
```

Комментарий исходника

```

Retrieve the current system time.
```

<a id="sym-1773169"></a>

## cef_time_delta

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 132 · prototype

```
CEF_EXPORT int cef_time_delta(const cef_time_t * cef_time1,const cef_time_t * cef_time2,long long * delta)
```

Комментарий исходника

```

Retrieve the delta in milliseconds between two time values. Returns true (1)
on success and false (0) on failure.
```

<a id="sym-1773170"></a>

## cef_time_to_basetime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 140 · prototype

```
CEF_EXPORT int cef_time_to_basetime(const cef_time_t * from,cef_basetime_t * to)
```

Комментарий исходника

```

Converts cef_time_t to cef_basetime_t. Returns true (1) on success and
false (0) on failure.
```

<a id="sym-1773171"></a>

## cef_time_from_basetime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time.h, строка 146 · prototype

```
CEF_EXPORT int cef_time_from_basetime(const cef_basetime_t from,cef_time_t * to)
```

Комментарий исходника

```

Converts cef_basetime_t to cef_time_t. Returns true (1) on success and
false (0) on failure.
```

<a id="sym-1773172"></a>

## CefBaseTime::CefBaseTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 49 · function

```
CefBaseTime::CefBaseTime()
```

AST · строки 49–49

```
49 Инициализирует — : cef_basetime_t{}
49 Пустое тело функции.
```

<a id="sym-1773173"></a>

## CefBaseTime::CefBaseTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 50 · function

```
CefBaseTime::CefBaseTime(const cef_basetime_t & value)
```

AST · строки 50–50

```
50 Инициализирует — : cef_basetime_t(value)
50 Пустое тело функции.
```

<a id="sym-1773174"></a>

## CefBaseTime::CefBaseTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 53 · function

```
CefBaseTime::CefBaseTime(const base::Time & value)
```

AST · строки 53–54

```
54 Инициализирует — : cef_basetime_t{value.ToDeltaSinceWindowsEpoch().InMicroseconds()}
54 Пустое тело функции.
```

<a id="sym-1773175"></a>

## CefBaseTime::operator base::Time

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 56 · function

```
CefBaseTime::operator base::Time() const
```

Границы Ctags · строки 56–58

```
57 Возвращает base::Time::FromDeltaSinceWindowsEpoch(base::Microseconds(val))
```

<a id="sym-1773176"></a>

## CefBaseTime::Now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 61 · function

```
CefBaseTime CefBaseTime::Now()
```

Возвращает результат cef_basetime_now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает cef_basetime_now()
```

<a id="sym-1773177"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 69 · function

```
CefTime::CefTime()
```

AST · строки 69–69

```
69 Инициализирует — : cef_time_t{}
69 Пустое тело функции.
```

<a id="sym-1773178"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 70 · function

```
CefTime::CefTime(const cef_time_t & r)
```

AST · строки 70–70

```
70 Инициализирует — : cef_time_t(r)
70 Пустое тело функции.
```

<a id="sym-1773179"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 71 · function

```
CefTime::CefTime(time_t r)
```

Передаёт управление SetTimeT с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает SetTimeT(r)
```

<a id="sym-1773180"></a>

## CefTime::CefTime

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 72 · function

```
CefTime::CefTime(double r)
```

Передаёт управление SetDoubleT с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает SetDoubleT(r)
```

<a id="sym-1773181"></a>

## CefTime::SetTimeT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 77 · function

```
void CefTime::SetTimeT(time_t r)
```

Передаёт управление cef_time_from_timet с аргументами r, this. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает cef_time_from_timet(r, this)
```

<a id="sym-1773182"></a>

## CefTime::GetTimeT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 78 · function

```
time_t CefTime::GetTimeT() const
```

AST · строки 78–82

```
79 Объявляет — time_t time = 0;
80 Вызывает cef_time_to_timet(this, &time)
81 Возвращает time
```

<a id="sym-1773183"></a>

## CefTime::SetDoubleT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 89 · function

```
void CefTime::SetDoubleT(double r)
```

Передаёт управление cef_time_from_doublet с аргументами r, this. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает cef_time_from_doublet(r, this)
```

<a id="sym-1773184"></a>

## CefTime::GetDoubleT

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 90 · function

```
double CefTime::GetDoubleT() const
```

AST · строки 90–94

```
91 Объявляет — double time = 0;
92 Вызывает cef_time_to_doublet(this, &time)
93 Возвращает time
```

<a id="sym-1773185"></a>

## CefTime::Now

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 99 · function

```
void CefTime::Now()
```

Передаёт управление cef_time_now с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает cef_time_now(this)
```

<a id="sym-1773186"></a>

## CefTime::Delta

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_time_wrappers.h, строка 104 · function

```
long long CefTime::Delta(const CefTime & other)
```

AST · строки 104–108

```
105 Объявляет — long long delta = 0;
106 Вызывает cef_time_delta(this, &other, &delta)
107 Возвращает delta
```

<a id="sym-1773187"></a>

## cef_trace_event_instant

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 51 · prototype

```
CEF_EXPORT void cef_trace_event_instant(const char * category,const char * name,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773188"></a>

## cef_trace_event_begin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 57 · prototype

```
CEF_EXPORT void cef_trace_event_begin(const char * category,const char * name,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773189"></a>

## cef_trace_event_end

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 63 · prototype

```
CEF_EXPORT void cef_trace_event_end(const char * category,const char * name,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773190"></a>

## cef_trace_counter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 69 · prototype

```
CEF_EXPORT void cef_trace_counter(const char * category,const char * name,const char * value1_name,uint64_t value1_val,const char * value2_name,uint64_t value2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773191"></a>

## cef_trace_counter_id

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 75 · prototype

```
CEF_EXPORT void cef_trace_counter_id(const char * category,const char * name,uint64_t id,const char * value1_name,uint64_t value1_val,const char * value2_name,uint64_t value2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773192"></a>

## cef_trace_event_async_begin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 82 · prototype

```
CEF_EXPORT void cef_trace_event_async_begin(const char * category,const char * name,uint64_t id,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773193"></a>

## cef_trace_event_async_step_into

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 89 · prototype

```
CEF_EXPORT void cef_trace_event_async_step_into(const char * category,const char * name,uint64_t id,uint64_t step,const char * arg1_name,uint64_t arg1_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773194"></a>

## cef_trace_event_async_step_past

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 95 · prototype

```
CEF_EXPORT void cef_trace_event_async_step_past(const char * category,const char * name,uint64_t id,uint64_t step,const char * arg1_name,uint64_t arg1_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773195"></a>

## cef_trace_event_async_end

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_trace_event_internal.h, строка 101 · prototype

```
CEF_EXPORT void cef_trace_event_async_end(const char * category,const char * name,uint64_t id,const char * arg1_name,uint64_t arg1_val,const char * arg2_name,uint64_t arg2_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773196"></a>

## CefStructBase::CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 50 · function

```
CefStructBase::CefStructBase()
```

AST · строки 50–50

```
50 Инициализирует — : attached_to_(NULL)
50 Вызывает Init()
```

<a id="sym-1773197"></a>

## CefStructBase::~CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 51 · function

```
CefStructBase::~CefStructBase()
```

AST · строки 51–57

```
54 Если (!attached_to_)
55   Вызывает Clear(this)
```

<a id="sym-1773198"></a>

## CefStructBase::CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 59 · function

```
CefStructBase::CefStructBase(const CefStructBase & r)
```

AST · строки 59–62

```
60 Вызывает Init()
61 Записывает в *this значение r
```

<a id="sym-1773199"></a>

## CefStructBase::CefStructBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 63 · function

```
CefStructBase::CefStructBase(const struct_type & r)
```

AST · строки 63–66

```
64 Вызывает Init()
65 Записывает в *this значение r
```

<a id="sym-1773200"></a>

## CefStructBase::AttachTo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 72 · function

```
void CefStructBase::AttachTo(struct_type & source)
```

AST · строки 72–84

```
75 Если (!attached_to_)
76   Вызывает Clear(this)
80 Записывает в attached_to_ значение &source
83 Вызывает memcpy(static_cast<struct_type*>(this), &source, sizeof(struct_type))
```

<a id="sym-1773201"></a>

## CefStructBase::DetachTo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 89 · function

```
void CefStructBase::DetachTo(struct_type & target)
```

AST · строки 89–101

```
90 Если (attached_to_ != &target)
93   Вызывает Clear(&target)
97 Вызывает memcpy(&target, static_cast<struct_type*>(this), sizeof(struct_type))
100 Вызывает Init()
```

<a id="sym-1773202"></a>

## CefStructBase::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 107 · function

```
void CefStructBase::Set(const struct_type & source,bool copy)
```

Передаёт управление traits::set с аргументами &source, this, copy. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает traits::set(&source, this, copy)
```

<a id="sym-1773203"></a>

## CefStructBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 111 · function

```
CefStructBase & CefStructBase::operator =(const CefStructBase & s)
```

Границы Ctags · строки 111–113

```
112 Возвращает operator=(static_cast<const struct_type&>(s))
```

<a id="sym-1773204"></a>

## CefStructBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 115 · function

```
CefStructBase & CefStructBase::operator =(const struct_type & s)
```

Границы Ctags · строки 115–118

```
116 Вызывает Set(s, true)
117 Возвращает *this
```

<a id="sym-1773205"></a>

## CefStructBase::Init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 121 · function

```
void CefStructBase::Init()
```

AST · строки 121–125

```
122 Вызывает memset(static_cast<struct_type*>(this), 0, sizeof(struct_type))
123 Записывает в attached_to_ значение NULL
124 Вызывает traits::init(this)
```

<a id="sym-1773206"></a>

## CefStructBase::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 127 · function

```
void CefStructBase::Clear(struct_type * s)
```

Передаёт управление traits::clear с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает traits::clear(s)
```

<a id="sym-1773207"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 137 · function

```
CefPoint::CefPoint()
```

AST · строки 137–137

```
137 Инициализирует — : cef_point_t{}
137 Пустое тело функции.
```

<a id="sym-1773208"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 138 · function

```
CefPoint::CefPoint(const cef_point_t & r)
```

AST · строки 138–138

```
138 Инициализирует — : cef_point_t(r)
138 Пустое тело функции.
```

<a id="sym-1773209"></a>

## CefPoint::CefPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 139 · function

```
CefPoint::CefPoint(int x,int y)
```

AST · строки 139–139

```
139 Инициализирует — : cef_point_t{x, y}
139 Пустое тело функции.
```

<a id="sym-1773210"></a>

## CefPoint::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 141 · function

```
bool CefPoint::IsEmpty() const
```

AST · строки 141–141

```
141 Возвращает x <= 0 && y <= 0
```

<a id="sym-1773211"></a>

## CefPoint::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 142 · function

```
void CefPoint::Set(int x_val,int y_val)
```

AST · строки 142–142

```
142 Операция — x = x_val, y = y_val
```

<a id="sym-1773212"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 145 · function

```
bool operator ==(const CefPoint & a,const CefPoint & b)
```

AST · строки 145–147

```
146 Возвращает a.x == b.x && a.y == b.y
```

<a id="sym-1773213"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 149 · function

```
bool operator !=(const CefPoint & a,const CefPoint & b)
```

AST · строки 149–151

```
150 Возвращает !(a == b)
```

<a id="sym-1773214"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 158 · function

```
CefRect::CefRect()
```

AST · строки 158–158

```
158 Инициализирует — : cef_rect_t{}
158 Пустое тело функции.
```

<a id="sym-1773215"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 159 · function

```
CefRect::CefRect(const cef_rect_t & r)
```

AST · строки 159–159

```
159 Инициализирует — : cef_rect_t(r)
159 Пустое тело функции.
```

<a id="sym-1773216"></a>

## CefRect::CefRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 160 · function

```
CefRect::CefRect(int x,int y,int width,int height)
```

AST · строки 160–161

```
161 Инициализирует — : cef_rect_t{x, y, width, height}
161 Пустое тело функции.
```

<a id="sym-1773217"></a>

## CefRect::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 163 · function

```
bool CefRect::IsEmpty() const
```

AST · строки 163–163

```
163 Возвращает width <= 0 || height <= 0
```

<a id="sym-1773218"></a>

## CefRect::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 164 · function

```
void CefRect::Set(int x_val,int y_val,int width_val,int height_val)
```

AST · строки 164–166

```
165 Операция — x = x_val, y = y_val, width = width_val, height = height_val
```

<a id="sym-1773219"></a>

## CefRect::Contains

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 173 · function

```
bool CefRect::Contains(int point_x,int point_y) const
```

AST · строки 173–176

```
174 Возвращает (point_x >= x) && (point_x < x + width) && (point_y >= y) && (point_y < y + height)
```

<a id="sym-1773220"></a>

## CefRect::Contains

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 177 · function

```
bool CefRect::Contains(const CefPoint & point) const
```

Возвращает результат Contains с аргументами point.x, point.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает Contains(point.x, point.y)
```

<a id="sym-1773221"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 182 · function

```
bool operator ==(const CefRect & a,const CefRect & b)
```

AST · строки 182–184

```
183 Возвращает a.x == b.x && a.y == b.y && a.width == b.width && a.height == b.height
```

<a id="sym-1773222"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 186 · function

```
bool operator !=(const CefRect & a,const CefRect & b)
```

AST · строки 186–188

```
187 Возвращает !(a == b)
```

<a id="sym-1773223"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 195 · function

```
CefSize::CefSize()
```

AST · строки 195–195

```
195 Инициализирует — : cef_size_t{}
195 Пустое тело функции.
```

<a id="sym-1773224"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 196 · function

```
CefSize::CefSize(const cef_size_t & r)
```

AST · строки 196–196

```
196 Инициализирует — : cef_size_t(r)
196 Пустое тело функции.
```

<a id="sym-1773225"></a>

## CefSize::CefSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 197 · function

```
CefSize::CefSize(int width,int height)
```

AST · строки 197–197

```
197 Инициализирует — : cef_size_t{width, height}
197 Пустое тело функции.
```

<a id="sym-1773226"></a>

## CefSize::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 199 · function

```
bool CefSize::IsEmpty() const
```

AST · строки 199–199

```
199 Возвращает width <= 0 || height <= 0
```

<a id="sym-1773227"></a>

## CefSize::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 200 · function

```
void CefSize::Set(int width_val,int height_val)
```

AST · строки 200–202

```
201 Операция — width = width_val, height = height_val
```

<a id="sym-1773228"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 205 · function

```
bool operator ==(const CefSize & a,const CefSize & b)
```

AST · строки 205–207

```
206 Возвращает a.width == b.width && a.height == b.height
```

<a id="sym-1773229"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 209 · function

```
bool operator !=(const CefSize & a,const CefSize & b)
```

AST · строки 209–211

```
210 Возвращает !(a == b)
```

<a id="sym-1773230"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 218 · function

```
CefRange::CefRange()
```

AST · строки 218–218

```
218 Инициализирует — : cef_range_t{}
218 Пустое тело функции.
```

<a id="sym-1773231"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 219 · function

```
CefRange::CefRange(const cef_range_t & r)
```

AST · строки 219–219

```
219 Инициализирует — : cef_range_t(r)
219 Пустое тело функции.
```

<a id="sym-1773232"></a>

## CefRange::CefRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 220 · function

```
CefRange::CefRange(uint32_t from,uint32_t to)
```

AST · строки 220–220

```
220 Инициализирует — : cef_range_t{from, to}
220 Пустое тело функции.
```

<a id="sym-1773233"></a>

## CefRange::InvalidRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 222 · function

```
CefRange CefRange::InvalidRange()
```

AST · строки 222–225

```
223 Возвращает CefRange((std::numeric_limits<uint32_t>::max)(), (std::numeric_limits<uint32_t>::max)())
```

<a id="sym-1773234"></a>

## CefRange::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 227 · function

```
void CefRange::Set(int from_val,int to_val)
```

AST · строки 227–227

```
227 Операция — from = from_val, to = to_val
```

<a id="sym-1773235"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 230 · function

```
bool operator ==(const CefRange & a,const CefRange & b)
```

AST · строки 230–232

```
231 Возвращает a.from == b.from && a.to == b.to
```

<a id="sym-1773236"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 234 · function

```
bool operator !=(const CefRange & a,const CefRange & b)
```

AST · строки 234–236

```
235 Возвращает !(a == b)
```

<a id="sym-1773237"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 243 · function

```
CefInsets::CefInsets()
```

AST · строки 243–243

```
243 Инициализирует — : cef_insets_t{}
243 Пустое тело функции.
```

<a id="sym-1773238"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 244 · function

```
CefInsets::CefInsets(const cef_insets_t & r)
```

AST · строки 244–244

```
244 Инициализирует — : cef_insets_t(r)
244 Пустое тело функции.
```

<a id="sym-1773239"></a>

## CefInsets::CefInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 245 · function

```
CefInsets::CefInsets(int top,int left,int bottom,int right)
```

AST · строки 245–246

```
246 Инициализирует — : cef_insets_t{top, left, bottom, right}
246 Пустое тело функции.
```

<a id="sym-1773240"></a>

## CefInsets::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 248 · function

```
void CefInsets::Set(int top_val,int left_val,int bottom_val,int right_val)
```

AST · строки 248–250

```
249 Операция — top = top_val, left = left_val, bottom = bottom_val, right = right_val
```

<a id="sym-1773241"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 253 · function

```
bool operator ==(const CefInsets & a,const CefInsets & b)
```

AST · строки 253–256

```
254 Возвращает a.top == b.top && a.left == b.left && a.bottom == b.bottom && a.right == b.right
```

<a id="sym-1773242"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 258 · function

```
bool operator !=(const CefInsets & a,const CefInsets & b)
```

AST · строки 258–260

```
259 Возвращает !(a == b)
```

<a id="sym-1773243"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 267 · function

```
CefDraggableRegion::CefDraggableRegion()
```

AST · строки 267–267

```
267 Инициализирует — : cef_draggable_region_t{}
267 Пустое тело функции.
```

<a id="sym-1773244"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 268 · function

```
CefDraggableRegion::CefDraggableRegion(const cef_draggable_region_t & r)
```

AST · строки 268–269

```
269 Инициализирует — : cef_draggable_region_t(r)
269 Пустое тело функции.
```

<a id="sym-1773245"></a>

## CefDraggableRegion::CefDraggableRegion

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 270 · function

```
CefDraggableRegion::CefDraggableRegion(const cef_rect_t & bounds,bool draggable)
```

AST · строки 270–271

```
271 Инициализирует — : cef_draggable_region_t{bounds, draggable}
271 Пустое тело функции.
```

<a id="sym-1773246"></a>

## CefDraggableRegion::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 273 · function

```
void CefDraggableRegion::Set(const CefRect & bounds_val,bool draggable_val)
```

AST · строки 273–275

```
274 Операция — bounds = bounds_val, draggable = draggable_val
```

<a id="sym-1773247"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 278 · function

```
bool operator ==(const CefDraggableRegion & a,const CefDraggableRegion & b)
```

AST · строки 278–281

```
280 Возвращает a.bounds == b.bounds && a.draggable == b.draggable
```

<a id="sym-1773248"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 283 · function

```
bool operator !=(const CefDraggableRegion & a,const CefDraggableRegion & b)
```

AST · строки 283–286

```
285 Возвращает !(a == b)
```

<a id="sym-1773249"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 294 · function

```
CefScreenInfo::CefScreenInfo()
```

AST · строки 294–294

```
294 Инициализирует — : cef_screen_info_t{}
294 Пустое тело функции.
```

<a id="sym-1773250"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 295 · function

```
CefScreenInfo::CefScreenInfo(const cef_screen_info_t & r)
```

AST · строки 295–295

```
295 Инициализирует — : cef_screen_info_t(r)
295 Пустое тело функции.
```

<a id="sym-1773251"></a>

## CefScreenInfo::CefScreenInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 296 · function

```
CefScreenInfo::CefScreenInfo(float device_scale_factor,int depth,int depth_per_component,bool is_monochrome,const cef_rect_t & rect,const cef_rect_t & available_rect)
```

AST · строки 296–303

```
302 Инициализирует — : cef_screen_info_t{device_scale_factor, depth, depth_per_component, is_monochrome, rect, available_rect}
303 Пустое тело функции.
```

<a id="sym-1773252"></a>

## CefScreenInfo::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 305 · function

```
void CefScreenInfo::Set(float device_scale_factor_val,int depth_val,int depth_per_component_val,bool is_monochrome_val,const CefRect & rect_val,const CefRect & available_rect_val)
```

AST · строки 305–317

```
311 Записывает в device_scale_factor значение device_scale_factor_val
312 Записывает в depth значение depth_val
313 Записывает в depth_per_component значение depth_per_component_val
314 Записывает в is_monochrome значение is_monochrome_val
315 Записывает в rect значение rect_val
316 Записывает в available_rect значение available_rect_val
```

<a id="sym-1773253"></a>

## CefKeyEvent::CefKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 325 · function

```
CefKeyEvent::CefKeyEvent()
```

AST · строки 325–325

```
325 Инициализирует — : cef_key_event_t{}
325 Пустое тело функции.
```

<a id="sym-1773254"></a>

## CefKeyEvent::CefKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 326 · function

```
CefKeyEvent::CefKeyEvent(const cef_key_event_t & r)
```

AST · строки 326–326

```
326 Инициализирует — : cef_key_event_t(r)
326 Пустое тело функции.
```

<a id="sym-1773255"></a>

## CefMouseEvent::CefMouseEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 334 · function

```
CefMouseEvent::CefMouseEvent()
```

AST · строки 334–334

```
334 Инициализирует — : cef_mouse_event_t{}
334 Пустое тело функции.
```

<a id="sym-1773256"></a>

## CefMouseEvent::CefMouseEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 335 · function

```
CefMouseEvent::CefMouseEvent(const cef_mouse_event_t & r)
```

AST · строки 335–335

```
335 Инициализирует — : cef_mouse_event_t(r)
335 Пустое тело функции.
```

<a id="sym-1773257"></a>

## CefTouchEvent::CefTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 343 · function

```
CefTouchEvent::CefTouchEvent()
```

AST · строки 343–343

```
343 Инициализирует — : cef_touch_event_t{}
343 Пустое тело функции.
```

<a id="sym-1773258"></a>

## CefTouchEvent::CefTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 344 · function

```
CefTouchEvent::CefTouchEvent(const cef_touch_event_t & r)
```

AST · строки 344–344

```
344 Инициализирует — : cef_touch_event_t(r)
344 Пустое тело функции.
```

<a id="sym-1773259"></a>

## CefPopupFeatures::CefPopupFeatures

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 352 · function

```
CefPopupFeatures::CefPopupFeatures()
```

AST · строки 352–352

```
352 Инициализирует — : cef_popup_features_t{}
352 Пустое тело функции.
```

<a id="sym-1773260"></a>

## CefPopupFeatures::CefPopupFeatures

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 353 · function

```
CefPopupFeatures::CefPopupFeatures(const cef_popup_features_t & r)
```

AST · строки 353–353

```
353 Инициализирует — : cef_popup_features_t(r)
353 Пустое тело функции.
```

<a id="sym-1773261"></a>

## CefSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 359 · function

```
void CefSettingsTraits::init(struct_type * s)
```

AST · строки 359–359

```
359 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1773262"></a>

## CefSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 361 · function

```
void CefSettingsTraits::clear(struct_type * s)
```

AST · строки 361–377

```
362 Вызывает cef_string_clear(&s->browser_subprocess_path)
363 Вызывает cef_string_clear(&s->framework_dir_path)
364 Вызывает cef_string_clear(&s->main_bundle_path)
365 Вызывает cef_string_clear(&s->cache_path)
366 Вызывает cef_string_clear(&s->root_cache_path)
367 Вызывает cef_string_clear(&s->user_agent)
368 Вызывает cef_string_clear(&s->user_agent_product)
369 Вызывает cef_string_clear(&s->locale)
370 Вызывает cef_string_clear(&s->log_file)
371 Вызывает cef_string_clear(&s->javascript_flags)
372 Вызывает cef_string_clear(&s->resources_dir_path)
373 Вызывает cef_string_clear(&s->locales_dir_path)
374 Вызывает cef_string_clear(&s->accept_language_list)
375 Вызывает cef_string_clear(&s->cookieable_schemes_list)
376 Вызывает cef_string_clear(&s->chrome_policy_id)
```

<a id="sym-1773263"></a>

## CefSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 379 · function

```
void CefSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 379–439

```
382 Записывает в target->no_sandbox значение src->no_sandbox
383 Вызывает cef_string_set(src->browser_subprocess_path.str, src->browser_subprocess_path.length, &target->browser_subprocess_path, copy)
386 Вызывает cef_string_set(src->framework_dir_path.str, src->framework_dir_path.length, &target->framework_dir_path, copy)
388 Вызывает cef_string_set(src->main_bundle_path.str, src->main_bundle_path.length, &target->main_bundle_path, copy)
390 Записывает в target->multi_threaded_message_loop значение src->multi_threaded_message_loop
391 Записывает в target->external_message_pump значение src->external_message_pump
392 Записывает в target->windowless_rendering_enabled значение src->windowless_rendering_enabled
393 Записывает в target->command_line_args_disabled значение src->command_line_args_disabled
395 Вызывает cef_string_set(src->cache_path.str, src->cache_path.length, &target->cache_path, copy)
397 Вызывает cef_string_set(src->root_cache_path.str, src->root_cache_path.length, &target->root_cache_path, copy)
399 Записывает в target->persist_session_cookies значение src->persist_session_cookies
401 Вызывает cef_string_set(src->user_agent.str, src->user_agent.length, &target->user_agent, copy)
403 Вызывает cef_string_set(src->user_agent_product.str, src->user_agent_product.length, &target->user_agent_product, copy)
405 Вызывает cef_string_set(src->locale.str, src->locale.length, &target->locale, copy)
407 Вызывает cef_string_set(src->log_file.str, src->log_file.length, &target->log_file, copy)
409 Записывает в target->log_severity значение src->log_severity
410 Записывает в target->log_items значение src->log_items
411 Вызывает cef_string_set(src->javascript_flags.str, src->javascript_flags.length, &target->javascript_flags, copy)
414 Вызывает cef_string_set(src->resources_dir_path.str, src->resources_dir_path.length, &target->resources_dir_path, copy)
416 Вызывает cef_string_set(src->locales_dir_path.str, src->locales_dir_path.length, &target->locales_dir_path, copy)
418 Записывает в target->remote_debugging_port значение src->remote_debugging_port
419 Записывает в target->uncaught_exception_stack_size значение src->uncaught_exception_stack_size
420 Записывает в target->background_color значение src->background_color
422 Вызывает cef_string_set(src->accept_language_list.str, src->accept_language_list.length, &target->accept_language_list, copy)
426 Вызывает cef_string_set(src->cookieable_schemes_list.str, src->cookieable_schemes_list.length, &target->cookieable_schemes_list, copy)
429 Записывает в target->cookieable_schemes_exclude_defaults значение src->cookieable_schemes_exclude_defaults
432 Вызывает cef_string_set(src->chrome_policy_id.str, src->chrome_policy_id.length, &target->chrome_policy_id, copy)
434 Записывает в target->chrome_app_icon_id значение src->chrome_app_icon_id
436 Ветка препроцессора — #if defined(OS_POSIX) && !defined(OS_ANDROID)
437   Записывает в target->disable_signal_handlers значение src->disable_signal_handlers
```

<a id="sym-1773264"></a>

## CefRequestContextSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 450 · function

```
void CefRequestContextSettingsTraits::init(struct_type * s)
```

AST · строки 450–450

```
450 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1773265"></a>

## CefRequestContextSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 452 · function

```
void CefRequestContextSettingsTraits::clear(struct_type * s)
```

AST · строки 452–456

```
453 Вызывает cef_string_clear(&s->cache_path)
454 Вызывает cef_string_clear(&s->accept_language_list)
455 Вызывает cef_string_clear(&s->cookieable_schemes_list)
```

<a id="sym-1773266"></a>

## CefRequestContextSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 458 · function

```
void CefRequestContextSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 458–473

```
461 Вызывает cef_string_set(src->cache_path.str, src->cache_path.length, &target->cache_path, copy)
463 Записывает в target->persist_session_cookies значение src->persist_session_cookies
464 Вызывает cef_string_set(src->accept_language_list.str, src->accept_language_list.length, &target->accept_language_list, copy)
468 Вызывает cef_string_set(src->cookieable_schemes_list.str, src->cookieable_schemes_list.length, &target->cookieable_schemes_list, copy)
471 Записывает в target->cookieable_schemes_exclude_defaults значение src->cookieable_schemes_exclude_defaults
```

<a id="sym-1773267"></a>

## CefBrowserSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 485 · function

```
void CefBrowserSettingsTraits::init(struct_type * s)
```

AST · строки 485–485

```
485 Записывает в s->size значение sizeof(struct_type)
```

<a id="sym-1773268"></a>

## CefBrowserSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 487 · function

```
void CefBrowserSettingsTraits::clear(struct_type * s)
```

AST · строки 487–496

```
488 Вызывает cef_string_clear(&s->standard_font_family)
489 Вызывает cef_string_clear(&s->fixed_font_family)
490 Вызывает cef_string_clear(&s->serif_font_family)
491 Вызывает cef_string_clear(&s->sans_serif_font_family)
492 Вызывает cef_string_clear(&s->cursive_font_family)
493 Вызывает cef_string_clear(&s->fantasy_font_family)
494 Вызывает cef_string_clear(&s->default_encoding)
495 Вызывает cef_string_clear(&s->user_agent_product)
```

<a id="sym-1773269"></a>

## CefBrowserSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 498 · function

```
void CefBrowserSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 498–549

```
501 Записывает в target->windowless_frame_rate значение src->windowless_frame_rate
503 Вызывает cef_string_set(src->standard_font_family.str, src->standard_font_family.length, &target->standard_font_family, copy)
506 Вызывает cef_string_set(src->fixed_font_family.str, src->fixed_font_family.length, &target->fixed_font_family, copy)
508 Вызывает cef_string_set(src->serif_font_family.str, src->serif_font_family.length, &target->serif_font_family, copy)
510 Вызывает cef_string_set(src->sans_serif_font_family.str, src->sans_serif_font_family.length, &target->sans_serif_font_family, copy)
513 Вызывает cef_string_set(src->cursive_font_family.str, src->cursive_font_family.length, &target->cursive_font_family, copy)
516 Вызывает cef_string_set(src->fantasy_font_family.str, src->fantasy_font_family.length, &target->fantasy_font_family, copy)
519 Вызывает cef_string_set(src->user_agent_product.str, src->user_agent_product.length, &target->user_agent_product, copy)
523 Записывает в target->default_font_size значение src->default_font_size
524 Записывает в target->default_fixed_font_size значение src->default_fixed_font_size
525 Записывает в target->minimum_font_size значение src->minimum_font_size
526 Записывает в target->minimum_logical_font_size значение src->minimum_logical_font_size
528 Вызывает cef_string_set(src->default_encoding.str, src->default_encoding.length, &target->default_encoding, copy)
531 Записывает в target->remote_fonts значение src->remote_fonts
532 Записывает в target->javascript значение src->javascript
533 Записывает в target->javascript_close_windows значение src->javascript_close_windows
534 Записывает в target->javascript_access_clipboard значение src->javascript_access_clipboard
535 Записывает в target->javascript_dom_paste значение src->javascript_dom_paste
536 Записывает в target->image_loading значение src->image_loading
537 Записывает в target->image_shrink_standalone_to_fit значение src->image_shrink_standalone_to_fit
539 Записывает в target->text_area_resize значение src->text_area_resize
540 Записывает в target->tab_to_links значение src->tab_to_links
541 Записывает в target->local_storage значение src->local_storage
542 Записывает в target->databases значение src->databases
543 Записывает в target->webgl значение src->webgl
545 Записывает в target->background_color значение src->background_color
547 Записывает в target->chrome_status_bubble значение src->chrome_status_bubble
548 Записывает в target->chrome_zoom_bubble значение src->chrome_zoom_bubble
```

<a id="sym-1773270"></a>

## CefURLPartsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 560 · function

```
void CefURLPartsTraits::init(struct_type * s)
```

AST · строки 560–560

```
560 Пустое тело функции.
```

<a id="sym-1773271"></a>

## CefURLPartsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 562 · function

```
void CefURLPartsTraits::clear(struct_type * s)
```

AST · строки 562–573

```
563 Вызывает cef_string_clear(&s->spec)
564 Вызывает cef_string_clear(&s->scheme)
565 Вызывает cef_string_clear(&s->username)
566 Вызывает cef_string_clear(&s->password)
567 Вызывает cef_string_clear(&s->host)
568 Вызывает cef_string_clear(&s->port)
569 Вызывает cef_string_clear(&s->origin)
570 Вызывает cef_string_clear(&s->path)
571 Вызывает cef_string_clear(&s->query)
572 Вызывает cef_string_clear(&s->fragment)
```

<a id="sym-1773272"></a>

## CefURLPartsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 575 · function

```
void CefURLPartsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 575–591

```
578 Вызывает cef_string_set(src->spec.str, src->spec.length, &target->spec, copy)
579 Вызывает cef_string_set(src->scheme.str, src->scheme.length, &target->scheme, copy)
580 Вызывает cef_string_set(src->username.str, src->username.length, &target->username, copy)
582 Вызывает cef_string_set(src->password.str, src->password.length, &target->password, copy)
584 Вызывает cef_string_set(src->host.str, src->host.length, &target->host, copy)
585 Вызывает cef_string_set(src->port.str, src->port.length, &target->port, copy)
586 Вызывает cef_string_set(src->origin.str, src->origin.length, &target->origin, copy)
587 Вызывает cef_string_set(src->path.str, src->path.length, &target->path, copy)
588 Вызывает cef_string_set(src->query.str, src->query.length, &target->query, copy)
589 Вызывает cef_string_set(src->fragment.str, src->fragment.length, &target->fragment, copy)
```

<a id="sym-1773273"></a>

## CefTouchHandleState::CefTouchHandleState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 604 · function

```
CefTouchHandleState::CefTouchHandleState()
```

AST · строки 604–604

```
604 Инициализирует — : cef_touch_handle_state_t{}
604 Пустое тело функции.
```

<a id="sym-1773274"></a>

## CefTouchHandleState::CefTouchHandleState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 605 · function

```
CefTouchHandleState::CefTouchHandleState(const cef_touch_handle_state_t & r)
```

AST · строки 605–606

```
606 Инициализирует — : cef_touch_handle_state_t(r)
606 Пустое тело функции.
```

<a id="sym-1773275"></a>

## CefCookieTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 612 · function

```
void CefCookieTraits::init(struct_type * s)
```

AST · строки 612–612

```
612 Пустое тело функции.
```

<a id="sym-1773276"></a>

## CefCookieTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 614 · function

```
void CefCookieTraits::clear(struct_type * s)
```

AST · строки 614–619

```
615 Вызывает cef_string_clear(&s->name)
616 Вызывает cef_string_clear(&s->value)
617 Вызывает cef_string_clear(&s->domain)
618 Вызывает cef_string_clear(&s->path)
```

<a id="sym-1773277"></a>

## CefCookieTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 621 · function

```
void CefCookieTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 621–636

```
624 Вызывает cef_string_set(src->name.str, src->name.length, &target->name, copy)
625 Вызывает cef_string_set(src->value.str, src->value.length, &target->value, copy)
626 Вызывает cef_string_set(src->domain.str, src->domain.length, &target->domain, copy)
627 Вызывает cef_string_set(src->path.str, src->path.length, &target->path, copy)
628 Записывает в target->secure значение src->secure
629 Записывает в target->httponly значение src->httponly
630 Записывает в target->creation значение src->creation
631 Записывает в target->last_access значение src->last_access
632 Записывает в target->has_expires значение src->has_expires
633 Записывает в target->expires значение src->expires
634 Записывает в target->same_site значение src->same_site
635 Записывает в target->priority значение src->priority
```

<a id="sym-1773278"></a>

## CefCursorInfo::CefCursorInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 649 · function

```
CefCursorInfo::CefCursorInfo()
```

AST · строки 649–649

```
649 Инициализирует — : cef_cursor_info_t{}
649 Пустое тело функции.
```

<a id="sym-1773279"></a>

## CefCursorInfo::CefCursorInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 650 · function

```
CefCursorInfo::CefCursorInfo(const cef_cursor_info_t & r)
```

AST · строки 650–650

```
650 Инициализирует — : cef_cursor_info_t(r)
650 Пустое тело функции.
```

<a id="sym-1773280"></a>

## CefPdfPrintSettingsTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 656 · function

```
void CefPdfPrintSettingsTraits::init(struct_type * s)
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-1773281"></a>

## CefPdfPrintSettingsTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 658 · function

```
void CefPdfPrintSettingsTraits::clear(struct_type * s)
```

AST · строки 658–662

```
659 Вызывает cef_string_clear(&s->page_ranges)
660 Вызывает cef_string_clear(&s->header_template)
661 Вызывает cef_string_clear(&s->footer_template)
```

<a id="sym-1773282"></a>

## CefPdfPrintSettingsTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 664 · function

```
void CefPdfPrintSettingsTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 664–691

```
667 Записывает в target->landscape значение src->landscape
668 Записывает в target->print_background значение src->print_background
669 Записывает в target->scale значение src->scale
670 Записывает в target->paper_width значение src->paper_width
671 Записывает в target->paper_height значение src->paper_height
672 Записывает в target->prefer_css_page_size значение src->prefer_css_page_size
674 Записывает в target->margin_type значение src->margin_type
675 Записывает в target->margin_top значение src->margin_top
676 Записывает в target->margin_right значение src->margin_right
677 Записывает в target->margin_bottom значение src->margin_bottom
678 Записывает в target->margin_left значение src->margin_left
680 Вызывает cef_string_set(src->page_ranges.str, src->page_ranges.length, &target->page_ranges, copy)
683 Записывает в target->display_header_footer значение src->display_header_footer
684 Вызывает cef_string_set(src->header_template.str, src->header_template.length, &target->header_template, copy)
686 Вызывает cef_string_set(src->footer_template.str, src->footer_template.length, &target->footer_template, copy)
689 Записывает в target->generate_tagged_pdf значение src->generate_tagged_pdf
690 Записывает в target->generate_document_outline значение src->generate_document_outline
```

<a id="sym-1773283"></a>

## CefBoxLayoutSettings::CefBoxLayoutSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 704 · function

```
CefBoxLayoutSettings::CefBoxLayoutSettings()
```

AST · строки 704–706

```
704 Инициализирует — : cef_box_layout_settings_t{}
705 Записывает в cross_axis_alignment значение CEF_AXIS_ALIGNMENT_STRETCH
```

<a id="sym-1773284"></a>

## CefBoxLayoutSettings::CefBoxLayoutSettings

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 707 · function

```
CefBoxLayoutSettings::CefBoxLayoutSettings(const cef_box_layout_settings_t & r)
```

AST · строки 707–708

```
708 Инициализирует — : cef_box_layout_settings_t(r)
708 Пустое тело функции.
```

<a id="sym-1773285"></a>

## CefCompositionUnderline::CefCompositionUnderline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 716 · function

```
CefCompositionUnderline::CefCompositionUnderline()
```

AST · строки 716–716

```
716 Инициализирует — : cef_composition_underline_t{}
716 Пустое тело функции.
```

<a id="sym-1773286"></a>

## CefCompositionUnderline::CefCompositionUnderline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 717 · function

```
CefCompositionUnderline::CefCompositionUnderline(const cef_composition_underline_t & r)
```

AST · строки 717–718

```
718 Инициализирует — : cef_composition_underline_t(r)
718 Пустое тело функции.
```

<a id="sym-1773287"></a>

## CefAudioParameters::CefAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 726 · function

```
CefAudioParameters::CefAudioParameters()
```

AST · строки 726–726

```
726 Инициализирует — : cef_audio_parameters_t{}
726 Пустое тело функции.
```

<a id="sym-1773288"></a>

## CefAudioParameters::CefAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 727 · function

```
CefAudioParameters::CefAudioParameters(const cef_audio_parameters_t & r)
```

AST · строки 727–728

```
728 Инициализирует — : cef_audio_parameters_t(r)
728 Пустое тело функции.
```

<a id="sym-1773289"></a>

## CefMediaSinkDeviceInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 734 · function

```
void CefMediaSinkDeviceInfoTraits::init(struct_type * s)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-1773290"></a>

## CefMediaSinkDeviceInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 736 · function

```
void CefMediaSinkDeviceInfoTraits::clear(struct_type * s)
```

AST · строки 736–739

```
737 Вызывает cef_string_clear(&s->ip_address)
738 Вызывает cef_string_clear(&s->model_name)
```

<a id="sym-1773291"></a>

## CefMediaSinkDeviceInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 741 · function

```
void CefMediaSinkDeviceInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 741–749

```
744 Вызывает cef_string_set(src->ip_address.str, src->ip_address.length, &target->ip_address, copy)
746 Записывает в target->port значение src->port
747 Вызывает cef_string_set(src->model_name.str, src->model_name.length, &target->model_name, copy)
```

<a id="sym-1773292"></a>

## CefAcceleratedPaintInfo::CefAcceleratedPaintInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 762 · function

```
CefAcceleratedPaintInfo::CefAcceleratedPaintInfo()
```

AST · строки 762–762

```
762 Инициализирует — : cef_accelerated_paint_info_t{}
762 Пустое тело функции.
```

<a id="sym-1773293"></a>

## CefAcceleratedPaintInfo::CefAcceleratedPaintInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 763 · function

```
CefAcceleratedPaintInfo::CefAcceleratedPaintInfo(const cef_accelerated_paint_info_t & r)
```

AST · строки 763–764

```
764 Инициализирует — : cef_accelerated_paint_info_t(r)
764 Пустое тело функции.
```

<a id="sym-1773294"></a>

## CefTaskInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 770 · function

```
void CefTaskInfoTraits::init(struct_type * s)
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1773295"></a>

## CefTaskInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 772 · function

```
void CefTaskInfoTraits::clear(struct_type * s)
```

Передаёт управление cef_string_clear с аргументами &s->title. Сам вызов записан как отдельная инструкция.

AST · строки 772–772

```
772 Вызывает cef_string_clear(&s->title)
```

<a id="sym-1773296"></a>

## CefTaskInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 774 · function

```
void CefTaskInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 774–786

```
777 Записывает в target->id значение src->id
778 Записывает в target->type значение src->type
779 Записывает в target->is_killable значение src->is_killable
780 Вызывает cef_string_set(src->title.str, src->title.length, &target->title, copy)
781 Записывает в target->cpu_usage значение src->cpu_usage
782 Записывает в target->number_of_processors значение src->number_of_processors
783 Записывает в target->memory значение src->memory
784 Записывает в target->gpu_memory значение src->gpu_memory
785 Записывает в target->is_gpu_memory_inflated значение src->is_gpu_memory_inflated
```

<a id="sym-1773297"></a>

## CefLinuxWindowPropertiesTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 797 · function

```
void CefLinuxWindowPropertiesTraits::init(struct_type * s)
```

AST · строки 797–797

```
797 Пустое тело функции.
```

<a id="sym-1773298"></a>

## CefLinuxWindowPropertiesTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 799 · function

```
void CefLinuxWindowPropertiesTraits::clear(struct_type * s)
```

AST · строки 799–804

```
800 Вызывает cef_string_clear(&s->wayland_app_id)
801 Вызывает cef_string_clear(&s->wm_class_class)
802 Вызывает cef_string_clear(&s->wm_class_name)
803 Вызывает cef_string_clear(&s->wm_role_name)
```

<a id="sym-1773299"></a>

## CefLinuxWindowPropertiesTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_types_wrappers.h, строка 806 · function

```
void CefLinuxWindowPropertiesTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 806–817

```
809 Вызывает cef_string_set(src->wayland_app_id.str, src->wayland_app_id.length, &target->wayland_app_id, copy)
811 Вызывает cef_string_set(src->wm_class_class.str, src->wm_class_class.length, &target->wm_class_class, copy)
813 Вызывает cef_string_set(src->wm_class_name.str, src->wm_class_name.length, &target->wm_class_name, copy)
815 Вызывает cef_string_set(src->wm_role_name.str, src->wm_role_name.length, &target->wm_role_name, copy)
```

<a id="sym-1773300"></a>

## CefMainArgs::CefMainArgs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 48 · function

```
CefMainArgs::CefMainArgs()
```

AST · строки 48–48

```
48 Инициализирует — : cef_main_args_t{}
48 Пустое тело функции.
```

<a id="sym-1773301"></a>

## CefMainArgs::CefMainArgs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 49 · function

```
CefMainArgs::CefMainArgs(const cef_main_args_t & r)
```

AST · строки 49–49

```
49 Инициализирует — : cef_main_args_t(r)
49 Пустое тело функции.
```

<a id="sym-1773302"></a>

## CefMainArgs::CefMainArgs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 50 · function

```
CefMainArgs::CefMainArgs(HINSTANCE hInstance)
```

AST · строки 50–50

```
50 Инициализирует — : cef_main_args_t{hInstance}
50 Пустое тело функции.
```

<a id="sym-1773303"></a>

## CefWindowInfoTraits::init

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 56 · function

```
void CefWindowInfoTraits::init(struct_type * s)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1773304"></a>

## CefWindowInfoTraits::clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 58 · function

```
void CefWindowInfoTraits::clear(struct_type * s)
```

Передаёт управление cef_string_clear с аргументами &s->window_name. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает cef_string_clear(&s->window_name)
```

<a id="sym-1773305"></a>

## CefWindowInfoTraits::set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 62 · function

```
void CefWindowInfoTraits::set(const struct_type * src,struct_type * target,bool copy)
```

AST · строки 62–77

```
65 Записывает в target->ex_style значение src->ex_style
66 Вызывает cef_string_set(src->window_name.str, src->window_name.length, &target->window_name, copy)
68 Записывает в target->style значение src->style
69 Записывает в target->bounds значение src->bounds
70 Записывает в target->parent_window значение src->parent_window
71 Записывает в target->menu значение src->menu
72 Записывает в target->windowless_rendering_enabled значение src->windowless_rendering_enabled
73 Записывает в target->shared_texture_enabled значение src->shared_texture_enabled
74 Записывает в target->external_begin_frame_enabled значение src->external_begin_frame_enabled
75 Записывает в target->window значение src->window
76 Записывает в target->runtime_style значение src->runtime_style
```

<a id="sym-1773306"></a>

## CefWindowInfo::CefWindowInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 87 · function

```
CefWindowInfo::CefWindowInfo()
```

AST · строки 87–87

```
87 Инициализирует — : parent()
87 Пустое тело функции.
```

<a id="sym-1773307"></a>

## CefWindowInfo::CefWindowInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 88 · function

```
CefWindowInfo::CefWindowInfo(const cef_window_info_t & r)
```

AST · строки 88–88

```
88 Инициализирует — : parent(r)
88 Пустое тело функции.
```

<a id="sym-1773308"></a>

## CefWindowInfo::CefWindowInfo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 89 · function

```
CefWindowInfo::CefWindowInfo(const CefWindowInfo & r)
```

AST · строки 89–89

```
89 Инициализирует — : parent(r)
89 Пустое тело функции.
```

<a id="sym-1773309"></a>

## CefWindowInfo::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 91 · prototype

```
CefWindowInfo & CefWindowInfo::operator =(const CefWindowInfo &)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1773310"></a>

## CefWindowInfo::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 92 · prototype

```
CefWindowInfo & CefWindowInfo::operator =(CefWindowInfo &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1773311"></a>

## CefWindowInfo::SetAsChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 97 · function

```
void CefWindowInfo::SetAsChild(CefWindowHandle parent,const CefRect & windowBounds)
```

AST · строки 97–102

```
98 Записывает в style значение WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_TABSTOP | WS_VISIBLE
100 Записывает в parent_window значение parent
101 Записывает в bounds значение windowBounds
```

<a id="sym-1773312"></a>

## CefWindowInfo::SetAsPopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 107 · function

```
void CefWindowInfo::SetAsPopup(CefWindowHandle parent,const CefString & windowName)
```

AST · строки 107–117

```
108 Записывает в style значение WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_VISIBLE
110 Записывает в parent_window значение parent
111 Записывает в bounds.x значение CW_USEDEFAULT
112 Записывает в bounds.y значение CW_USEDEFAULT
113 Записывает в bounds.width значение CW_USEDEFAULT
114 Записывает в bounds.height значение CW_USEDEFAULT
116 Вызывает cef_string_copy(windowName.c_str(), windowName.length(), &window_name)
```

<a id="sym-1773313"></a>

## CefWindowInfo::SetAsWindowless

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 131 · function

```
void CefWindowInfo::SetAsWindowless(CefWindowHandle parent)
```

AST · строки 131–135

```
132 Записывает в windowless_rendering_enabled значение TRUE
133 Записывает в parent_window значение parent
134 Записывает в runtime_style значение CEF_RUNTIME_STYLE_ALLOY
```

<a id="sym-1773314"></a>

## CefRunWinMainWithPreferredStackSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 166 · prototype

```
int CefRunWinMainWithPreferredStackSize(wWinMainPtr wWinMain,HINSTANCE hInstance,LPWSTR lpCmdLine,int nCmdShow)
```

Комментарий исходника

```

Run the main thread on 32-bit Windows using a fiber with the preferred 4MiB
stack size. This function must be called at the top of the executable entry
point function (`main()` or `wWinMain()`). It is used in combination with
the initial stack size of 0.5MiB configured via the `/STACK:0x80000` linker
flag on executable targets. This saves significant memory on threads (like
those in the Windows thread pool, and others) whose stack size can only be
controlled via the linker flag.

CEF's main thread needs at least a 1.5 MiB stack size in order to avoid
stack overflow crashes. However, if this is set in the PE file then other
threads get this size as well, leading to address-space exhaustion in 32-bit
CEF. This function uses fibers to switch the main thread to a 4 MiB stack
(roughly the same effective size as the 64-bit build's 8 MiB stack) before
running any other code.

Choose the function variant that matches the entry point function type used
by the executable. Reusing the entry point minimizes confusion when
examining call stacks in crash reports.

If this function is already running on the fiber it will return -1
immediately, meaning that execution should proceed with the remainder of the
entry point function. Otherwise, this function will block until the entry
point function has completed execution on the fiber and then return a result
>= 0, meaning that the entry point function should return the result
immediately without proceeding with execution.
```

<a id="sym-1773315"></a>

## CefRunMainWithPreferredStackSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 170 · prototype

```
int CefRunMainWithPreferredStackSize(mainPtr main,int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1773316"></a>

## CefSetOSModalLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/internal/cef_win.h, строка 177 · prototype

```
void CefSetOSModalLoop(bool osModalLoop)
```

Комментарий исходника

```

Set to true before calling Windows APIs like TrackPopupMenu that enter a
modal message loop. Set to false after exiting the modal message loop.
```

<a id="sym-1773317"></a>

## CefExecuteJavaScriptWithUserGestureForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_helpers.h, строка 58 · prototype

```
void CefExecuteJavaScriptWithUserGestureForTests(CefRefPtr<CefFrame> frame,const CefString & javascript)
```

Комментарий исходника

```
--cef(optional_param=javascript)--
```

<a id="sym-1773318"></a>

## CefSetDataDirectoryForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_helpers.h, строка 68 · prototype

```
void CefSetDataDirectoryForTests(const CefString & dir)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773319"></a>

## CefIsFeatureEnabledForTests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_helpers.h, строка 76 · prototype

```
bool CefIsFeatureEnabledForTests(const CefString & feature_name)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773320"></a>

## CefTestServer::CreateAndStart

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 89 · prototype

```
CefRefPtr<CefTestServer> CefTestServer::CreateAndStart(uint16_t port,bool https_server,cef_test_cert_type_t https_cert_type,CefRefPtr<CefTestServerHandler> handler)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773321"></a>

## CefTestServer::Stop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 101 · prototype

```
void CefTestServer::Stop()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773322"></a>

## CefTestServer::GetOrigin

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 108 · prototype

```
CefString CefTestServer::GetOrigin()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773323"></a>

## CefTestServerHandler::OnTestServerRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 127 · prototype

```
bool CefTestServerHandler::OnTestServerRequest(CefRefPtr<CefTestServer> server,CefRefPtr<CefRequest> request,CefRefPtr<CefTestServerConnection> connection)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773324"></a>

## CefTestServerConnection::SendHttp200Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 150 · prototype

```
void CefTestServerConnection::SendHttp200Response(const CefString & content_type,const void * data,size_t data_size)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773325"></a>

## CefTestServerConnection::SendHttp404Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 159 · prototype

```
void CefTestServerConnection::SendHttp404Response()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773326"></a>

## CefTestServerConnection::SendHttp500Response

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 167 · prototype

```
void CefTestServerConnection::SendHttp500Response(const CefString & error_message)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773327"></a>

## CefTestServerConnection::SendHttpResponse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_test_server.h, строка 178 · prototype

```
void CefTestServerConnection::SendHttpResponse(int response_code,const CefString & content_type,const void * data,size_t data_size,const HeaderMap & extra_headers)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773328"></a>

## CefTranslatorTest::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 93 · prototype

```
CefRefPtr<CefTranslatorTest> CefTranslatorTest::Create()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773329"></a>

## CefTranslatorTest::GetVoid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 101 · prototype

```
void CefTranslatorTest::GetVoid()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773330"></a>

## CefTranslatorTest::GetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 107 · prototype

```
bool CefTranslatorTest::GetBool()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773331"></a>

## CefTranslatorTest::GetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 113 · prototype

```
int CefTranslatorTest::GetInt()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773332"></a>

## CefTranslatorTest::GetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 119 · prototype

```
double CefTranslatorTest::GetDouble()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773333"></a>

## CefTranslatorTest::GetLong

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 125 · prototype

```
long CefTranslatorTest::GetLong()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773334"></a>

## CefTranslatorTest::GetSizet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 131 · prototype

```
size_t CefTranslatorTest::GetSizet()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773335"></a>

## CefTranslatorTest::SetVoid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 137 · prototype

```
bool CefTranslatorTest::SetVoid()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773336"></a>

## CefTranslatorTest::SetBool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 143 · prototype

```
bool CefTranslatorTest::SetBool(bool val)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773337"></a>

## CefTranslatorTest::SetInt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 149 · prototype

```
bool CefTranslatorTest::SetInt(int val)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773338"></a>

## CefTranslatorTest::SetDouble

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 155 · prototype

```
bool CefTranslatorTest::SetDouble(double val)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773339"></a>

## CefTranslatorTest::SetLong

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 161 · prototype

```
bool CefTranslatorTest::SetLong(long val)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773340"></a>

## CefTranslatorTest::SetSizet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 167 · prototype

```
bool CefTranslatorTest::SetSizet(size_t val)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773341"></a>

## CefTranslatorTest::SetIntList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 178 · prototype

```
bool CefTranslatorTest::SetIntList(const std::vector<int> & val)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773342"></a>

## CefTranslatorTest::GetIntListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 184 · prototype

```
bool CefTranslatorTest::GetIntListByRef(IntList & val)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773343"></a>

## CefTranslatorTest::GetIntListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 190 · prototype

```
size_t CefTranslatorTest::GetIntListSize()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773344"></a>

## CefTranslatorTest::GetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 198 · prototype

```
CefString CefTranslatorTest::GetString()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773345"></a>

## CefTranslatorTest::SetString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 204 · prototype

```
bool CefTranslatorTest::SetString(const CefString & val)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773346"></a>

## CefTranslatorTest::GetStringByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 210 · prototype

```
void CefTranslatorTest::GetStringByRef(CefString & val)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773347"></a>

## CefTranslatorTest::SetStringList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 221 · prototype

```
bool CefTranslatorTest::SetStringList(const std::vector<CefString> & val)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773348"></a>

## CefTranslatorTest::GetStringListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 227 · prototype

```
bool CefTranslatorTest::GetStringListByRef(StringList & val)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773349"></a>

## CefTranslatorTest::SetStringMap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 238 · prototype

```
bool CefTranslatorTest::SetStringMap(const StringMap & val)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773350"></a>

## CefTranslatorTest::GetStringMapByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 244 · prototype

```
bool CefTranslatorTest::GetStringMapByRef(std::map<CefString,CefString> & val)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773351"></a>

## CefTranslatorTest::SetStringMultimap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 255 · prototype

```
bool CefTranslatorTest::SetStringMultimap(const std::multimap<CefString,CefString> & val)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773352"></a>

## CefTranslatorTest::GetStringMultimapByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 262 · prototype

```
bool CefTranslatorTest::GetStringMultimapByRef(StringMultimap & val)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773353"></a>

## CefTranslatorTest::GetPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 270 · prototype

```
CefPoint CefTranslatorTest::GetPoint()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773354"></a>

## CefTranslatorTest::SetPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 276 · prototype

```
bool CefTranslatorTest::SetPoint(const CefPoint & val)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773355"></a>

## CefTranslatorTest::GetPointByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 282 · prototype

```
void CefTranslatorTest::GetPointByRef(CefPoint & val)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773356"></a>

## CefTranslatorTest::SetPointList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 293 · prototype

```
bool CefTranslatorTest::SetPointList(const std::vector<CefPoint> & val)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773357"></a>

## CefTranslatorTest::GetPointListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 299 · prototype

```
bool CefTranslatorTest::GetPointListByRef(PointList & val)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773358"></a>

## CefTranslatorTest::GetPointListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 305 · prototype

```
size_t CefTranslatorTest::GetPointListSize()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773359"></a>

## CefTranslatorTest::GetRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 313 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::GetRefPtrLibrary(int val)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773360"></a>

## CefTranslatorTest::SetRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 322 · prototype

```
int CefTranslatorTest::SetRefPtrLibrary(CefRefPtr<CefTranslatorTestRefPtrLibrary> val)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773361"></a>

## CefTranslatorTest::SetRefPtrLibraryAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 330 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::SetRefPtrLibraryAndReturn(CefRefPtr<CefTranslatorTestRefPtrLibrary> val)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773362"></a>

## CefTranslatorTest::SetChildRefPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 339 · prototype

```
int CefTranslatorTest::SetChildRefPtrLibrary(CefRefPtr<CefTranslatorTestRefPtrLibraryChild> val)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773363"></a>

## CefTranslatorTest::SetChildRefPtrLibraryAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 348 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTest::SetChildRefPtrLibraryAndReturnParent(CefRefPtr<CefTranslatorTestRefPtrLibraryChild> val)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773364"></a>

## CefTranslatorTest::SetRefPtrLibraryList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 361 · prototype

```
bool CefTranslatorTest::SetRefPtrLibraryList(const std::vector<CefRefPtr<CefTranslatorTestRefPtrLibrary>> & val,int val1,int val2)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773365"></a>

## CefTranslatorTest::GetRefPtrLibraryListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 370 · prototype

```
bool CefTranslatorTest::GetRefPtrLibraryListByRef(RefPtrLibraryList & val,int val1,int val2)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773366"></a>

## CefTranslatorTest::GetRefPtrLibraryListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 378 · prototype

```
size_t CefTranslatorTest::GetRefPtrLibraryListSize()
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773367"></a>

## CefTranslatorTest::SetRefPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 388 · prototype

```
int CefTranslatorTest::SetRefPtrClient(CefRefPtr<CefTranslatorTestRefPtrClient> val)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773368"></a>

## CefTranslatorTest::SetRefPtrClientAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 395 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrClient> CefTranslatorTest::SetRefPtrClientAndReturn(CefRefPtr<CefTranslatorTestRefPtrClient> val)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773369"></a>

## CefTranslatorTest::SetChildRefPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 404 · prototype

```
int CefTranslatorTest::SetChildRefPtrClient(CefRefPtr<CefTranslatorTestRefPtrClientChild> val)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773370"></a>

## CefTranslatorTest::SetChildRefPtrClientAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 413 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrClient> CefTranslatorTest::SetChildRefPtrClientAndReturnParent(CefRefPtr<CefTranslatorTestRefPtrClientChild> val)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773371"></a>

## CefTranslatorTest::SetRefPtrClientList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 426 · prototype

```
bool CefTranslatorTest::SetRefPtrClientList(const std::vector<CefRefPtr<CefTranslatorTestRefPtrClient>> & val,int val1,int val2)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773372"></a>

## CefTranslatorTest::GetRefPtrClientListByRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 435 · prototype

```
bool CefTranslatorTest::GetRefPtrClientListByRef(RefPtrClientList & val,CefRefPtr<CefTranslatorTestRefPtrClient> val1,CefRefPtr<CefTranslatorTestRefPtrClient> val2)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773373"></a>

## CefTranslatorTest::GetRefPtrClientListSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 444 · prototype

```
size_t CefTranslatorTest::GetRefPtrClientListSize()
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773374"></a>

## CefTranslatorTest::GetOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 452 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::GetOwnPtrLibrary(int val)
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773375"></a>

## CefTranslatorTest::SetOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 461 · prototype

```
int CefTranslatorTest::SetOwnPtrLibrary(CefOwnPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773376"></a>

## CefTranslatorTest::SetOwnPtrLibraryAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 469 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::SetOwnPtrLibraryAndReturn(CefOwnPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773377"></a>

## CefTranslatorTest::SetChildOwnPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 478 · prototype

```
int CefTranslatorTest::SetChildOwnPtrLibrary(CefOwnPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773378"></a>

## CefTranslatorTest::SetChildOwnPtrLibraryAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 487 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTest::SetChildOwnPtrLibraryAndReturnParent(CefOwnPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773379"></a>

## CefTranslatorTest::SetOwnPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 498 · prototype

```
int CefTranslatorTest::SetOwnPtrClient(CefOwnPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773380"></a>

## CefTranslatorTest::SetOwnPtrClientAndReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 505 · prototype

```
CefOwnPtr<CefTranslatorTestScopedClient> CefTranslatorTest::SetOwnPtrClientAndReturn(CefOwnPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773381"></a>

## CefTranslatorTest::SetChildOwnPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 514 · prototype

```
int CefTranslatorTest::SetChildOwnPtrClient(CefOwnPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773382"></a>

## CefTranslatorTest::SetChildOwnPtrClientAndReturnParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 523 · prototype

```
CefOwnPtr<CefTranslatorTestScopedClient> CefTranslatorTest::SetChildOwnPtrClientAndReturnParent(CefOwnPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773383"></a>

## CefTranslatorTest::SetRawPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 534 · prototype

```
int CefTranslatorTest::SetRawPtrLibrary(CefRawPtr<CefTranslatorTestScopedLibrary> val)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773384"></a>

## CefTranslatorTest::SetChildRawPtrLibrary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 543 · prototype

```
int CefTranslatorTest::SetChildRawPtrLibrary(CefRawPtr<CefTranslatorTestScopedLibraryChild> val)
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773385"></a>

## CefTranslatorTest::SetRawPtrLibraryList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 556 · prototype

```
bool CefTranslatorTest::SetRawPtrLibraryList(const std::vector<CefRawPtr<CefTranslatorTestScopedLibrary>> & val,int val1,int val2)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773386"></a>

## CefTranslatorTest::SetRawPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 569 · prototype

```
int CefTranslatorTest::SetRawPtrClient(CefRawPtr<CefTranslatorTestScopedClient> val)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773387"></a>

## CefTranslatorTest::SetChildRawPtrClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 577 · prototype

```
int CefTranslatorTest::SetChildRawPtrClient(CefRawPtr<CefTranslatorTestScopedClientChild> val)
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773388"></a>

## CefTranslatorTest::SetRawPtrClientList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 590 · prototype

```
bool CefTranslatorTest::SetRawPtrClientList(const std::vector<CefRawPtr<CefTranslatorTestScopedClient>> & val,int val1,int val2)
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773389"></a>

## CefTranslatorTestRefPtrLibrary::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 606 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibrary> CefTranslatorTestRefPtrLibrary::Create(int value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773390"></a>

## CefTranslatorTestRefPtrLibrary::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 612 · prototype

```
int CefTranslatorTestRefPtrLibrary::GetValue()
```

Явное объявление · строки 612–612

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773391"></a>

## CefTranslatorTestRefPtrLibrary::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 618 · prototype

```
void CefTranslatorTestRefPtrLibrary::SetValue(int value)
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773392"></a>

## CefTranslatorTestRefPtrLibraryChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 632 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibraryChild> CefTranslatorTestRefPtrLibraryChild::Create(int value,int other_value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773393"></a>

## CefTranslatorTestRefPtrLibraryChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 639 · prototype

```
int CefTranslatorTestRefPtrLibraryChild::GetOtherValue()
```

Явное объявление · строки 639–639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773394"></a>

## CefTranslatorTestRefPtrLibraryChild::SetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 645 · prototype

```
void CefTranslatorTestRefPtrLibraryChild::SetOtherValue(int value)
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773395"></a>

## CefTranslatorTestRefPtrLibraryChildChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 660 · prototype

```
CefRefPtr<CefTranslatorTestRefPtrLibraryChildChild> CefTranslatorTestRefPtrLibraryChildChild::Create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773396"></a>

## CefTranslatorTestRefPtrLibraryChildChild::GetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 666 · prototype

```
int CefTranslatorTestRefPtrLibraryChildChild::GetOtherOtherValue()
```

Явное объявление · строки 666–666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773397"></a>

## CefTranslatorTestRefPtrLibraryChildChild::SetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 672 · prototype

```
void CefTranslatorTestRefPtrLibraryChildChild::SetOtherOtherValue(int value)
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773398"></a>

## CefTranslatorTestRefPtrClient::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 685 · prototype

```
int CefTranslatorTestRefPtrClient::GetValue()
```

Явное объявление · строки 685–685

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773399"></a>

## CefTranslatorTestRefPtrClientChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 699 · prototype

```
int CefTranslatorTestRefPtrClientChild::GetOtherValue()
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773400"></a>

## CefTranslatorTestScopedLibrary::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 712 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibrary> CefTranslatorTestScopedLibrary::Create(int value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773401"></a>

## CefTranslatorTestScopedLibrary::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 718 · prototype

```
int CefTranslatorTestScopedLibrary::GetValue()
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773402"></a>

## CefTranslatorTestScopedLibrary::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 724 · prototype

```
void CefTranslatorTestScopedLibrary::SetValue(int value)
```

Явное объявление · строки 724–724

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773403"></a>

## CefTranslatorTestScopedLibraryChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 738 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibraryChild> CefTranslatorTestScopedLibraryChild::Create(int value,int other_value)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773404"></a>

## CefTranslatorTestScopedLibraryChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 745 · prototype

```
int CefTranslatorTestScopedLibraryChild::GetOtherValue()
```

Явное объявление · строки 745–745

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773405"></a>

## CefTranslatorTestScopedLibraryChild::SetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 751 · prototype

```
void CefTranslatorTestScopedLibraryChild::SetOtherValue(int value)
```

Явное объявление · строки 751–751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773406"></a>

## CefTranslatorTestScopedLibraryChildChild::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 766 · prototype

```
CefOwnPtr<CefTranslatorTestScopedLibraryChildChild> CefTranslatorTestScopedLibraryChildChild::Create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773407"></a>

## CefTranslatorTestScopedLibraryChildChild::GetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 772 · prototype

```
int CefTranslatorTestScopedLibraryChildChild::GetOtherOtherValue()
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773408"></a>

## CefTranslatorTestScopedLibraryChildChild::SetOtherOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 778 · prototype

```
void CefTranslatorTestScopedLibraryChildChild::SetOtherOtherValue(int value)
```

Явное объявление · строки 778–778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773409"></a>

## CefTranslatorTestScopedClient::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 791 · prototype

```
int CefTranslatorTestScopedClient::GetValue()
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773410"></a>

## CefTranslatorTestScopedClientChild::GetOtherValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/test/cef_translator_test.h, строка 805 · prototype

```
int CefTranslatorTestScopedClientChild::GetOtherValue()
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773411"></a>

## CefBoxLayout::SetFlexForView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_box_layout.h, строка 64 · prototype

```
void CefBoxLayout::SetFlexForView(CefRefPtr<CefView> view,int flex)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773412"></a>

## CefBoxLayout::ClearFlexForView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_box_layout.h, строка 71 · prototype

```
void CefBoxLayout::ClearFlexForView(CefRefPtr<CefView> view)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773413"></a>

## CefBrowserView::CreateBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view.h, строка 62 · prototype

```
CefRefPtr<CefBrowserView> CefBrowserView::CreateBrowserView(CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context,CefRefPtr<CefBrowserViewDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=delegate,
optional_param=extra_info)--
```

<a id="sym-1773414"></a>

## CefBrowserView::GetForBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view.h, строка 74 · prototype

```
CefRefPtr<CefBrowserView> CefBrowserView::GetForBrowser(CefRefPtr<CefBrowser> browser)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773415"></a>

## CefBrowserView::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view.h, строка 81 · prototype

```
CefRefPtr<CefBrowser> CefBrowserView::GetBrowser()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773416"></a>

## CefBrowserView::GetChromeToolbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view.h, строка 92 · prototype

```
CefRefPtr<CefView> CefBrowserView::GetChromeToolbar()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773417"></a>

## CefBrowserView::SetPreferAccelerators

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view.h, строка 109 · prototype

```
void CefBrowserView::SetPreferAccelerators(bool prefer_accelerators)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773418"></a>

## CefBrowserView::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view.h, строка 116 · prototype

```
cef_runtime_style_t CefBrowserView::GetRuntimeStyle()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773419"></a>

## CefBrowserViewDelegate::OnBrowserCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 64 · function

```
void CefBrowserViewDelegate::OnBrowserCreated(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowser> browser)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1773420"></a>

## CefBrowserViewDelegate::OnBrowserDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 74 · function

```
void CefBrowserViewDelegate::OnBrowserDestroyed(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowser> browser)
```

AST · строки 74–75

```
75 Пустое тело функции.
```

<a id="sym-1773421"></a>

## CefBrowserViewDelegate::GetDelegateForPopupBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 85 · function

```
CefRefPtr<CefBrowserViewDelegate> CefBrowserViewDelegate::GetDelegateForPopupBrowserView(CefRefPtr<CefBrowserView> browser_view,const CefBrowserSettings & settings,CefRefPtr<CefClient> client,bool is_devtools)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 85–91

```
90 Возвращает this
```

<a id="sym-1773422"></a>

## CefBrowserViewDelegate::OnPopupBrowserViewCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 103 · function

```
bool CefBrowserViewDelegate::OnPopupBrowserViewCreated(CefRefPtr<CefBrowserView> browser_view,CefRefPtr<CefBrowserView> popup_browser_view,bool is_devtools)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–108

```
107 Возвращает false
```

<a id="sym-1773423"></a>

## CefBrowserViewDelegate::GetChromeToolbarType

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 116 · function

```
ChromeToolbarType CefBrowserViewDelegate::GetChromeToolbarType(CefRefPtr<CefBrowserView> browser_view)
```

AST · строки 116–119

```
118 Возвращает CEF_CTT_NONE
```

<a id="sym-1773424"></a>

## CefBrowserViewDelegate::UseFramelessWindowForPictureInPicture

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 127 · function

```
bool CefBrowserViewDelegate::UseFramelessWindowForPictureInPicture(CefRefPtr<CefBrowserView> browser_view)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–130

```
129 Возвращает false
```

<a id="sym-1773425"></a>

## CefBrowserViewDelegate::OnGestureCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 139 · function

```
bool CefBrowserViewDelegate::OnGestureCommand(CefRefPtr<CefBrowserView> browser_view,cef_gesture_command_t gesture_command)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–142

```
141 Возвращает false
```

<a id="sym-1773426"></a>

## CefBrowserViewDelegate::GetBrowserRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_browser_view_delegate.h, строка 149 · function

```
cef_runtime_style_t CefBrowserViewDelegate::GetBrowserRuntimeStyle()
```

AST · строки 149–151

```
150 Возвращает CEF_RUNTIME_STYLE_DEFAULT
```

<a id="sym-1773427"></a>

## CefButton::AsLabelButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button.h, строка 57 · prototype

```
CefRefPtr<CefLabelButton> CefButton::AsLabelButton()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773428"></a>

## CefButton::SetState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button.h, строка 63 · prototype

```
void CefButton::SetState(cef_button_state_t state)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773429"></a>

## CefButton::GetState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button.h, строка 69 · prototype

```
cef_button_state_t CefButton::GetState()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773430"></a>

## CefButton::SetInkDropEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button.h, строка 75 · prototype

```
void CefButton::SetInkDropEnabled(bool enabled)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773431"></a>

## CefButton::SetTooltipText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button.h, строка 82 · prototype

```
void CefButton::SetTooltipText(const CefString & tooltip_text)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773432"></a>

## CefButton::SetAccessibleName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button.h, строка 89 · prototype

```
void CefButton::SetAccessibleName(const CefString & name)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773433"></a>

## CefButtonDelegate::OnButtonPressed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button_delegate.h, строка 56 · prototype

```
void CefButtonDelegate::OnButtonPressed(CefRefPtr<CefButton> button)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773434"></a>

## CefButtonDelegate::OnButtonStateChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_button_delegate.h, строка 62 · function

```
void CefButtonDelegate::OnButtonStateChanged(CefRefPtr<CefButton> button)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1773435"></a>

## CefDisplay::GetPrimaryDisplay

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 60 · prototype

```
CefRefPtr<CefDisplay> CefDisplay::GetPrimaryDisplay()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773436"></a>

## CefDisplay::GetDisplayNearestPoint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 67 · prototype

```
CefRefPtr<CefDisplay> CefDisplay::GetDisplayNearestPoint(const CefPoint & point,bool input_pixel_coords)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773437"></a>

## CefDisplay::GetDisplayMatchingBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 76 · prototype

```
CefRefPtr<CefDisplay> CefDisplay::GetDisplayMatchingBounds(const CefRect & bounds,bool input_pixel_coords)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773438"></a>

## CefDisplay::GetDisplayCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 85 · prototype

```
size_t CefDisplay::GetDisplayCount()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773439"></a>

## CefDisplay::GetAllDisplays

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 92 · prototype

```
void CefDisplay::GetAllDisplays(std::vector<CefRefPtr<CefDisplay>> & displays)
```

Комментарий исходника

```
--cef(count_func=displays:GetDisplayCount)--
```

<a id="sym-1773440"></a>

## CefDisplay::ConvertScreenPointToPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 99 · prototype

```
CefPoint CefDisplay::ConvertScreenPointToPixels(const CefPoint & point)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773441"></a>

## CefDisplay::ConvertScreenPointFromPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 106 · prototype

```
CefPoint CefDisplay::ConvertScreenPointFromPixels(const CefPoint & point)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773442"></a>

## CefDisplay::ConvertScreenRectToPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 113 · prototype

```
CefRect CefDisplay::ConvertScreenRectToPixels(const CefRect & rect)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773443"></a>

## CefDisplay::ConvertScreenRectFromPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 120 · prototype

```
CefRect CefDisplay::ConvertScreenRectFromPixels(const CefRect & rect)
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1773444"></a>

## CefDisplay::GetID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 126 · prototype

```
int64_t CefDisplay::GetID()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773445"></a>

## CefDisplay::GetDeviceScaleFactor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 135 · prototype

```
float CefDisplay::GetDeviceScaleFactor()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773446"></a>

## CefDisplay::ConvertPointToPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 142 · prototype

```
void CefDisplay::ConvertPointToPixels(CefPoint & point)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773447"></a>

## CefDisplay::ConvertPointFromPixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 149 · prototype

```
void CefDisplay::ConvertPointFromPixels(CefPoint & point)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773448"></a>

## CefDisplay::GetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 156 · prototype

```
CefRect CefDisplay::GetBounds()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773449"></a>

## CefDisplay::GetWorkArea

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 163 · prototype

```
CefRect CefDisplay::GetWorkArea()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773450"></a>

## CefDisplay::GetRotation

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_display.h, строка 169 · prototype

```
int CefDisplay::GetRotation()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773451"></a>

## CefLabelButton::CreateLabelButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 60 · prototype

```
CefRefPtr<CefLabelButton> CefLabelButton::CreateLabelButton(CefRefPtr<CefButtonDelegate> delegate,const CefString & text)
```

Комментарий исходника

```
--cef(optional_param=text)--
```

<a id="sym-1773452"></a>

## CefLabelButton::AsMenuButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 69 · prototype

```
CefRefPtr<CefMenuButton> CefLabelButton::AsMenuButton()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773453"></a>

## CefLabelButton::SetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 76 · prototype

```
void CefLabelButton::SetText(const CefString & text)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773454"></a>

## CefLabelButton::GetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 82 · prototype

```
CefString CefLabelButton::GetText()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773455"></a>

## CefLabelButton::SetImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 90 · prototype

```
void CefLabelButton::SetImage(cef_button_state_t button_state,CefRefPtr<CefImage> image)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773456"></a>

## CefLabelButton::GetImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 98 · prototype

```
CefRefPtr<CefImage> CefLabelButton::GetImage(cef_button_state_t button_state)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773457"></a>

## CefLabelButton::SetTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 104 · prototype

```
void CefLabelButton::SetTextColor(cef_button_state_t for_state,cef_color_t color)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773458"></a>

## CefLabelButton::SetEnabledTextColors

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 111 · prototype

```
void CefLabelButton::SetEnabledTextColors(cef_color_t color)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773459"></a>

## CefLabelButton::SetFontList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 126 · prototype

```
void CefLabelButton::SetFontList(const CefString & font_list)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773460"></a>

## CefLabelButton::SetHorizontalAlignment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 133 · prototype

```
void CefLabelButton::SetHorizontalAlignment(cef_horizontal_alignment_t alignment)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773461"></a>

## CefLabelButton::SetMinimumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 139 · prototype

```
void CefLabelButton::SetMinimumSize(const CefSize & size)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773462"></a>

## CefLabelButton::SetMaximumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_label_button.h, строка 145 · prototype

```
void CefLabelButton::SetMaximumSize(const CefSize & size)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773463"></a>

## CefLayout::AsBoxLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_layout.h, строка 58 · prototype

```
CefRefPtr<CefBoxLayout> CefLayout::AsBoxLayout()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773464"></a>

## CefLayout::AsFillLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_layout.h, строка 64 · prototype

```
CefRefPtr<CefFillLayout> CefLayout::AsFillLayout()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773465"></a>

## CefLayout::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_layout.h, строка 70 · prototype

```
bool CefLayout::IsValid()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773466"></a>

## CefMenuButton::CreateMenuButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_menu_button.h, строка 65 · prototype

```
CefRefPtr<CefMenuButton> CefMenuButton::CreateMenuButton(CefRefPtr<CefMenuButtonDelegate> delegate,const CefString & text)
```

Комментарий исходника

```
--cef(optional_param=text)--
```

<a id="sym-1773467"></a>

## CefMenuButton::ShowMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_menu_button.h, строка 76 · prototype

```
void CefMenuButton::ShowMenu(CefRefPtr<CefMenuModel> menu_model,const CefPoint & screen_point,cef_menu_anchor_position_t anchor_position)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773468"></a>

## CefMenuButton::TriggerMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_menu_button.h, строка 85 · prototype

```
void CefMenuButton::TriggerMenu()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773469"></a>

## CefMenuButtonDelegate::OnMenuButtonPressed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_menu_button_delegate.h, строка 66 · prototype

```
void CefMenuButtonDelegate::OnMenuButtonPressed(CefRefPtr<CefMenuButton> menu_button,const CefPoint & screen_point,CefRefPtr<CefMenuButtonPressedLock> button_pressed_lock)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773470"></a>

## CefOverlayController::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 60 · prototype

```
bool CefOverlayController::IsValid()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773471"></a>

## CefOverlayController::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 66 · prototype

```
bool CefOverlayController::IsSame(CefRefPtr<CefOverlayController> that)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773472"></a>

## CefOverlayController::GetContentsView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 72 · prototype

```
CefRefPtr<CefView> CefOverlayController::GetContentsView()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773473"></a>

## CefOverlayController::GetWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 79 · prototype

```
CefRefPtr<CefWindow> CefOverlayController::GetWindow()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773474"></a>

## CefOverlayController::GetDockingMode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 85 · prototype

```
cef_docking_mode_t CefOverlayController::GetDockingMode()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773475"></a>

## CefOverlayController::Destroy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 91 · prototype

```
void CefOverlayController::Destroy()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773476"></a>

## CefOverlayController::SetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 104 · prototype

```
void CefOverlayController::SetBounds(const CefRect & bounds)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773477"></a>

## CefOverlayController::GetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 111 · prototype

```
CefRect CefOverlayController::GetBounds()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773478"></a>

## CefOverlayController::GetBoundsInScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 118 · prototype

```
CefRect CefOverlayController::GetBoundsInScreen()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773479"></a>

## CefOverlayController::SetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 131 · prototype

```
void CefOverlayController::SetSize(const CefSize & size)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773480"></a>

## CefOverlayController::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 137 · prototype

```
CefSize CefOverlayController::GetSize()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773481"></a>

## CefOverlayController::SetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 149 · prototype

```
void CefOverlayController::SetPosition(const CefPoint & position)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773482"></a>

## CefOverlayController::GetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 155 · prototype

```
CefPoint CefOverlayController::GetPosition()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773483"></a>

## CefOverlayController::SetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 163 · prototype

```
void CefOverlayController::SetInsets(const CefInsets & insets)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773484"></a>

## CefOverlayController::GetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 169 · prototype

```
CefInsets CefOverlayController::GetInsets()
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773485"></a>

## CefOverlayController::SizeToPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 180 · prototype

```
void CefOverlayController::SizeToPreferredSize()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773486"></a>

## CefOverlayController::SetVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 189 · prototype

```
void CefOverlayController::SetVisible(bool visible)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773487"></a>

## CefOverlayController::IsVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 198 · prototype

```
bool CefOverlayController::IsVisible()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773488"></a>

## CefOverlayController::IsDrawn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_overlay_controller.h, строка 207 · prototype

```
bool CefOverlayController::IsDrawn()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773489"></a>

## CefPanel::CreatePanel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 61 · prototype

```
CefRefPtr<CefPanel> CefPanel::CreatePanel(CefRefPtr<CefPanelDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1773490"></a>

## CefPanel::AsWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 67 · prototype

```
CefRefPtr<CefWindow> CefPanel::AsWindow()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773491"></a>

## CefPanel::SetToFillLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 73 · prototype

```
CefRefPtr<CefFillLayout> CefPanel::SetToFillLayout()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773492"></a>

## CefPanel::SetToBoxLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 79 · prototype

```
CefRefPtr<CefBoxLayout> CefPanel::SetToBoxLayout(const CefBoxLayoutSettings & settings)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773493"></a>

## CefPanel::GetLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 86 · prototype

```
CefRefPtr<CefLayout> CefPanel::GetLayout()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773494"></a>

## CefPanel::Layout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 93 · prototype

```
void CefPanel::Layout()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773495"></a>

## CefPanel::AddChildView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 99 · prototype

```
void CefPanel::AddChildView(CefRefPtr<CefView> view)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773496"></a>

## CefPanel::AddChildViewAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 106 · prototype

```
void CefPanel::AddChildViewAt(CefRefPtr<CefView> view,int index)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773497"></a>

## CefPanel::ReorderChildView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 113 · prototype

```
void CefPanel::ReorderChildView(CefRefPtr<CefView> view,int index)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773498"></a>

## CefPanel::RemoveChildView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 119 · prototype

```
void CefPanel::RemoveChildView(CefRefPtr<CefView> view)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773499"></a>

## CefPanel::RemoveAllChildViews

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 126 · prototype

```
void CefPanel::RemoveAllChildViews()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773500"></a>

## CefPanel::GetChildViewCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 132 · prototype

```
size_t CefPanel::GetChildViewCount()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773501"></a>

## CefPanel::GetChildViewAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_panel.h, строка 138 · prototype

```
CefRefPtr<CefView> CefPanel::GetChildViewAt(int index)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773502"></a>

## CefScrollView::CreateScrollView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 55 · prototype

```
CefRefPtr<CefScrollView> CefScrollView::CreateScrollView(CefRefPtr<CefViewDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1773503"></a>

## CefScrollView::SetContentView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 63 · prototype

```
void CefScrollView::SetContentView(CefRefPtr<CefView> view)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773504"></a>

## CefScrollView::GetContentView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 69 · prototype

```
CefRefPtr<CefView> CefScrollView::GetContentView()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773505"></a>

## CefScrollView::GetVisibleContentRect

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 75 · prototype

```
CefRect CefScrollView::GetVisibleContentRect()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773506"></a>

## CefScrollView::HasHorizontalScrollbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 81 · prototype

```
bool CefScrollView::HasHorizontalScrollbar()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773507"></a>

## CefScrollView::GetHorizontalScrollbarHeight

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 87 · prototype

```
int CefScrollView::GetHorizontalScrollbarHeight()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773508"></a>

## CefScrollView::HasVerticalScrollbar

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 93 · prototype

```
bool CefScrollView::HasVerticalScrollbar()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773509"></a>

## CefScrollView::GetVerticalScrollbarWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_scroll_view.h, строка 99 · prototype

```
int CefScrollView::GetVerticalScrollbarWidth()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773510"></a>

## CefTextfield::CreateTextfield

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 56 · prototype

```
CefRefPtr<CefTextfield> CefTextfield::CreateTextfield(CefRefPtr<CefTextfieldDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1773511"></a>

## CefTextfield::SetPasswordInput

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 63 · prototype

```
void CefTextfield::SetPasswordInput(bool password_input)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773512"></a>

## CefTextfield::IsPasswordInput

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 69 · prototype

```
bool CefTextfield::IsPasswordInput()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773513"></a>

## CefTextfield::SetReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 75 · prototype

```
void CefTextfield::SetReadOnly(bool read_only)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773514"></a>

## CefTextfield::IsReadOnly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 81 · prototype

```
bool CefTextfield::IsReadOnly()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773515"></a>

## CefTextfield::GetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 87 · prototype

```
CefString CefTextfield::GetText()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773516"></a>

## CefTextfield::SetText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 94 · prototype

```
void CefTextfield::SetText(const CefString & text)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773517"></a>

## CefTextfield::AppendText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 100 · prototype

```
void CefTextfield::AppendText(const CefString & text)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773518"></a>

## CefTextfield::InsertOrReplaceText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 106 · prototype

```
void CefTextfield::InsertOrReplaceText(const CefString & text)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773519"></a>

## CefTextfield::HasSelection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 112 · prototype

```
bool CefTextfield::HasSelection()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773520"></a>

## CefTextfield::GetSelectedText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 118 · prototype

```
CefString CefTextfield::GetSelectedText()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773521"></a>

## CefTextfield::SelectAll

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 126 · prototype

```
void CefTextfield::SelectAll(bool reversed)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773522"></a>

## CefTextfield::ClearSelection

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 132 · prototype

```
void CefTextfield::ClearSelection()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773523"></a>

## CefTextfield::GetSelectedRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 138 · prototype

```
CefRange CefTextfield::GetSelectedRange()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773524"></a>

## CefTextfield::SelectRange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 144 · prototype

```
void CefTextfield::SelectRange(const CefRange & range)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773525"></a>

## CefTextfield::GetCursorPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 150 · prototype

```
size_t CefTextfield::GetCursorPosition()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773526"></a>

## CefTextfield::SetTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 156 · prototype

```
void CefTextfield::SetTextColor(cef_color_t color)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773527"></a>

## CefTextfield::GetTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 162 · prototype

```
cef_color_t CefTextfield::GetTextColor()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773528"></a>

## CefTextfield::SetSelectionTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 168 · prototype

```
void CefTextfield::SetSelectionTextColor(cef_color_t color)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773529"></a>

## CefTextfield::GetSelectionTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 174 · prototype

```
cef_color_t CefTextfield::GetSelectionTextColor()
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773530"></a>

## CefTextfield::SetSelectionBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 180 · prototype

```
void CefTextfield::SetSelectionBackgroundColor(cef_color_t color)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773531"></a>

## CefTextfield::GetSelectionBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 186 · prototype

```
cef_color_t CefTextfield::GetSelectionBackgroundColor()
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773532"></a>

## CefTextfield::SetFontList

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 201 · prototype

```
void CefTextfield::SetFontList(const CefString & font_list)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773533"></a>

## CefTextfield::ApplyTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 209 · prototype

```
void CefTextfield::ApplyTextColor(cef_color_t color,const CefRange & range)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773534"></a>

## CefTextfield::ApplyTextStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 218 · prototype

```
void CefTextfield::ApplyTextStyle(cef_text_style_t style,bool add,const CefRange & range)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773535"></a>

## CefTextfield::IsCommandEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 227 · prototype

```
bool CefTextfield::IsCommandEnabled(cef_text_field_commands_t command_id)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773536"></a>

## CefTextfield::ExecuteCommand

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 233 · prototype

```
void CefTextfield::ExecuteCommand(cef_text_field_commands_t command_id)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773537"></a>

## CefTextfield::ClearEditHistory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 239 · prototype

```
void CefTextfield::ClearEditHistory()
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773538"></a>

## CefTextfield::SetPlaceholderText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 246 · prototype

```
void CefTextfield::SetPlaceholderText(const CefString & text)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773539"></a>

## CefTextfield::GetPlaceholderText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 253 · prototype

```
CefString CefTextfield::GetPlaceholderText()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773540"></a>

## CefTextfield::SetPlaceholderTextColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 259 · prototype

```
void CefTextfield::SetPlaceholderTextColor(cef_color_t color)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773541"></a>

## CefTextfield::SetAccessibleName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield.h, строка 265 · prototype

```
void CefTextfield::SetAccessibleName(const CefString & name)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773542"></a>

## CefTextfieldDelegate::OnKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield_delegate.h, строка 59 · function

```
bool CefTextfieldDelegate::OnKeyEvent(CefRefPtr<CefTextfield> textfield,const CefKeyEvent & event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-1773543"></a>

## CefTextfieldDelegate::OnAfterUserAction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_textfield_delegate.h, строка 68 · function

```
void CefTextfieldDelegate::OnAfterUserAction(CefRefPtr<CefTextfield> textfield)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1773544"></a>

## CefView::AsBrowserView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 63 · prototype

```
CefRefPtr<CefBrowserView> CefView::AsBrowserView()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773545"></a>

## CefView::AsButton

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 69 · prototype

```
CefRefPtr<CefButton> CefView::AsButton()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773546"></a>

## CefView::AsPanel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 75 · prototype

```
CefRefPtr<CefPanel> CefView::AsPanel()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773547"></a>

## CefView::AsScrollView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 81 · prototype

```
CefRefPtr<CefScrollView> CefView::AsScrollView()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773548"></a>

## CefView::AsTextfield

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 87 · prototype

```
CefRefPtr<CefTextfield> CefView::AsTextfield()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773549"></a>

## CefView::GetTypeString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 94 · prototype

```
CefString CefView::GetTypeString()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773550"></a>

## CefView::ToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 103 · prototype

```
CefString CefView::ToString(bool include_children)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773551"></a>

## CefView::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 109 · prototype

```
bool CefView::IsValid()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773552"></a>

## CefView::IsAttached

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 116 · prototype

```
bool CefView::IsAttached()
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773553"></a>

## CefView::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 122 · prototype

```
bool CefView::IsSame(CefRefPtr<CefView> that)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773554"></a>

## CefView::GetDelegate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 128 · prototype

```
CefRefPtr<CefViewDelegate> CefView::GetDelegate()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773555"></a>

## CefView::GetWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 134 · prototype

```
CefRefPtr<CefWindow> CefView::GetWindow()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773556"></a>

## CefView::GetID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 140 · prototype

```
int CefView::GetID()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773557"></a>

## CefView::SetID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 147 · prototype

```
void CefView::SetID(int id)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773558"></a>

## CefView::GetGroupID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 153 · prototype

```
int CefView::GetGroupID()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773559"></a>

## CefView::SetGroupID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 161 · prototype

```
void CefView::SetGroupID(int group_id)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773560"></a>

## CefView::GetParentView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 167 · prototype

```
CefRefPtr<CefView> CefView::GetParentView()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773561"></a>

## CefView::GetViewForID

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 175 · prototype

```
CefRefPtr<CefView> CefView::GetViewForID(int id)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773562"></a>

## CefView::SetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 182 · prototype

```
void CefView::SetBounds(const CefRect & bounds)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773563"></a>

## CefView::GetBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 189 · prototype

```
CefRect CefView::GetBounds()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773564"></a>

## CefView::GetBoundsInScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 196 · prototype

```
CefRect CefView::GetBoundsInScreen()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773565"></a>

## CefView::SetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 203 · prototype

```
void CefView::SetSize(const CefSize & size)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773566"></a>

## CefView::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 210 · prototype

```
CefSize CefView::GetSize()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773567"></a>

## CefView::SetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 217 · prototype

```
void CefView::SetPosition(const CefPoint & position)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773568"></a>

## CefView::GetPosition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 224 · prototype

```
CefPoint CefView::GetPosition()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773569"></a>

## CefView::SetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 231 · prototype

```
void CefView::SetInsets(const CefInsets & insets)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773570"></a>

## CefView::GetInsets

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 238 · prototype

```
CefInsets CefView::GetInsets()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773571"></a>

## CefView::GetPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 246 · prototype

```
CefSize CefView::GetPreferredSize()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773572"></a>

## CefView::SizeToPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 253 · prototype

```
void CefView::SizeToPreferredSize()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773573"></a>

## CefView::GetMinimumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 260 · prototype

```
CefSize CefView::GetMinimumSize()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773574"></a>

## CefView::GetMaximumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 267 · prototype

```
CefSize CefView::GetMaximumSize()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773575"></a>

## CefView::GetHeightForWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 273 · prototype

```
int CefView::GetHeightForWidth(int width)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773576"></a>

## CefView::InvalidateLayout

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 281 · prototype

```
void CefView::InvalidateLayout()
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773577"></a>

## CefView::SetVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 293 · prototype

```
void CefView::SetVisible(bool visible)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773578"></a>

## CefView::IsVisible

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 304 · prototype

```
bool CefView::IsVisible()
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773579"></a>

## CefView::IsDrawn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 314 · prototype

```
bool CefView::IsDrawn()
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773580"></a>

## CefView::SetEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 323 · prototype

```
void CefView::SetEnabled(bool enabled)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773581"></a>

## CefView::IsEnabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 329 · prototype

```
bool CefView::IsEnabled()
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773582"></a>

## CefView::SetFocusable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 337 · prototype

```
void CefView::SetFocusable(bool focusable)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773583"></a>

## CefView::IsFocusable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 343 · prototype

```
bool CefView::IsFocusable()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773584"></a>

## CefView::IsAccessibilityFocusable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 350 · prototype

```
bool CefView::IsAccessibilityFocusable()
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773585"></a>

## CefView::RequestFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 357 · prototype

```
void CefView::RequestFocus()
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773586"></a>

## CefView::SetBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 364 · prototype

```
void CefView::SetBackgroundColor(cef_color_t color)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773587"></a>

## CefView::GetBackgroundColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 374 · prototype

```
cef_color_t CefView::GetBackgroundColor()
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773588"></a>

## CefView::GetThemeColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 383 · prototype

```
cef_color_t CefView::GetThemeColor(int color_id)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773589"></a>

## CefView::ConvertPointToScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 393 · prototype

```
bool CefView::ConvertPointToScreen(CefPoint & point)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773590"></a>

## CefView::ConvertPointFromScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 403 · prototype

```
bool CefView::ConvertPointFromScreen(CefPoint & point)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773591"></a>

## CefView::ConvertPointToWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 411 · prototype

```
bool CefView::ConvertPointToWindow(CefPoint & point)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773592"></a>

## CefView::ConvertPointFromWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 419 · prototype

```
bool CefView::ConvertPointFromWindow(CefPoint & point)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773593"></a>

## CefView::ConvertPointToView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 428 · prototype

```
bool CefView::ConvertPointToView(CefRefPtr<CefView> view,CefPoint & point)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773594"></a>

## CefView::ConvertPointFromView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view.h, строка 437 · prototype

```
bool CefView::ConvertPointFromView(CefRefPtr<CefView> view,CefPoint & point)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773595"></a>

## CefViewDelegate::GetPreferredSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 59 · function

```
CefSize CefViewDelegate::GetPreferredSize(CefRefPtr<CefView> view)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает CefSize()
```

<a id="sym-1773596"></a>

## CefViewDelegate::GetMinimumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 67 · function

```
CefSize CefViewDelegate::GetMinimumSize(CefRefPtr<CefView> view)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает CefSize()
```

<a id="sym-1773597"></a>

## CefViewDelegate::GetMaximumSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 73 · function

```
CefSize CefViewDelegate::GetMaximumSize(CefRefPtr<CefView> view)
```

Возвращает результат CefSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает CefSize()
```

<a id="sym-1773598"></a>

## CefViewDelegate::GetHeightForWidth

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 82 · function

```
int CefViewDelegate::GetHeightForWidth(CefRefPtr<CefView> view,int width)
```

AST · строки 82–84

```
83 Возвращает 0
```

<a id="sym-1773599"></a>

## CefViewDelegate::OnParentViewChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 94 · function

```
void CefViewDelegate::OnParentViewChanged(CefRefPtr<CefView> view,bool added,CefRefPtr<CefView> parent)
```

AST · строки 94–96

```
96 Пустое тело функции.
```

<a id="sym-1773600"></a>

## CefViewDelegate::OnChildViewChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 106 · function

```
void CefViewDelegate::OnChildViewChanged(CefRefPtr<CefView> view,bool added,CefRefPtr<CefView> child)
```

AST · строки 106–108

```
108 Пустое тело функции.
```

<a id="sym-1773601"></a>

## CefViewDelegate::OnWindowChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 114 · function

```
void CefViewDelegate::OnWindowChanged(CefRefPtr<CefView> view,bool added)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1773602"></a>

## CefViewDelegate::OnLayoutChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 120 · function

```
void CefViewDelegate::OnLayoutChanged(CefRefPtr<CefView> view,const CefRect & new_bounds)
```

AST · строки 120–121

```
121 Пустое тело функции.
```

<a id="sym-1773603"></a>

## CefViewDelegate::OnFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 127 · function

```
void CefViewDelegate::OnFocus(CefRefPtr<CefView> view)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1773604"></a>

## CefViewDelegate::OnBlur

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 133 · function

```
void CefViewDelegate::OnBlur(CefRefPtr<CefView> view)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1773605"></a>

## CefViewDelegate::OnThemeChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_view_delegate.h, строка 154 · function

```
void CefViewDelegate::OnThemeChanged(CefRefPtr<CefView> view)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1773606"></a>

## CefWindow::CreateTopLevelWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 64 · prototype

```
CefRefPtr<CefWindow> CefWindow::CreateTopLevelWindow(CefRefPtr<CefWindowDelegate> delegate)
```

Комментарий исходника

```
--cef(optional_param=delegate)--
```

<a id="sym-1773607"></a>

## CefWindow::Show

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 71 · prototype

```
void CefWindow::Show()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773608"></a>

## CefWindow::ShowAsBrowserModalDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 84 · prototype

```
void CefWindow::ShowAsBrowserModalDialog(CefRefPtr<CefBrowserView> browser_view)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773609"></a>

## CefWindow::Hide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 91 · prototype

```
void CefWindow::Hide()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773610"></a>

## CefWindow::CenterWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 97 · prototype

```
void CefWindow::CenterWindow(const CefSize & size)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773611"></a>

## CefWindow::Close

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 103 · prototype

```
void CefWindow::Close()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773612"></a>

## CefWindow::IsClosed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 109 · prototype

```
bool CefWindow::IsClosed()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773613"></a>

## CefWindow::Activate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 115 · prototype

```
void CefWindow::Activate()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773614"></a>

## CefWindow::Deactivate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 122 · prototype

```
void CefWindow::Deactivate()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773615"></a>

## CefWindow::IsActive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 128 · prototype

```
bool CefWindow::IsActive()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773616"></a>

## CefWindow::BringToTop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 134 · prototype

```
void CefWindow::BringToTop()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773617"></a>

## CefWindow::SetAlwaysOnTop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 140 · prototype

```
void CefWindow::SetAlwaysOnTop(bool on_top)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773618"></a>

## CefWindow::IsAlwaysOnTop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 147 · prototype

```
bool CefWindow::IsAlwaysOnTop()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773619"></a>

## CefWindow::Maximize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 153 · prototype

```
void CefWindow::Maximize()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773620"></a>

## CefWindow::Minimize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 159 · prototype

```
void CefWindow::Minimize()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773621"></a>

## CefWindow::Restore

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 165 · prototype

```
void CefWindow::Restore()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773622"></a>

## CefWindow::SetFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 173 · prototype

```
void CefWindow::SetFullscreen(bool fullscreen)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773623"></a>

## CefWindow::IsMaximized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 179 · prototype

```
bool CefWindow::IsMaximized()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773624"></a>

## CefWindow::IsMinimized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 185 · prototype

```
bool CefWindow::IsMinimized()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773625"></a>

## CefWindow::IsFullscreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 191 · prototype

```
bool CefWindow::IsFullscreen()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773626"></a>

## CefWindow::SetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 197 · prototype

```
void CefWindow::SetTitle(const CefString & title)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773627"></a>

## CefWindow::GetTitle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 203 · prototype

```
CefString CefWindow::GetTitle()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773628"></a>

## CefWindow::SetWindowIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 210 · prototype

```
void CefWindow::SetWindowIcon(CefRefPtr<CefImage> image)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773629"></a>

## CefWindow::GetWindowIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 216 · prototype

```
CefRefPtr<CefImage> CefWindow::GetWindowIcon()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773630"></a>

## CefWindow::SetWindowAppIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 225 · prototype

```
void CefWindow::SetWindowAppIcon(CefRefPtr<CefImage> image)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773631"></a>

## CefWindow::GetWindowAppIcon

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 231 · prototype

```
CefRefPtr<CefImage> CefWindow::GetWindowAppIcon()
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773632"></a>

## CefWindow::AddOverlayView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 264 · prototype

```
CefRefPtr<CefOverlayController> CefWindow::AddOverlayView(CefRefPtr<CefView> view,cef_docking_mode_t docking_mode,bool can_activate)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773633"></a>

## CefWindow::ShowMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 275 · prototype

```
void CefWindow::ShowMenu(CefRefPtr<CefMenuModel> menu_model,const CefPoint & screen_point,cef_menu_anchor_position_t anchor_position)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773634"></a>

## CefWindow::CancelMenu

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 283 · prototype

```
void CefWindow::CancelMenu()
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773635"></a>

## CefWindow::GetDisplay

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 290 · prototype

```
CefRefPtr<CefDisplay> CefWindow::GetDisplay()
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773636"></a>

## CefWindow::GetClientAreaBoundsInScreen

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 297 · prototype

```
CefRect CefWindow::GetClientAreaBoundsInScreen()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773637"></a>

## CefWindow::SetDraggableRegions

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 306 · prototype

```
void CefWindow::SetDraggableRegions(const std::vector<CefDraggableRegion> & regions)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773638"></a>

## CefWindow::GetWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 313 · prototype

```
CefWindowHandle CefWindow::GetWindowHandle()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773639"></a>

## CefWindow::SendKeyPress

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 323 · prototype

```
void CefWindow::SendKeyPress(int key_code,uint32_t event_flags)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773640"></a>

## CefWindow::SendMouseMove

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 331 · prototype

```
void CefWindow::SendMouseMove(int screen_x,int screen_y)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773641"></a>

## CefWindow::SendMouseEvents

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 343 · prototype

```
void CefWindow::SendMouseEvents(cef_mouse_button_type_t button,bool mouse_down,bool mouse_up)
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773642"></a>

## CefWindow::SetAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 362 · prototype

```
void CefWindow::SetAccelerator(int command_id,int key_code,bool shift_pressed,bool ctrl_pressed,bool alt_pressed,bool high_priority)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773643"></a>

## CefWindow::RemoveAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 373 · prototype

```
void CefWindow::RemoveAccelerator(int command_id)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773644"></a>

## CefWindow::RemoveAllAccelerators

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 379 · prototype

```
void CefWindow::RemoveAllAccelerators()
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773645"></a>

## CefWindow::SetThemeColor

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 404 · prototype

```
void CefWindow::SetThemeColor(int color_id,cef_color_t color)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773646"></a>

## CefWindow::ThemeChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 416 · prototype

```
void CefWindow::ThemeChanged()
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773647"></a>

## CefWindow::GetRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window.h, строка 423 · prototype

```
cef_runtime_style_t CefWindow::GetRuntimeStyle()
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773648"></a>

## CefWindowDelegate::OnWindowCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 56 · function

```
void CefWindowDelegate::OnWindowCreated(CefRefPtr<CefWindow> window)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1773649"></a>

## CefWindowDelegate::OnWindowClosing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 62 · function

```
void CefWindowDelegate::OnWindowClosing(CefRefPtr<CefWindow> window)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1773650"></a>

## CefWindowDelegate::OnWindowDestroyed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 70 · function

```
void CefWindowDelegate::OnWindowDestroyed(CefRefPtr<CefWindow> window)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1773651"></a>

## CefWindowDelegate::OnWindowActivationChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 76 · function

```
void CefWindowDelegate::OnWindowActivationChanged(CefRefPtr<CefWindow> window,bool active)
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-1773652"></a>

## CefWindowDelegate::OnWindowBoundsChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 84 · function

```
void CefWindowDelegate::OnWindowBoundsChanged(CefRefPtr<CefWindow> window,const CefRect & new_bounds)
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-1773653"></a>

## CefWindowDelegate::OnWindowFullscreenTransition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 97 · function

```
void CefWindowDelegate::OnWindowFullscreenTransition(CefRefPtr<CefWindow> window,bool is_completed)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1773654"></a>

## CefWindowDelegate::GetParentWindow

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 109 · function

```
CefRefPtr<CefWindow> CefWindowDelegate::GetParentWindow(CefRefPtr<CefWindow> window,bool * is_menu,bool * can_activate_menu)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 109–113

```
112 Возвращает nullptr
```

<a id="sym-1773655"></a>

## CefWindowDelegate::IsWindowModalDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 124 · function

```
bool CefWindowDelegate::IsWindowModalDialog(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–126

```
125 Возвращает false
```

<a id="sym-1773656"></a>

## CefWindowDelegate::GetInitialBounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 137 · function

```
CefRect CefWindowDelegate::GetInitialBounds(CefRefPtr<CefWindow> window)
```

Возвращает результат CefRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает CefRect()
```

<a id="sym-1773657"></a>

## CefWindowDelegate::GetInitialShowState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 145 · function

```
cef_show_state_t CefWindowDelegate::GetInitialShowState(CefRefPtr<CefWindow> window)
```

AST · строки 145–147

```
146 Возвращает CEF_SHOW_STATE_NORMAL
```

<a id="sym-1773658"></a>

## CefWindowDelegate::IsFrameless

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 155 · function

```
bool CefWindowDelegate::IsFrameless(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-1773659"></a>

## CefWindowDelegate::WithStandardWindowButtons

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 162 · function

```
bool CefWindowDelegate::WithStandardWindowButtons(CefRefPtr<CefWindow> window)
```

AST · строки 162–164

```
163 Возвращает !IsFrameless(window)
```

<a id="sym-1773660"></a>

## CefWindowDelegate::GetTitlebarHeight

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 174 · function

```
bool CefWindowDelegate::GetTitlebarHeight(CefRefPtr<CefWindow> window,float * titlebar_height)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–177

```
176 Возвращает false
```

<a id="sym-1773661"></a>

## CefWindowDelegate::AcceptsFirstMouse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 190 · function

```
cef_state_t CefWindowDelegate::AcceptsFirstMouse(CefRefPtr<CefWindow> window)
```

AST · строки 190–192

```
191 Возвращает STATE_DEFAULT
```

<a id="sym-1773662"></a>

## CefWindowDelegate::CanResize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 198 · function

```
bool CefWindowDelegate::CanResize(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-1773663"></a>

## CefWindowDelegate::CanMaximize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 204 · function

```
bool CefWindowDelegate::CanMaximize(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 204–204

```
204 Возвращает true
```

<a id="sym-1773664"></a>

## CefWindowDelegate::CanMinimize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 210 · function

```
bool CefWindowDelegate::CanMinimize(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–210

```
210 Возвращает true
```

<a id="sym-1773665"></a>

## CefWindowDelegate::CanClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 217 · function

```
bool CefWindowDelegate::CanClose(CefRefPtr<CefWindow> window)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-1773666"></a>

## CefWindowDelegate::OnAccelerator

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 225 · function

```
bool CefWindowDelegate::OnAccelerator(CefRefPtr<CefWindow> window,int command_id)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 225–227

```
226 Возвращает false
```

<a id="sym-1773667"></a>

## CefWindowDelegate::OnKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 235 · function

```
bool CefWindowDelegate::OnKeyEvent(CefRefPtr<CefWindow> window,const CefKeyEvent & event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–238

```
237 Возвращает false
```

<a id="sym-1773668"></a>

## CefWindowDelegate::OnThemeColorsChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 270 · function

```
void CefWindowDelegate::OnThemeColorsChanged(CefRefPtr<CefWindow> window,bool chrome_theme)
```

AST · строки 270–271

```
271 Пустое тело функции.
```

<a id="sym-1773669"></a>

## CefWindowDelegate::GetWindowRuntimeStyle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 278 · function

```
cef_runtime_style_t CefWindowDelegate::GetWindowRuntimeStyle()
```

AST · строки 278–280

```
279 Возвращает CEF_RUNTIME_STYLE_DEFAULT
```

<a id="sym-1773670"></a>

## CefWindowDelegate::GetLinuxWindowProperties

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/views/cef_window_delegate.h, строка 287 · function

```
bool CefWindowDelegate::GetLinuxWindowProperties(CefRefPtr<CefWindow> window,CefLinuxWindowProperties & properties)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–290

```
289 Возвращает false
```

<a id="sym-1773671"></a>

## CefByteReadHandler::CefByteReadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 55 · prototype

```
CefByteReadHandler::CefByteReadHandler(const unsigned char * bytes,size_t size,CefRefPtr<CefBaseRefCounted> source)
```

Комментарий исходника

```

Create a new object for reading an array of bytes. An optional |source|
reference can be kept to keep the underlying data source from being
released while the reader exists.
```

<a id="sym-1773672"></a>

## CefByteReadHandler::CefByteReadHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 59 · prototype

```
CefByteReadHandler::CefByteReadHandler(const CefByteReadHandler &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773673"></a>

## CefByteReadHandler::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 60 · prototype

```
CefByteReadHandler & CefByteReadHandler::operator =(const CefByteReadHandler &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773674"></a>

## CefByteReadHandler::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 63 · prototype

```
size_t CefByteReadHandler::Read(void * ptr,size_t size,size_t n)
```

Комментарий исходника

```
CefReadHandler methods.
```

<a id="sym-1773675"></a>

## CefByteReadHandler::Seek

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 64 · prototype

```
int CefByteReadHandler::Seek(int64_t offset,int whence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773676"></a>

## CefByteReadHandler::Tell

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 65 · prototype

```
int64_t CefByteReadHandler::Tell()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773677"></a>

## CefByteReadHandler::Eof

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 66 · prototype

```
int CefByteReadHandler::Eof()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773678"></a>

## CefByteReadHandler::MayBlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 67 · function

```
bool CefByteReadHandler::MayBlock()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1773679"></a>

## CefByteReadHandler::IMPLEMENT_REFCOUNTING

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_byte_read_handler.h, строка 77 · prototype

```
CefByteReadHandler::IMPLEMENT_REFCOUNTING(CefByteReadHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1773680"></a>

## CefCreateClosureTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_closure_task.h, строка 97 · prototype

```
CefRefPtr<CefTask> CefCreateClosureTask(base::OnceClosure closure)
```

Комментарий исходника

```

Create a CefTask that wraps a base::[Once|Repeating]Closure. Can be used in
combination with CefTaskRunner.
```

<a id="sym-1773681"></a>

## CefCreateClosureTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_closure_task.h, строка 98 · prototype

```
CefRefPtr<CefTask> CefCreateClosureTask(const base::RepeatingClosure & closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773682"></a>

## CefPostTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_closure_task.h, строка 103 · prototype

```
bool CefPostTask(CefThreadId threadId,base::OnceClosure closure)
```

Комментарий исходника

```

Post a base::[Once|Repeating]Closure for execution on the specified thread.
```

<a id="sym-1773683"></a>

## CefPostTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_closure_task.h, строка 104 · prototype

```
bool CefPostTask(CefThreadId threadId,const base::RepeatingClosure & closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773684"></a>

## CefPostDelayedTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_closure_task.h, строка 110 · prototype

```
bool CefPostDelayedTask(CefThreadId threadId,base::OnceClosure closure,int64_t delay_ms)
```

Комментарий исходника

```

Post a base::[Once|Repeating]Closure for delayed execution on the specified
thread.
```

<a id="sym-1773685"></a>

## CefPostDelayedTask

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_closure_task.h, строка 113 · prototype

```
bool CefPostDelayedTask(CefThreadId threadId,const base::RepeatingClosure & closure,int64_t delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773686"></a>

## CefDeleteOnThread::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_helpers.h, строка 84 · function

```
void CefDeleteOnThread::Destruct(const T * x)
```

AST · строки 84–92

```
85 Если (CefCurrentlyOn(thread))
86   Операция — delete x
87 Иначе
88   Вызывает CefPostTask(thread, base::BindOnce(&CefDeleteOnThread<thread>::Destruct<T>, base::Unretained(x)))
```

<a id="sym-1773687"></a>

## CefScopedArgArray::CefScopedArgArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_helpers.h, строка 139 · function

```
CefScopedArgArray::CefScopedArgArray(int argc,char * argv[])
```

AST с фрагментами · строки 139–148

```
141 Записывает в array_ значение new char
142 Вызывает values_.resize(argc)
143 Цикл — for (int i = 0; i < argc; ++i)
144   Записывает в values_[i] значение argv[i]
145   Записывает в array_[i] значение const_cast<char*>(values_[i].c_str())
147 Записывает в array_[argc] значение nullptr
```

<a id="sym-1773688"></a>

## CefScopedArgArray::CefScopedArgArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_helpers.h, строка 150 · prototype

```
CefScopedArgArray::CefScopedArgArray(const CefScopedArgArray &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773689"></a>

## CefScopedArgArray::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_helpers.h, строка 151 · prototype

```
CefScopedArgArray & CefScopedArgArray::operator =(const CefScopedArgArray &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773690"></a>

## CefScopedArgArray::~CefScopedArgArray

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_helpers.h, строка 153 · function

```
CefScopedArgArray::~CefScopedArgArray()
```

AST · строки 153–153

```
153 Операция — delete[] array_
```

<a id="sym-1773691"></a>

## CefScopedArgArray::array

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_helpers.h, строка 155 · function

```
char ** CefScopedArgArray::array() const
```

AST · строки 155–155

```
155 Возвращает array_
```

<a id="sym-1773692"></a>

## CefMessageRouterConfig::CefMessageRouterConfig

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 201 · prototype

```
CefMessageRouterConfig::CefMessageRouterConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773693"></a>

## CefBinaryBuffer::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 239 · prototype

```
const void * CefBinaryBuffer::GetData() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773694"></a>

## CefBinaryBuffer::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 246 · prototype

```
void * CefBinaryBuffer::GetData()
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773695"></a>

## CefBinaryBuffer::GetSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 251 · prototype

```
size_t CefBinaryBuffer::GetSize() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773696"></a>

## CefMessageRouterBrowserSide::Callback::Success

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 275 · prototype

```
void CefMessageRouterBrowserSide::Callback::Success(const CefString & response)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773697"></a>

## CefMessageRouterBrowserSide::Callback::Success

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 282 · prototype

```
void CefMessageRouterBrowserSide::Callback::Success(const void * data,size_t size)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773698"></a>

## CefMessageRouterBrowserSide::Callback::Failure

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 288 · prototype

```
void CefMessageRouterBrowserSide::Callback::Failure(int error_code,const CefString & error_message)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773699"></a>

## CefMessageRouterBrowserSide::Handler::OnQuery

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 309 · function

```
bool CefMessageRouterBrowserSide::Handler::OnQuery(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int64_t query_id,const CefString & request,bool persistent,CefRefPtr<Callback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 309–316

```
315 Возвращает false
```

<a id="sym-1773700"></a>

## CefMessageRouterBrowserSide::Handler::OnQuery

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 328 · function

```
bool CefMessageRouterBrowserSide::Handler::OnQuery(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int64_t query_id,CefRefPtr<const CefBinaryBuffer> request,bool persistent,CefRefPtr<Callback> callback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–335

```
334 Возвращает false
```

<a id="sym-1773701"></a>

## CefMessageRouterBrowserSide::Handler::OnQueryCanceled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 346 · function

```
void CefMessageRouterBrowserSide::Handler::OnQueryCanceled(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,int64_t query_id)
```

AST · строки 346–348

```
348 Пустое тело функции.
```

<a id="sym-1773702"></a>

## CefMessageRouterBrowserSide::Handler::~Handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 350 · prototype

```
CefMessageRouterBrowserSide::Handler::~Handler()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773703"></a>

## CefMessageRouterBrowserSide::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 356 · prototype

```
CefRefPtr<CefMessageRouterBrowserSide> CefMessageRouterBrowserSide::Create(const CefMessageRouterConfig & config)
```

Комментарий исходника

```

Create a new router with the specified configuration.
```

<a id="sym-1773704"></a>

## CefMessageRouterBrowserSide::AddHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 366 · prototype

```
bool CefMessageRouterBrowserSide::AddHandler(Handler * handler,bool first)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773705"></a>

## CefMessageRouterBrowserSide::RemoveHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 376 · prototype

```
bool CefMessageRouterBrowserSide::RemoveHandler(Handler * handler)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773706"></a>

## CefMessageRouterBrowserSide::CancelPending

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 385 · prototype

```
void CefMessageRouterBrowserSide::CancelPending(CefRefPtr<CefBrowser> browser,Handler * handler)
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773707"></a>

## CefMessageRouterBrowserSide::GetPendingCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 393 · prototype

```
int CefMessageRouterBrowserSide::GetPendingCount(CefRefPtr<CefBrowser> browser,Handler * handler)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773708"></a>

## CefMessageRouterBrowserSide::OnBeforeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 405 · prototype

```
void CefMessageRouterBrowserSide::OnBeforeClose(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773709"></a>

## CefMessageRouterBrowserSide::OnRenderProcessTerminated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 413 · prototype

```
void CefMessageRouterBrowserSide::OnRenderProcessTerminated(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773710"></a>

## CefMessageRouterBrowserSide::OnBeforeBrowse

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 422 · prototype

```
void CefMessageRouterBrowserSide::OnBeforeBrowse(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773711"></a>

## CefMessageRouterBrowserSide::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 429 · prototype

```
bool CefMessageRouterBrowserSide::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773712"></a>

## CefMessageRouterBrowserSide::~CefMessageRouterBrowserSide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 438 · prototype

```
CefMessageRouterBrowserSide::~CefMessageRouterBrowserSide()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773713"></a>

## CefMessageRouterRendererSide::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 451 · prototype

```
CefRefPtr<CefMessageRouterRendererSide> CefMessageRouterRendererSide::Create(const CefMessageRouterConfig & config)
```

Комментарий исходника

```

Create a new router with the specified configuration.
```

<a id="sym-1773714"></a>

## CefMessageRouterRendererSide::GetPendingCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 458 · prototype

```
int CefMessageRouterRendererSide::GetPendingCount(CefRefPtr<CefBrowser> browser,CefRefPtr<CefV8Context> context)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773715"></a>

## CefMessageRouterRendererSide::OnContextCreated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 468 · prototype

```
void CefMessageRouterRendererSide::OnContextCreated(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context)
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773716"></a>

## CefMessageRouterRendererSide::OnContextReleased

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 477 · prototype

```
void CefMessageRouterRendererSide::OnContextReleased(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefV8Context> context)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773717"></a>

## CefMessageRouterRendererSide::OnProcessMessageReceived

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 485 · prototype

```
bool CefMessageRouterRendererSide::OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefProcessId source_process,CefRefPtr<CefProcessMessage> message)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773718"></a>

## CefMessageRouterRendererSide::~CefMessageRouterRendererSide

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_message_router.h, строка 494 · prototype

```
CefMessageRouterRendererSide::~CefMessageRouterRendererSide()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773719"></a>

## CefResourceManager::Request::Request

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 104 · prototype

```
CefResourceManager::Request::Request(const Request &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773720"></a>

## CefResourceManager::Request::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 105 · prototype

```
Request & CefResourceManager::Request::operator =(const Request &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773721"></a>

## CefResourceManager::Request::url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 112 · function

```
std::string CefResourceManager::Request::url() const
```

AST · строки 112–112

```
112 Возвращает params_.url_
```

<a id="sym-1773722"></a>

## CefResourceManager::Request::browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 117 · function

```
CefRefPtr<CefBrowser> CefResourceManager::Request::browser() const
```

AST · строки 117–117

```
117 Возвращает params_.browser_
```

<a id="sym-1773723"></a>

## CefResourceManager::Request::frame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 122 · function

```
CefRefPtr<CefFrame> CefResourceManager::Request::frame() const
```

AST · строки 122–122

```
122 Возвращает params_.frame_
```

<a id="sym-1773724"></a>

## CefResourceManager::Request::request

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 127 · function

```
CefRefPtr<CefRequest> CefResourceManager::Request::request() const
```

AST · строки 127–127

```
127 Возвращает params_.request_
```

<a id="sym-1773725"></a>

## CefResourceManager::Request::url_filter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 132 · function

```
const CefResourceManager::UrlFilter & CefResourceManager::Request::url_filter() const
```

Границы Ctags · строки 132–134

```
133 Возвращает params_.url_filter_
```

<a id="sym-1773726"></a>

## CefResourceManager::Request::mime_type_resolver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 139 · function

```
const CefResourceManager::MimeTypeResolver & CefResourceManager::Request::mime_type_resolver() const
```

Границы Ctags · строки 139–141

```
140 Возвращает params_.mime_type_resolver_
```

<a id="sym-1773727"></a>

## CefResourceManager::Request::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 151 · prototype

```
void CefResourceManager::Request::Continue(CefRefPtr<CefResourceHandler> handler)
```

Комментарий исходника

```

Continue handling the request. If |handler| is non-NULL then no
additional providers will be called and the |handler| value will be
returned via CefResourceManager::GetResourceHandler. If |handler| is
NULL then the next provider in order, if any, will be called. If there
are no additional providers then NULL will be returned via
CefResourceManager:: GetResourceHandler.
```

<a id="sym-1773728"></a>

## CefResourceManager::Request::Stop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 157 · prototype

```
void CefResourceManager::Request::Stop()
```

Комментарий исходника

```

Stop handling the request. No additional providers will be called and
NULL will be returned via CefResourceManager::GetResourceHandler.
```

<a id="sym-1773729"></a>

## CefResourceManager::Request::Request

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 167 · prototype

```
CefResourceManager::Request::Request(std::unique_ptr<RequestState> state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773730"></a>

## CefResourceManager::Request::SendRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 169 · prototype

```
std::unique_ptr<RequestState> CefResourceManager::Request::SendRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773731"></a>

## CefResourceManager::Request::HasState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 170 · prototype

```
bool CefResourceManager::Request::HasState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773732"></a>

## CefResourceManager::Request::ContinueOnIOThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 172 · prototype

```
void CefResourceManager::Request::ContinueOnIOThread(std::unique_ptr<RequestState> state,CefRefPtr<CefResourceHandler> handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773733"></a>

## CefResourceManager::Request::StopOnIOThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 174 · prototype

```
void CefResourceManager::Request::StopOnIOThread(std::unique_ptr<RequestState> state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773734"></a>

## CefResourceManager::Provider::OnRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 200 · prototype

```
bool CefResourceManager::Provider::OnRequest(scoped_refptr<Request> request)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773735"></a>

## CefResourceManager::Provider::OnRequestCanceled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 207 · function

```
void CefResourceManager::Provider::OnRequestCanceled(scoped_refptr<Request> request)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1773736"></a>

## CefResourceManager::Provider::~Provider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 209 · prototype

```
CefResourceManager::Provider::~Provider()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773737"></a>

## CefResourceManager::CefResourceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 212 · prototype

```
CefResourceManager::CefResourceManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773738"></a>

## CefResourceManager::CefResourceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 214 · prototype

```
CefResourceManager::CefResourceManager(const CefResourceManager &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773739"></a>

## CefResourceManager::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 215 · prototype

```
CefResourceManager & CefResourceManager::operator =(const CefResourceManager &)
```

Явное объявление · строки 215–215

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773740"></a>

## CefResourceManager::AddContentProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 223 · prototype

```
void CefResourceManager::AddContentProvider(const std::string & url,const std::string & content,const std::string & mime_type,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider that maps requests for |url| to |content|. |url| should be
fully qualified but not include a query or fragment component. If
|mime_type| is empty the MimeTypeResolver will be used. See comments on
AddProvider for usage of the |order| and |identifier| parameters.
```

<a id="sym-1773741"></a>

## CefResourceManager::AddDirectoryProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 236 · prototype

```
void CefResourceManager::AddDirectoryProvider(const std::string & url_path,const std::string & directory_path,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider that maps requests that start with |url_path| to files
under |directory_path|. |url_path| should include an origin and optional
path component only. Files will be loaded when a matching URL is
requested. See comments on AddProvider for usage of the |order| and
|identifier| parameters.
```

<a id="sym-1773742"></a>

## CefResourceManager::AddArchiveProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 248 · prototype

```
void CefResourceManager::AddArchiveProvider(const std::string & url_path,const std::string & archive_path,const std::string & password,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider that maps requests that start with |url_path| to files
stored in the archive file at |archive_path|. |url_path| should include an
origin and optional path component only. The archive file will be loaded
when a matching URL is requested for the first time. See comments on
AddProvider for usage of the |order| and |identifier| parameters.
```

<a id="sym-1773743"></a>

## CefResourceManager::AddProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 261 · prototype

```
void CefResourceManager::AddProvider(Provider * provider,int order,const std::string & identifier)
```

Комментарий исходника

```

Add a provider. This object takes ownership of |provider|. Providers will
be called in ascending order based on the |order| value. Multiple
providers sharing the same |order| value will be called in the order that
they were added. The |identifier| value, which does not need to be unique,
can be used to remove the provider at a later time.
```

<a id="sym-1773744"></a>

## CefResourceManager::RemoveProviders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 271 · prototype

```
void CefResourceManager::RemoveProviders(const std::string & identifier)
```

Комментарий исходника

```

Remove all providers with the specified |identifier| value. If any removed
providers have pending requests the Provider::OnRequestCancel method will
be called. The removed providers may be deleted immediately or at a later
time.
```

<a id="sym-1773745"></a>

## CefResourceManager::RemoveAllProviders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 278 · prototype

```
void CefResourceManager::RemoveAllProviders()
```

Комментарий исходника

```

Remove all providers. If any removed providers have pending requests the
Provider::OnRequestCancel method will be called. The removed providers may
be deleted immediately or at a later time.
```

<a id="sym-1773746"></a>

## CefResourceManager::SetUrlFilter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 284 · prototype

```
void CefResourceManager::SetUrlFilter(const UrlFilter & filter)
```

Комментарий исходника

```

Set the url filter. If not set the default no-op filter will be used.
Changes to this value will not affect currently pending requests.
```

<a id="sym-1773747"></a>

## CefResourceManager::SetMimeTypeResolver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 290 · prototype

```
void CefResourceManager::SetMimeTypeResolver(const MimeTypeResolver & resolver)
```

Комментарий исходника

```

Set the mime type resolver. If not set the default resolver will be used.
Changes to this value will not affect currently pending requests.
```

<a id="sym-1773748"></a>

## CefResourceManager::OnBeforeResourceLoad

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 299 · prototype

```
cef_return_value_t CefResourceManager::OnBeforeResourceLoad(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefCallback> callback)
```

Комментарий исходника

```

Called from CefRequestHandler::OnBeforeResourceLoad on the browser process
IO thread.
```

<a id="sym-1773749"></a>

## CefResourceManager::GetResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 308 · prototype

```
CefRefPtr<CefResourceHandler> CefResourceManager::GetResourceHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request)
```

Комментарий исходника

```

Called from CefRequestHandler::GetResourceHandler on the browser process
IO thread.
```

<a id="sym-1773750"></a>

## CefResourceManager::~CefResourceManager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 319 · prototype

```
CefResourceManager::~CefResourceManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773751"></a>

## CefResourceManager::RequestState::~RequestState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 328 · prototype

```
CefResourceManager::RequestState::~RequestState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773752"></a>

## CefResourceManager::SendRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 349 · prototype

```
bool CefResourceManager::SendRequest(std::unique_ptr<RequestState> state)
```

Комментарий исходника

```
Methods that manage request state between requests. Called on the browser
process IO thread.
```

<a id="sym-1773753"></a>

## CefResourceManager::ContinueRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 350 · prototype

```
void CefResourceManager::ContinueRequest(std::unique_ptr<RequestState> state,CefRefPtr<CefResourceHandler> handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773754"></a>

## CefResourceManager::StopRequest

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 352 · prototype

```
void CefResourceManager::StopRequest(std::unique_ptr<RequestState> state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773755"></a>

## CefResourceManager::IncrementProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 353 · prototype

```
bool CefResourceManager::IncrementProvider(RequestState * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773756"></a>

## CefResourceManager::DetachRequestFromProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 354 · prototype

```
void CefResourceManager::DetachRequestFromProvider(RequestState * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773757"></a>

## CefResourceManager::GetNextValidProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 355 · prototype

```
void CefResourceManager::GetNextValidProvider(ProviderEntryList::iterator & iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773758"></a>

## CefResourceManager::DeleteProvider

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_resource_manager.h, строка 356 · prototype

```
void CefResourceManager::DeleteProvider(ProviderEntryList::iterator & iterator,bool stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773759"></a>

## CefScopedTempDir::CefScopedTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 60 · prototype

```
CefScopedTempDir::CefScopedTempDir()
```

Комментарий исходника

```

No directory is owned/created initially.
```

<a id="sym-1773760"></a>

## CefScopedTempDir::CefScopedTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 62 · prototype

```
CefScopedTempDir::CefScopedTempDir(const CefScopedTempDir &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773761"></a>

## CefScopedTempDir::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 63 · prototype

```
CefScopedTempDir & CefScopedTempDir::operator =(const CefScopedTempDir &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773762"></a>

## CefScopedTempDir::~CefScopedTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 68 · prototype

```
CefScopedTempDir::~CefScopedTempDir()
```

Комментарий исходника

```

Recursively delete path.
```

<a id="sym-1773763"></a>

## CefScopedTempDir::CreateUniqueTempDir

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 74 · prototype

```
bool CefScopedTempDir::CreateUniqueTempDir()
```

Комментарий исходника

```

Creates a unique directory in TempPath, and takes ownership of it.
See file_util::CreateNewTemporaryDirectory.
```

<a id="sym-1773764"></a>

## CefScopedTempDir::CreateUniqueTempDirUnderPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 79 · prototype

```
bool CefScopedTempDir::CreateUniqueTempDirUnderPath(const CefString & path)
```

Комментарий исходника

```

Creates a unique directory under a given path, and takes ownership of it.
```

<a id="sym-1773765"></a>

## CefScopedTempDir::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 85 · prototype

```
bool CefScopedTempDir::Set(const CefString & path)
```

Комментарий исходника

```

Takes ownership of directory at |path|, creating it if necessary.
Don't call multiple times unless Take() has been called first.
```

<a id="sym-1773766"></a>

## CefScopedTempDir::Delete

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 90 · prototype

```
bool CefScopedTempDir::Delete()
```

Комментарий исходника

```

Deletes the temporary directory wrapped by this object.
```

<a id="sym-1773767"></a>

## CefScopedTempDir::Take

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 96 · prototype

```
CefString CefScopedTempDir::Take()
```

Комментарий исходника

```

Caller takes ownership of the temporary directory so it won't be destroyed
when this object goes out of scope.
```

<a id="sym-1773768"></a>

## CefScopedTempDir::GetPath

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 102 · prototype

```
const CefString & CefScopedTempDir::GetPath() const
```

Комментарий исходника

```

Returns the path to the created directory. Call one of the
CreateUniqueTempDir* methods before getting the path.
```

<a id="sym-1773769"></a>

## CefScopedTempDir::IsEmpty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 107 · prototype

```
bool CefScopedTempDir::IsEmpty() const
```

Комментарий исходника

```

Returns true if path_ is empty.
```

<a id="sym-1773770"></a>

## CefScopedTempDir::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_scoped_temp_dir.h, строка 112 · prototype

```
bool CefScopedTempDir::IsValid() const
```

Комментарий исходника

```

Returns true if path_ is non-empty and exists.
```

<a id="sym-1773771"></a>

## CefStreamResourceHandler::CefStreamResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 52 · prototype

```
CefStreamResourceHandler::CefStreamResourceHandler(const CefString & mime_type,CefRefPtr<CefStreamReader> stream)
```

Комментарий исходника

```

Create a new object with default response values.
```

<a id="sym-1773772"></a>

## CefStreamResourceHandler::CefStreamResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 57 · prototype

```
CefStreamResourceHandler::CefStreamResourceHandler(int status_code,const CefString & status_text,const CefString & mime_type,CefResponse::HeaderMap header_map,CefRefPtr<CefStreamReader> stream)
```

Комментарий исходника

```

Create a new object with explicit response values.
```

<a id="sym-1773773"></a>

## CefStreamResourceHandler::CefStreamResourceHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 63 · prototype

```
CefStreamResourceHandler::CefStreamResourceHandler(const CefStreamResourceHandler &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773774"></a>

## CefStreamResourceHandler::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 64 · prototype

```
CefStreamResourceHandler & CefStreamResourceHandler::operator =(const CefStreamResourceHandler &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773775"></a>

## CefStreamResourceHandler::Open

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 67 · prototype

```
bool CefStreamResourceHandler::Open(CefRefPtr<CefRequest> request,bool & handle_request,CefRefPtr<CefCallback> callback)
```

Комментарий исходника

```
CefResourceHandler methods.
```

<a id="sym-1773776"></a>

## CefStreamResourceHandler::GetResponseHeaders

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 70 · prototype

```
void CefStreamResourceHandler::GetResponseHeaders(CefRefPtr<CefResponse> response,int64_t & response_length,CefString & redirectUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773777"></a>

## CefStreamResourceHandler::Read

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 73 · prototype

```
bool CefStreamResourceHandler::Read(void * data_out,int bytes_to_read,int & bytes_read,CefRefPtr<CefResourceReadCallback> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773778"></a>

## CefStreamResourceHandler::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 77 · prototype

```
void CefStreamResourceHandler::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773779"></a>

## CefStreamResourceHandler::IMPLEMENT_REFCOUNTING

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_stream_resource_handler.h, строка 86 · prototype

```
CefStreamResourceHandler::IMPLEMENT_REFCOUNTING(CefStreamResourceHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1773780"></a>

## CefXmlObject::CefXmlObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 80 · prototype

```
CefXmlObject::CefXmlObject(const CefString & name)
```

Комментарий исходника

```

Create a new object with the specified name. An object name must always be
at least one character long.
```

<a id="sym-1773781"></a>

## CefXmlObject::CefXmlObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 82 · prototype

```
CefXmlObject::CefXmlObject(const CefXmlObject &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773782"></a>

## CefXmlObject::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 83 · prototype

```
CefXmlObject & CefXmlObject::operator =(const CefXmlObject &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773783"></a>

## CefXmlObject::Load

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 89 · prototype

```
bool CefXmlObject::Load(CefRefPtr<CefStreamReader> stream,CefXmlReader::EncodingType encodingType,const CefString & URI,CefString * loadError)
```

Комментарий исходника

```

Load the contents of the specified XML stream into this object.  The
existing children and attributes, if any, will first be cleared.
```

<a id="sym-1773784"></a>

## CefXmlObject::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 99 · prototype

```
void CefXmlObject::Set(CefRefPtr<CefXmlObject> object)
```

Комментарий исходника

```

Set the name, children and attributes of this object to a duplicate of the
specified object's contents. The existing children and attributes, if any,
will first be cleared.
```

<a id="sym-1773785"></a>

## CefXmlObject::Append

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 107 · prototype

```
void CefXmlObject::Append(CefRefPtr<CefXmlObject> object,bool overwriteAttributes)
```

Комментарий исходника

```

Append a duplicate of the children and attributes of the specified object
to this object. If |overwriteAttributes| is true then any attributes in
this object that also exist in the specified object will be overwritten
with the new values. The name of this object is not changed.
```

<a id="sym-1773786"></a>

## CefXmlObject::Duplicate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 113 · prototype

```
CefRefPtr<CefXmlObject> CefXmlObject::Duplicate()
```

Комментарий исходника

```

Return a new object with the same name, children and attributes as this
object. The parent of the new object will be NULL.
```

<a id="sym-1773787"></a>

## CefXmlObject::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 119 · prototype

```
void CefXmlObject::Clear()
```

Комментарий исходника

```

Clears this object's children and attributes. The name and parenting of
this object are not changed.
```

<a id="sym-1773788"></a>

## CefXmlObject::GetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 125 · prototype

```
CefString CefXmlObject::GetName()
```

Комментарий исходника

```

Access the object's name. An object name must always be at least one
character long.
```

<a id="sym-1773789"></a>

## CefXmlObject::SetName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 126 · prototype

```
bool CefXmlObject::SetName(const CefString & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773790"></a>

## CefXmlObject::HasParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 132 · prototype

```
bool CefXmlObject::HasParent()
```

Комментарий исходника

```

Access the object's parent. The parent can be NULL if this object has not
been added as the child on another object.
```

<a id="sym-1773791"></a>

## CefXmlObject::GetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 133 · prototype

```
CefRefPtr<CefXmlObject> CefXmlObject::GetParent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773792"></a>

## CefXmlObject::HasValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 139 · prototype

```
bool CefXmlObject::HasValue()
```

Комментарий исходника

```

Access the object's value. An object cannot have a value if it also has
children. Attempting to set the value while children exist will fail.
```

<a id="sym-1773793"></a>

## CefXmlObject::GetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 140 · prototype

```
CefString CefXmlObject::GetValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773794"></a>

## CefXmlObject::SetValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 141 · prototype

```
bool CefXmlObject::SetValue(const CefString & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773795"></a>

## CefXmlObject::HasAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 146 · prototype

```
bool CefXmlObject::HasAttributes()
```

Комментарий исходника

```

Access the object's attributes. Attributes must have unique names.
```

<a id="sym-1773796"></a>

## CefXmlObject::GetAttributeCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 147 · prototype

```
size_t CefXmlObject::GetAttributeCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773797"></a>

## CefXmlObject::HasAttribute

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 148 · prototype

```
bool CefXmlObject::HasAttribute(const CefString & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773798"></a>

## CefXmlObject::GetAttributeValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 149 · prototype

```
CefString CefXmlObject::GetAttributeValue(const CefString & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773799"></a>

## CefXmlObject::SetAttributeValue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 150 · prototype

```
bool CefXmlObject::SetAttributeValue(const CefString & name,const CefString & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773800"></a>

## CefXmlObject::GetAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 151 · prototype

```
size_t CefXmlObject::GetAttributes(AttributeMap & attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773801"></a>

## CefXmlObject::ClearAttributes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 152 · prototype

```
void CefXmlObject::ClearAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773802"></a>

## CefXmlObject::HasChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 161 · prototype

```
bool CefXmlObject::HasChildren()
```

Комментарий исходника

```

Access the object's children. Each object can only have one parent so
attempting to add an object that already has a parent will fail. Removing
a child will set the child's parent to NULL. Adding a child will set the
child's parent to this object. This object's value, if any, will be
cleared if a child is added.
```

<a id="sym-1773803"></a>

## CefXmlObject::GetChildCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 162 · prototype

```
size_t CefXmlObject::GetChildCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773804"></a>

## CefXmlObject::HasChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 163 · prototype

```
bool CefXmlObject::HasChild(CefRefPtr<CefXmlObject> child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773805"></a>

## CefXmlObject::AddChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 164 · prototype

```
bool CefXmlObject::AddChild(CefRefPtr<CefXmlObject> child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773806"></a>

## CefXmlObject::RemoveChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 165 · prototype

```
bool CefXmlObject::RemoveChild(CefRefPtr<CefXmlObject> child)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773807"></a>

## CefXmlObject::GetChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 166 · prototype

```
size_t CefXmlObject::GetChildren(ObjectVector & children)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773808"></a>

## CefXmlObject::ClearChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 167 · prototype

```
void CefXmlObject::ClearChildren()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773809"></a>

## CefXmlObject::FindChild

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 172 · prototype

```
CefRefPtr<CefXmlObject> CefXmlObject::FindChild(const CefString & name)
```

Комментарий исходника

```

Find the first child with the specified name.
```

<a id="sym-1773810"></a>

## CefXmlObject::FindChildren

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 177 · prototype

```
size_t CefXmlObject::FindChildren(const CefString & name,ObjectVector & children)
```

Комментарий исходника

```

Find all children with the specified name.
```

<a id="sym-1773811"></a>

## CefXmlObject::~CefXmlObject

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 182 · prototype

```
CefXmlObject::~CefXmlObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773812"></a>

## CefXmlObject::SetParent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_xml_object.h, строка 184 · prototype

```
void CefXmlObject::SetParent(CefXmlObject * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773813"></a>

## CefZipArchive::File::GetData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 69 · prototype

```
const unsigned char * CefZipArchive::File::GetData() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773814"></a>

## CefZipArchive::File::GetDataSize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 74 · prototype

```
size_t CefZipArchive::File::GetDataSize() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773815"></a>

## CefZipArchive::File::GetStreamReader

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 79 · prototype

```
CefRefPtr<CefStreamReader> CefZipArchive::File::GetStreamReader() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1773816"></a>

## CefZipArchive::CefZipArchive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 87 · prototype

```
CefZipArchive::CefZipArchive()
```

Комментарий исходника

```

Create a new object.
```

<a id="sym-1773817"></a>

## CefZipArchive::CefZipArchive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 89 · prototype

```
CefZipArchive::CefZipArchive(const CefZipArchive &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773818"></a>

## CefZipArchive::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 90 · prototype

```
CefZipArchive & CefZipArchive::operator =(const CefZipArchive &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773819"></a>

## CefZipArchive::Load

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 99 · prototype

```
size_t CefZipArchive::Load(CefRefPtr<CefStreamReader> stream,const CefString & password,bool overwriteExisting)
```

Комментарий исходника

```

Load the contents of the specified zip archive stream into this object.
If the zip archive requires a password then provide it via |password|.
If |overwriteExisting| is true then any files in this object that also
exist in the specified archive will be replaced with the new files.
Returns the number of files successfully loaded.
```

<a id="sym-1773820"></a>

## CefZipArchive::Clear

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 106 · prototype

```
void CefZipArchive::Clear()
```

Комментарий исходника

```

Clears the contents of this object.
```

<a id="sym-1773821"></a>

## CefZipArchive::GetFileCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 111 · prototype

```
size_t CefZipArchive::GetFileCount() const
```

Комментарий исходника

```

Returns the number of files in the archive.
```

<a id="sym-1773822"></a>

## CefZipArchive::HasFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 116 · prototype

```
bool CefZipArchive::HasFile(const CefString & fileName) const
```

Комментарий исходника

```

Returns true if the specified file exists and has contents.
```

<a id="sym-1773823"></a>

## CefZipArchive::GetFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 121 · prototype

```
CefRefPtr<File> CefZipArchive::GetFile(const CefString & fileName) const
```

Комментарий исходника

```

Returns the specified file.
```

<a id="sym-1773824"></a>

## CefZipArchive::RemoveFile

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 126 · prototype

```
bool CefZipArchive::RemoveFile(const CefString & fileName)
```

Комментарий исходника

```

Removes the specified file.
```

<a id="sym-1773825"></a>

## CefZipArchive::GetFiles

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 131 · prototype

```
size_t CefZipArchive::GetFiles(FileMap & map) const
```

Комментарий исходника

```

Returns the map of all files.
```

<a id="sym-1773826"></a>

## CefZipArchive::~CefZipArchive

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/wrapper/cef_zip_archive.h, строка 136 · prototype

```
CefZipArchive::~CefZipArchive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773827"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 59 · prototype

```
base::AtomicFlag::AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773828"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 61 · prototype

```
base::AtomicFlag::AtomicFlag(const AtomicFlag &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773829"></a>

## base::AtomicFlag::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 62 · prototype

```
AtomicFlag & base::AtomicFlag::operator =(const AtomicFlag &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773830"></a>

## base::AtomicFlag::~AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 64 · prototype

```
base::AtomicFlag::~AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773831"></a>

## base::AtomicFlag::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 69 · prototype

```
void base::AtomicFlag::Set()
```

Комментарий исходника

```

Set the flag. Must always be called from the same thread.
```

<a id="sym-1773832"></a>

## base::AtomicFlag::IsSet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 77 · function

```
bool base::AtomicFlag::IsSet() const
```

AST · строки 77–80

```
79 Возвращает flag_.load(std::memory_order_acquire) != 0
```

<a id="sym-1773833"></a>

## base::AtomicFlag::UnsafeResetForTesting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_flag.h, строка 86 · prototype

```
void base::AtomicFlag::UnsafeResetForTesting()
```

Комментарий исходника

```

Resets the flag. Be careful when using this: callers might not expect
IsSet() to return false after returning true once.
```

<a id="sym-1773834"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 57 · function

```
base::AtomicRefCount::AtomicRefCount()
```

AST · строки 57–57

```
57 Инициализирует — : ref_count_(0)
57 Пустое тело функции.
```

<a id="sym-1773835"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 58 · function

```
base::AtomicRefCount::AtomicRefCount(int initial_value)
```

AST · строки 58–59

```
59 Инициализирует — : ref_count_(initial_value)
59 Пустое тело функции.
```

<a id="sym-1773836"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 65 · function

```
int base::AtomicRefCount::Increment()
```

Возвращает результат Increment с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Increment(1)
```

<a id="sym-1773837"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 71 · function

```
int base::AtomicRefCount::Increment(int increment)
```

Возвращает результат ref_count_.fetch_add с аргументами increment, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает ref_count_.fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1773838"></a>

## base::AtomicRefCount::Decrement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 80 · function

```
bool base::AtomicRefCount::Decrement()
```

AST · строки 80–86

```
85 Возвращает ref_count_.fetch_sub(1, std::memory_order_acq_rel) != 1
```

<a id="sym-1773839"></a>

## base::AtomicRefCount::IsOne

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 96 · function

```
bool base::AtomicRefCount::IsOne() const
```

AST · строки 96–96

```
96 Возвращает ref_count_.load(std::memory_order_acquire) == 1
```

<a id="sym-1773840"></a>

## base::AtomicRefCount::IsZero

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 103 · function

```
bool base::AtomicRefCount::IsZero() const
```

AST · строки 103–105

```
104 Возвращает ref_count_.load(std::memory_order_acquire) == 0
```

<a id="sym-1773841"></a>

## base::AtomicRefCount::SubtleRefCountForDebug

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_atomic_ref_count.h, строка 111 · function

```
int base::AtomicRefCount::SubtleRefCountForDebug() const
```

Возвращает результат ref_count_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает ref_count_.load(std::memory_order_relaxed)
```

<a id="sym-1773842"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_auto_reset.h, строка 60 · function

```
base::AutoReset::AutoReset(T * scoped_variable,U && new_value)
```

AST · строки 60–63

```
61 Инициализирует — : scoped_variable_(scoped_variable), original_value_( std::exchange(*scoped_variable_, std::forward<U>(new_value)))
63 Пустое тело функции.
```

<a id="sym-1773843"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_auto_reset.h, строка 65 · function

```
base::AutoReset::AutoReset(AutoReset && other)
```

AST · строки 65–67

```
66 Инициализирует — : scoped_variable_(std::exchange(other.scoped_variable_, nullptr)), original_value_(std::move(other.original_value_))
67 Пустое тело функции.
```

<a id="sym-1773844"></a>

## base::AutoReset::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_auto_reset.h, строка 69 · function

```
AutoReset & base::AutoReset::operator =(AutoReset && rhs)
```

Границы Ctags · строки 69–73

```
70 Записывает в scoped_variable_ значение std::exchange(rhs.scoped_variable_, nullptr)
71 Записывает в original_value_ значение std::move(rhs.original_value_)
72 Возвращает *this
```

<a id="sym-1773845"></a>

## base::AutoReset::~AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_auto_reset.h, строка 75 · function

```
base::AutoReset::~AutoReset()
```

AST · строки 75–79

```
76 Если (scoped_variable_)
77   Записывает в *scoped_variable_ значение std::move(original_value_)
```

<a id="sym-1773846"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 100 · function

```
OnceCallback<cef_internal::MakeUnboundRunType<Functor,Args...>> base::BindOnce(Functor && functor,Args &&...args)
```

AST · строки 100–113

```
101 Операция — static_assert(!cef_internal::IsOnceCallback<std::decay_t<Functor>>() || (std::is_rvalue_reference<Functor&&>() && !std::is_const<std::remove_reference_t<Functor>>()), "BindOnce requires non-const rvalue for OnceCallback binding." " I.e.: base::BindOnce(std::move(callback)).");
106 Операция — static_assert( std::conjunction<cef_internal::AssertBindArgIsNotBasePassed< std::decay_t<Args>>...>::value, "Use std::move() instead of base::Passed() with base::BindOnce()");
111 Возвращает cef_internal::BindImpl<OnceCallback>(std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1773847"></a>

## base::BindRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 120 · function

```
RepeatingCallback<cef_internal::MakeUnboundRunType<Functor,Args...>> base::BindRepeating(Functor && functor,Args &&...args)
```

AST · строки 120–127

```
121 Операция — static_assert( !cef_internal::IsOnceCallback<std::decay_t<Functor>>(), "BindRepeating cannot bind OnceCallback. Use BindOnce with std::move().");
125 Возвращает cef_internal::BindImpl<RepeatingCallback>( std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1773848"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 135 · function

```
OnceCallback<Signature> base::BindOnce(OnceCallback<Signature> callback)
```

AST · строки 135–138

```
136 Вызывает CHECK(callback)
137 Возвращает callback
```

<a id="sym-1773849"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 141 · function

```
OnceCallback<Signature> base::BindOnce(RepeatingCallback<Signature> callback)
```

AST · строки 141–144

```
142 Вызывает CHECK(callback)
143 Возвращает callback
```

<a id="sym-1773850"></a>

## base::BindRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 147 · function

```
RepeatingCallback<Signature> base::BindRepeating(RepeatingCallback<Signature> callback)
```

AST · строки 147–151

```
149 Вызывает CHECK(callback)
150 Возвращает callback
```

<a id="sym-1773851"></a>

## base::Unretained

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 176 · function

```
cef_internal::UnretainedWrapper<T> base::Unretained(T * o)
```

AST · строки 176–178

```
177 Возвращает cef_internal::UnretainedWrapper<T>(o)
```

<a id="sym-1773852"></a>

## base::RetainedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 202 · function

```
cef_internal::RetainedRefWrapper<T> base::RetainedRef(T * o)
```

AST · строки 202–204

```
203 Возвращает cef_internal::RetainedRefWrapper<T>(o)
```

<a id="sym-1773853"></a>

## base::RetainedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 206 · function

```
cef_internal::RetainedRefWrapper<T> base::RetainedRef(scoped_refptr<T> o)
```

AST · строки 206–208

```
207 Возвращает cef_internal::RetainedRefWrapper<T>(std::move(o))
```

<a id="sym-1773854"></a>

## base::Owned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 235 · function

```
cef_internal::OwnedWrapper<T> base::Owned(T * o)
```

AST · строки 235–237

```
236 Возвращает cef_internal::OwnedWrapper<T>(o)
```

<a id="sym-1773855"></a>

## base::Owned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 240 · function

```
cef_internal::OwnedWrapper<T,Deleter> base::Owned(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 240–243

```
242 Возвращает cef_internal::OwnedWrapper<T, Deleter>(std::move(ptr))
```

<a id="sym-1773856"></a>

## base::OwnedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 278 · function

```
cef_internal::OwnedRefWrapper<std::decay_t<T>> base::OwnedRef(T && t)
```

AST · строки 278–280

```
279 Возвращает cef_internal::OwnedRefWrapper<std::decay_t<T>>(std::forward<T>(t))
```

<a id="sym-1773857"></a>

## base::Passed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 330 · function

```
cef_internal::PassedWrapper<T> base::Passed(T && scoper)
```

AST · строки 330–332

```
331 Возвращает cef_internal::PassedWrapper<T>(std::move(scoper))
```

<a id="sym-1773858"></a>

## base::Passed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 334 · function

```
cef_internal::PassedWrapper<T> base::Passed(T * scoper)
```

AST · строки 334–336

```
335 Возвращает cef_internal::PassedWrapper<T>(std::move(*scoper))
```

<a id="sym-1773859"></a>

## base::IgnoreResult

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_bind.h, строка 358 · function

```
cef_internal::IgnoreResultHelper<T> base::IgnoreResult(T data)
```

AST · строки 358–360

```
359 Возвращает cef_internal::IgnoreResultHelper<T>(std::move(data))
```

<a id="sym-1773860"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 93 · prototype

```
base::OnceCallback::OnceCallback()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773861"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 94 · prototype

```
base::OnceCallback::OnceCallback(std::nullptr_t)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773862"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 96 · function

```
base::OnceCallback::OnceCallback(cef_internal::BindStateBase * bind_state)
```

AST · строки 96–97

```
97 Инициализирует — : cef_internal::CallbackBase(bind_state)
97 Пустое тело функции.
```

<a id="sym-1773863"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 99 · prototype

```
base::OnceCallback::OnceCallback(const OnceCallback &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773864"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 100 · prototype

```
OnceCallback & base::OnceCallback::operator =(const OnceCallback &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773865"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 102 · prototype

```
base::OnceCallback::OnceCallback(OnceCallback &&)
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773866"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 103 · prototype

```
OnceCallback & base::OnceCallback::operator =(OnceCallback &&)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1773867"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 105 · function

```
base::OnceCallback::OnceCallback(RepeatingCallback<RunType> other)
```

AST · строки 105–106

```
106 Инициализирует — : cef_internal::CallbackBase(std::move(other))
106 Пустое тело функции.
```

<a id="sym-1773868"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 108 · function

```
OnceCallback & base::OnceCallback::operator =(RepeatingCallback<RunType> other)
```

Границы Ctags · строки 108–111

```
109 Записывает в static_cast<cef_internal::CallbackBase&>(*this) значение std::move(other)
110 Возвращает *this
```

<a id="sym-1773869"></a>

## base::OnceCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 113 · function

```
R base::OnceCallback::Run(Args...args) const
```

AST · строки 113–118

```
114 Операция — static_assert(!sizeof(*this), "OnceCallback::Run() may only be invoked on a non-const " "rvalue, i.e. std::move(callback).Run().");
117 Вызывает NOTREACHED()
```

<a id="sym-1773870"></a>

## base::OnceCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 120 · function

```
R base::OnceCallback::Run(Args...args)
```

AST · строки 120–129

```
125 Объявляет — OnceCallback cb = std::move(*this);
126 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
128 Возвращает f(cb.bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1773871"></a>

## base::OnceCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 142 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(OnceCallback<ThenR (ThenArgs...)> then)
```

AST · строки 142–148

```
143 Вызывает CHECK(then)
144 Возвращает BindOnce( cef_internal::ThenHelper< OnceCallback, OnceCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1773872"></a>

## base::OnceCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 154 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 154–162

```
156 Вызывает CHECK(then)
157 Возвращает BindOnce( cef_internal::ThenHelper< OnceCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1773873"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 174 · prototype

```
base::RepeatingCallback::RepeatingCallback()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773874"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 175 · prototype

```
base::RepeatingCallback::RepeatingCallback(std::nullptr_t)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773875"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 177 · function

```
base::RepeatingCallback::RepeatingCallback(cef_internal::BindStateBase * bind_state)
```

AST · строки 177–178

```
178 Инициализирует — : cef_internal::CallbackBaseCopyable(bind_state)
178 Пустое тело функции.
```

<a id="sym-1773876"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 181 · prototype

```
base::RepeatingCallback::RepeatingCallback(const RepeatingCallback &)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773877"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 182 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(const RepeatingCallback &)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1773878"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 183 · prototype

```
base::RepeatingCallback::RepeatingCallback(RepeatingCallback &&)
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773879"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 184 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(RepeatingCallback &&)
```

Явное объявление · строки 184–184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1773880"></a>

## base::RepeatingCallback::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 186 · function

```
bool base::RepeatingCallback::operator ==(const RepeatingCallback & other) const
```

Возвращает результат EqualsInternal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает EqualsInternal(other)
```

<a id="sym-1773881"></a>

## base::RepeatingCallback::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 190 · function

```
bool base::RepeatingCallback::operator !=(const RepeatingCallback & other) const
```

AST · строки 190–192

```
191 Возвращает !operator==(other)
```

<a id="sym-1773882"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 194 · function

```
R base::RepeatingCallback::Run(Args...args) const
```

AST · строки 194–198

```
195 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(this->polymorphic_invoke());
197 Возвращает f(this->bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1773883"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 200 · function

```
R base::RepeatingCallback::Run(Args...args)
```

AST · строки 200–209

```
205 Объявляет — RepeatingCallback cb = std::move(*this);
206 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
208 Возвращает f(std::move(cb).bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1773884"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 224 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then) const
```

AST · строки 224–232

```
226 Вызывает CHECK(then)
227 Возвращает BindRepeating( cef_internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), *this, std::move(then))
```

<a id="sym-1773885"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback.h, строка 235 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 235–243

```
237 Вызывает CHECK(then)
238 Возвращает BindRepeating( cef_internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1773886"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 113 · function

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(OnceCallback<void (Args...)> callback,bool ignore_extra_runs)
```

AST · строки 113–117

```
115 Инициализирует — : callback_(std::move(callback)), ignore_extra_runs_(ignore_extra_runs)
116 Вызывает DCHECK(callback_)
```

<a id="sym-1773887"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 118 · prototype

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(const OnceCallbackHolder &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773888"></a>

## base::internal::OnceCallbackHolder::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 119 · prototype

```
OnceCallbackHolder & base::internal::OnceCallbackHolder::operator =(const OnceCallbackHolder &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773889"></a>

## base::internal::OnceCallbackHolder::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 121 · function

```
void base::internal::OnceCallbackHolder::Run(Args...args)
```

AST · строки 121–130

```
122 Если (has_run_.exchange(true))
123   Операция — CHECK(ignore_extra_runs_) << "Both OnceCallbacks returned by " "base::SplitOnceCallback() were run. " "At most one of the pair should be run."
126   Завершает вызов без значения
128 Вызывает DCHECK(callback_)
129 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1773890"></a>

## base::AdaptCallbackForRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 151 · function

```
RepeatingCallback<void (Args...)> base::AdaptCallbackForRepeating(OnceCallback<void (Args...)> callback)
```

AST · строки 151–157

```
153 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
154 Возвращает base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/true))
```

<a id="sym-1773891"></a>

## base::SplitOnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 166 · function

```
std::pair<OnceCallback<void (Args...)>,OnceCallback<void (Args...)>> base::SplitOnceCallback(OnceCallback<void (Args...)> callback)
```

AST · строки 166–172

```
167 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
168 Объявляет — auto wrapped_once = base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/false));
171 Возвращает std::make_pair(wrapped_once, wrapped_once)
```

<a id="sym-1773892"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 182 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773893"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 183 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773894"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 184 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(ScopedClosureRunner && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773895"></a>

## base::ScopedClosureRunner::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 189 · prototype

```
ScopedClosureRunner & base::ScopedClosureRunner::operator =(ScopedClosureRunner && other)
```

Комментарий исходника

```
Runs the current closure if it's set, then replaces it with the closure
from |other|. This is akin to how unique_ptr frees the contained pointer in
its move assignment operator. If you need to explicitly avoid running any
current closure, use ReplaceClosure().
```

<a id="sym-1773896"></a>

## base::ScopedClosureRunner::~ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 190 · prototype

```
base::ScopedClosureRunner::~ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773897"></a>

## base::ScopedClosureRunner::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 192 · function

```
base::ScopedClosureRunner::operator bool() const
```

Границы Ctags · строки 192–192

```
192 Возвращает !!closure_
```

<a id="sym-1773898"></a>

## base::ScopedClosureRunner::RunAndReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 195 · prototype

```
void base::ScopedClosureRunner::RunAndReset()
```

Комментарий исходника

```
Calls the current closure and resets it, so it wont be called again.
```

<a id="sym-1773899"></a>

## base::ScopedClosureRunner::ReplaceClosure

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 198 · prototype

```
void base::ScopedClosureRunner::ReplaceClosure(OnceClosure closure)
```

Комментарий исходника

```
Replaces closure with the new one releasing the old one without calling it.
```

<a id="sym-1773900"></a>

## base::ScopedClosureRunner::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 201 · prototype

```
OnceClosure base::ScopedClosureRunner::Release()
```

Комментарий исходника

```
Releases the Closure without calling.
```

<a id="sym-1773901"></a>

## base::NullCallback::operator RepeatingCallback<R(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 213 · function

```
base::NullCallback::operator RepeatingCallback<R(Args...)>() const
```

Границы Ctags · строки 213–215

```
214 Возвращает RepeatingCallback<R(Args...)>()
```

<a id="sym-1773902"></a>

## base::NullCallback::operator OnceCallback<R(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 217 · function

```
base::NullCallback::operator OnceCallback<R(Args...)>() const
```

Границы Ctags · строки 217–219

```
218 Возвращает OnceCallback<R(Args...)>()
```

<a id="sym-1773903"></a>

## base::DoNothing::operator RepeatingCallback<void(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 228 · function

```
base::DoNothing::operator RepeatingCallback<void(Args...)>() const
```

Границы Ctags · строки 228–230

```
229 Возвращает Repeatedly<Args...>()
```

<a id="sym-1773904"></a>

## base::DoNothing::operator OnceCallback<void(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 232 · function

```
base::DoNothing::operator OnceCallback<void(Args...)>() const
```

Границы Ctags · строки 232–234

```
233 Возвращает Once<Args...>()
```

<a id="sym-1773905"></a>

## base::DoNothing::Repeatedly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 238 · function

```
RepeatingCallback<void (Args...)> base::DoNothing::Repeatedly()
```

AST · строки 238–240

```
239 Возвращает BindRepeating([](Args... args) {})
```

<a id="sym-1773906"></a>

## base::DoNothing::Repeatedly::__anond8b841ba0102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 239 · function

```
base::DoNothing::Repeatedly::__anond8b841ba0102(Args... args)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Пустое тело функции.
```

<a id="sym-1773907"></a>

## base::DoNothing::Once

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 242 · function

```
OnceCallback<void (Args...)> base::DoNothing::Once()
```

AST · строки 242–244

```
243 Возвращает BindOnce([](Args... args) {})
```

<a id="sym-1773908"></a>

## base::DoNothing::Once::__anond8b841ba0202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 243 · function

```
base::DoNothing::Once::__anond8b841ba0202(Args... args)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — []
243 Пустое тело функции.
```

<a id="sym-1773909"></a>

## base::DeletePointer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_helpers.h, строка 253 · function

```
void base::DeletePointer(T * obj)
```

AST · строки 253–255

```
254 Операция — delete obj
```

<a id="sym-1773910"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 128 · prototype

```
base::CallbackListSubscription::CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773911"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 129 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773912"></a>

## base::CallbackListSubscription::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 130 · prototype

```
CallbackListSubscription & base::CallbackListSubscription::operator =(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773913"></a>

## base::CallbackListSubscription::~CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 131 · prototype

```
base::CallbackListSubscription::~CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773914"></a>

## base::CallbackListSubscription::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 133 · function

```
base::CallbackListSubscription::operator bool() const
```

Границы Ctags · строки 133–133

```
133 Возвращает !!closure_
```

<a id="sym-1773915"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 139 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(base::OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773916"></a>

## base::CallbackListSubscription::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 141 · prototype

```
void base::CallbackListSubscription::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773917"></a>

## base::internal::EraseIf

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 150 · function

```
size_t base::internal::EraseIf(std::list<T,Allocator> & container,Predicate pred)
```

AST · строки 150–154

```
151 Объявляет — size_t old_size = container.size();
152 Вызывает container.remove_if(pred)
153 Возвращает old_size - container.size()
```

<a id="sym-1773918"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 185 · prototype

```
base::internal::CallbackListBase::CallbackListBase()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773919"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 186 · prototype

```
base::internal::CallbackListBase::CallbackListBase(const CallbackListBase &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773920"></a>

## base::internal::CallbackListBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 187 · prototype

```
CallbackListBase & base::internal::CallbackListBase::operator =(const CallbackListBase &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773921"></a>

## base::internal::CallbackListBase::~CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 189 · function

```
base::internal::CallbackListBase::~CallbackListBase()
```

Передаёт управление CHECK с аргументами !iterating_. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает CHECK(!iterating_)
```

<a id="sym-1773922"></a>

## base::internal::CallbackListBase::Add

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 196 · function

```
CallbackListSubscription base::internal::CallbackListBase::Add(CallbackType cb)
```

AST · строки 196–201

```
197 Вызывает DCHECK(!cb.is_null())
198 Возвращает CallbackListSubscription(base::BindOnce( &CallbackListBase::CancelCallback, weak_ptr_factory_.GetWeakPtr(), callbacks_.insert(callbacks_.end(), std::move(cb))))
```

<a id="sym-1773923"></a>

## base::internal::CallbackListBase::AddUnsafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 209 · function

```
void base::internal::CallbackListBase::AddUnsafe(CallbackType cb)
```

AST · строки 209–212

```
210 Вызывает DCHECK(!cb.is_null())
211 Вызывает callbacks_.push_back(std::move(cb))
```

<a id="sym-1773924"></a>

## base::internal::CallbackListBase::set_removal_callback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 216 · function

```
void base::internal::CallbackListBase::set_removal_callback(const RepeatingClosure & removal_callback)
```

Выполняет присваивание removal_callback_ из removal_callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–218

```
217 Записывает в removal_callback_ значение removal_callback
```

<a id="sym-1773925"></a>

## base::internal::CallbackListBase::empty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 222 · function

```
bool base::internal::CallbackListBase::empty() const
```

AST · строки 222–225

```
223 Возвращает std::all_of(callbacks_.cbegin(), callbacks_.cend(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1773926"></a>

## base::internal::CallbackListBase::empty::__anon1ea7fce30102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 224 · function

```
base::internal::CallbackListBase::empty::__anon1ea7fce30102(const auto& callback)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Возвращает callback.is_null()
```

<a id="sym-1773927"></a>

## base::internal::CallbackListBase::Notify

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 244 · function

```
void base::internal::CallbackListBase::Notify(RunArgs &&...args)
```

AST · строки 244–291

```
245 Если (empty())
246   Завершает вызов без значения
250 Объявляет — AutoReset<bool> iterating(&iterating_, true);
255 Объявляет — const auto next_valid = [this](const auto it) { return std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); }); };
260 Цикл — for (auto it = next_valid(callbacks_.begin()); it != callbacks_.end(); it = next_valid(it))
264   Вызывает static_cast<CallbackListImpl*>(this)->RunCallback(it++, args...)
272 Если (iterating_)
273   Завершает вызов без значения
278 Объявляет — const size_t erased_callbacks = EraseIf(callbacks_, [](const auto& cb) { return cb.is_null(); });
287 Если (removal_callback_ && (erased_callbacks || IsOnceCallback<CallbackType>::value))
289   Вызывает removal_callback_.Run()
```

<a id="sym-1773928"></a>

## base::internal::CallbackListBase::Notify::__anon1ea7fce30202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 255 · function

```
base::internal::CallbackListBase::Notify::__anon1ea7fce30202(const auto it)
```

Лямбда AST · строки 255–259

```
255 Захват лямбды — [this]
256 Возвращает std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1773929"></a>

## base::internal::CallbackListBase::Notify::__anon1ea7fce30202::__anon1ea7fce30302

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 256 · function

```
base::internal::CallbackListBase::Notify::__anon1ea7fce30202::__anon1ea7fce30302(const auto& callback)
```

Лямбда AST · строки 256–258

```
256 Захват лямбды — []
257 Возвращает callback.is_null()
```

<a id="sym-1773930"></a>

## base::internal::CallbackListBase::Notify::__anon1ea7fce30402

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 279 · function

```
base::internal::CallbackListBase::Notify::__anon1ea7fce30402(const auto& cb)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — []
279 Возвращает cb.is_null()
```

<a id="sym-1773931"></a>

## base::internal::CallbackListBase::CancelCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 301 · function

```
void base::internal::CallbackListBase::CancelCallback(const typename Callbacks::iterator & it)
```

AST · строки 301–318

```
302 Если (static_cast<CallbackListImpl*>(this)->CancelNullCallback(it))
303   Завершает вызов без значения
306 Если (iterating_)
311   Вызывает it->Reset()
312 Иначе
313   Вызывает callbacks_.erase(it)
314   Если (removal_callback_)
315     Вызывает removal_callback_.Run()
```

<a id="sym-1773932"></a>

## base::OnceCallbackList::RunCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 341 · function

```
void base::OnceCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

AST · строки 341–349

```
344 Вызывает null_callbacks_.splice(null_callbacks_.end(), this->callbacks_, it)
348 Вызывает std::move(*it).Run(args...)
```

<a id="sym-1773933"></a>

## base::OnceCallbackList::CancelNullCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 353 · function

```
bool base::OnceCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 353–359

```
354 Если (it->is_null())
355   Вызывает null_callbacks_.erase(it)
356   Возвращает true
358 Возвращает false
```

<a id="sym-1773934"></a>

## base::RepeatingCallbackList::RunCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 376 · function

```
void base::RepeatingCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

Передаёт управление it->Run с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 376–380

```
379 Вызывает it->Run(args...)
```

<a id="sym-1773935"></a>

## base::RepeatingCallbackList::CancelNullCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_callback_list.h, строка 384 · function

```
bool base::RepeatingCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 384–390

```
388 Вызывает DCHECK(!it->is_null())
389 Возвращает false
```

<a id="sym-1773936"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 104 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773937"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 105 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(const CancelableCallbackImpl &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773938"></a>

## base::internal::CancelableCallbackImpl::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 106 · prototype

```
CancelableCallbackImpl & base::internal::CancelableCallbackImpl::operator =(const CancelableCallbackImpl &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773939"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 109 · function

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(CallbackType callback)
```

AST · строки 109–112

```
110 Инициализирует — : callback_(std::move(callback))
111 Вызывает DCHECK(callback_)
```

<a id="sym-1773940"></a>

## base::internal::CancelableCallbackImpl::~CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 114 · prototype

```
base::internal::CancelableCallbackImpl::~CancelableCallbackImpl()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1773941"></a>

## base::internal::CancelableCallbackImpl::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 117 · function

```
void base::internal::CancelableCallbackImpl::Cancel()
```

AST · строки 117–120

```
118 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
119 Вызывает callback_.Reset()
```

<a id="sym-1773942"></a>

## base::internal::CancelableCallbackImpl::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 123 · function

```
bool base::internal::CancelableCallbackImpl::IsCancelled() const
```

Возвращает результат callback_.is_null без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает callback_.is_null()
```

<a id="sym-1773943"></a>

## base::internal::CancelableCallbackImpl::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 127 · function

```
void base::internal::CancelableCallbackImpl::Reset(CallbackType callback)
```

AST · строки 127–132

```
128 Вызывает DCHECK(callback)
130 Вызывает Cancel()
131 Записывает в callback_ значение std::move(callback)
```

<a id="sym-1773944"></a>

## base::internal::CancelableCallbackImpl::callback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 135 · function

```
CallbackType base::internal::CancelableCallbackImpl::callback() const
```

AST · строки 135–142

```
136 Если (!callback_)
137   Возвращает CallbackType()
139 Объявляет — CallbackType forwarder;
140 Вызывает MakeForwarder(&forwarder)
141 Возвращает forwarder
```

<a id="sym-1773945"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 146 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(RepeatingCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 146–150

```
147 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
148 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardRepeating;
149 Записывает в *out значение BindRepeating(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1773946"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 153 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(OnceCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 153–157

```
154 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
155 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardOnce;
156 Записывает в *out значение BindOnce(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1773947"></a>

## base::internal::CancelableCallbackImpl::ForwardRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 160 · function

```
void base::internal::CancelableCallbackImpl::ForwardRepeating(Args...args)
```

AST · строки 160–162

```
161 Вызывает callback_.Run(std::forward<Args>(args)...)
```

<a id="sym-1773948"></a>

## base::internal::CancelableCallbackImpl::ForwardOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_cancelable_callback.h, строка 165 · function

```
void base::internal::CancelableCallbackImpl::ForwardOnce(Args...args)
```

AST · строки 165–168

```
166 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
167 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1773949"></a>

## AnalyzerNoReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_compiler_specific.h, строка 325 · function

```
bool AnalyzerNoReturn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–327

```
326 Возвращает false
```

<a id="sym-1773950"></a>

## AnalyzerAssumeTrue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_compiler_specific.h, строка 329 · function

```
bool AnalyzerAssumeTrue(bool arg)
```

AST · строки 329–333

```
332 Возвращает arg || AnalyzerNoReturn()
```

<a id="sym-1773951"></a>

## CefDumpWithoutCrashing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_dump_without_crashing.h, строка 62 · prototype

```
bool CefDumpWithoutCrashing(long long mseconds_between_dumps=kOneDayInMilliseconds,const char * function_name=__builtin_FUNCTION (),const char * file_name=__builtin_FILE (),int line_number=__builtin_LINE ())
```

Комментарий исходника

```

CefDumpWithoutCrashing allows for generating crash dumps with a throttling
mechanism, preventing frequent dumps from being generated in a short period
of time from the same location. The |function_name|, |file_name|, and
|line_number| determine the location of the dump. The
|mseconds_between_dumps| is an interval between consecutive dumps in
milliseconds from the same location.

Returns true if the dump was successfully generated, false otherwise.
```

<a id="sym-1773952"></a>

## CefDumpWithoutCrashingUnthrottled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_dump_without_crashing.h, строка 74 · prototype

```
bool CefDumpWithoutCrashingUnthrottled()
```

Комментарий исходника

```

CefDumpWithoutCrashingUnthrottled allows for immediate crash dumping without
any throttling constraints.

Returns true if the dump was successfully generated, false otherwise.
```

<a id="sym-1773953"></a>

## base::cef_internal::Lock::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 58 · function

```
base::cef_internal::Lock::Lock()
```

AST · строки 58–58

```
58 Инициализирует — : lock_()
58 Пустое тело функции.
```

<a id="sym-1773954"></a>

## base::cef_internal::Lock::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 60 · prototype

```
base::cef_internal::Lock::Lock(const Lock &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773955"></a>

## base::cef_internal::Lock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 61 · prototype

```
Lock & base::cef_internal::Lock::operator =(const Lock &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773956"></a>

## base::cef_internal::Lock::~Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 63 · function

```
base::cef_internal::Lock::~Lock()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1773957"></a>

## base::cef_internal::Lock::Acquire

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 64 · function

```
void base::cef_internal::Lock::Acquire()
```

Передаёт управление lock_.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает lock_.Lock()
```

<a id="sym-1773958"></a>

## base::cef_internal::Lock::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 65 · function

```
void base::cef_internal::Lock::Release()
```

Передаёт управление lock_.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает lock_.Unlock()
```

<a id="sym-1773959"></a>

## base::cef_internal::Lock::Try

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 73 · function

```
bool base::cef_internal::Lock::Try()
```

Возвращает результат lock_.Try без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает lock_.Try()
```

<a id="sym-1773960"></a>

## base::cef_internal::Lock::AssertAcquired

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 76 · function

```
void base::cef_internal::Lock::AssertAcquired() const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1773961"></a>

## base::cef_internal::Lock::CheckHeldAndUnmark

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 111 · prototype

```
void base::cef_internal::Lock::CheckHeldAndUnmark()
```

Комментарий исходника

```
Members and routines taking care of locks assertions.
Note that this checks for recursive locks and allows them
if the variable is set.  This is allowed by the underlying implementation
on windows but not on Posix, so we're doing unneeded checks on Posix.
It's worth it to share the code.
```

<a id="sym-1773962"></a>

## base::cef_internal::Lock::CheckUnheldAndMark

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 112 · prototype

```
void base::cef_internal::Lock::CheckUnheldAndMark()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773963"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 130 · function

```
base::cef_internal::AutoLock::AutoLock(Lock & lock)
```

AST · строки 130–130

```
130 Инициализирует — : lock_(lock)
130 Вызывает lock_.Acquire()
```

<a id="sym-1773964"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 132 · function

```
base::cef_internal::AutoLock::AutoLock(Lock & lock,const AlreadyAcquired &)
```

AST · строки 132–134

```
132 Инициализирует — : lock_(lock)
133 Вызывает lock_.AssertAcquired()
```

<a id="sym-1773965"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 136 · prototype

```
base::cef_internal::AutoLock::AutoLock(const AutoLock &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773966"></a>

## base::cef_internal::AutoLock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 137 · prototype

```
AutoLock & base::cef_internal::AutoLock::operator =(const AutoLock &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773967"></a>

## base::cef_internal::AutoLock::~AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 139 · function

```
base::cef_internal::AutoLock::~AutoLock()
```

AST · строки 139–142

```
140 Вызывает lock_.AssertAcquired()
141 Вызывает lock_.Release()
```

<a id="sym-1773968"></a>

## base::cef_internal::AutoUnlock::AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 154 · function

```
base::cef_internal::AutoUnlock::AutoUnlock(Lock & lock)
```

AST · строки 154–158

```
154 Инициализирует — : lock_(lock)
156 Вызывает lock_.AssertAcquired()
157 Вызывает lock_.Release()
```

<a id="sym-1773969"></a>

## base::cef_internal::AutoUnlock::AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 160 · prototype

```
base::cef_internal::AutoUnlock::AutoUnlock(const AutoUnlock &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773970"></a>

## base::cef_internal::AutoUnlock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 161 · prototype

```
AutoUnlock & base::cef_internal::AutoUnlock::operator =(const AutoUnlock &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773971"></a>

## base::cef_internal::AutoUnlock::~AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_lock.h, строка 163 · function

```
base::cef_internal::AutoUnlock::~AutoUnlock()
```

Передаёт управление lock_.Acquire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает lock_.Acquire()
```

<a id="sym-1773972"></a>

## cef::logging::GetMinLogLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 193 · function

```
int cef::logging::GetMinLogLevel()
```

Возвращает результат cef_get_min_log_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает cef_get_min_log_level()
```

<a id="sym-1773973"></a>

## cef::logging::GetVlogLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 200 · function

```
int cef::logging::GetVlogLevel(const char (& file)[N])
```

Возвращает результат cef_get_vlog_level с аргументами file, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает cef_get_vlog_level(file, N)
```

<a id="sym-1773974"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 383 · function

```
std::string * cef::logging::MakeCheckOpString(const t1 & v1,const t2 & v2,const char * names)
```

AST · строки 383–388

```
384 Объявляет — std::ostringstream ss;
385 Операция — ss << names << " (" << v1 << " vs. " << v2 << ")"
386 Объявляет — std::string* msg = new std::string(ss.str());
387 Возвращает msg
```

<a id="sym-1773975"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 394 · prototype

```
std::string * cef::logging::MakeCheckOpString(const int &,const int &,const char * names)
```

Комментарий исходника

```
Commonly used instantiations of MakeCheckOpString<>. Explicitly instantiated
in logging.cc.
```

<a id="sym-1773976"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 397 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned long &,const unsigned long &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773977"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 401 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned long &,const unsigned int &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773978"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 405 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned int &,const unsigned long &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773979"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 409 · prototype

```
std::string * cef::logging::MakeCheckOpString(const std::string &,const std::string &,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773980"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 593 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity)
```

Комментарий исходника

```
Used for LOG(severity).
```

<a id="sym-1773981"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 597 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,std::string * result)
```

Комментарий исходника

```
Used for CHECK_EQ(), etc. Takes ownership of the given string.
Implied severity = LOG_FATAL.
```

<a id="sym-1773982"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 600 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity,std::string * result)
```

Комментарий исходника

```
Used for DCHECK_EQ(), etc. Takes ownership of the given string.
```

<a id="sym-1773983"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 605 · prototype

```
cef::logging::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 605–605

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773984"></a>

## cef::logging::LogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 606 · prototype

```
LogMessage & cef::logging::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773985"></a>

## cef::logging::LogMessage::~LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 608 · prototype

```
cef::logging::LogMessage::~LogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773986"></a>

## cef::logging::LogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 610 · function

```
std::ostream & cef::logging::LogMessage::stream()
```

Границы Ctags · строки 610–610

```
610 Возвращает stream_
```

<a id="sym-1773987"></a>

## cef::logging::LogMessage::SaveLastError::SaveLastError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 628 · prototype

```
cef::logging::LogMessage::SaveLastError::SaveLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773988"></a>

## cef::logging::LogMessage::SaveLastError::~SaveLastError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 629 · prototype

```
cef::logging::LogMessage::SaveLastError::~SaveLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1773989"></a>

## cef::logging::LogMessage::SaveLastError::get_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 631 · function

```
unsigned long cef::logging::LogMessage::SaveLastError::get_error() const
```

AST · строки 631–631

```
631 Возвращает last_error_
```

<a id="sym-1773990"></a>

## cef::logging::LogAtLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 643 · function

```
void cef::logging::LogAtLevel(int const log_level,std::string const & msg)
```

AST · строки 643–645

```
644 Операция — LogMessage(__FILE__, __LINE__, log_level).stream() << msg
```

<a id="sym-1773991"></a>

## cef::logging::LogMessageVoidify::LogMessageVoidify

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 652 · function

```
cef::logging::LogMessageVoidify::LogMessageVoidify()
```

AST · строки 652–652

```
652 Пустое тело функции.
```

<a id="sym-1773992"></a>

## cef::logging::LogMessageVoidify::operator &

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 655 · function

```
void cef::logging::LogMessageVoidify::operator &(std::ostream &)
```

AST · строки 655–655

```
655 Пустое тело функции.
```

<a id="sym-1773993"></a>

## cef::logging::GetLastSystemErrorCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 666 · prototype

```
SystemErrorCode cef::logging::GetLastSystemErrorCode()
```

Комментарий исходника

```
Alias for ::GetLastError() on Windows and errno on POSIX. Avoids having to
pull in windows.h just for GetLastError() and DWORD.
```

<a id="sym-1773994"></a>

## cef::logging::SystemErrorCodeToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 667 · prototype

```
std::string cef::logging::SystemErrorCodeToString(SystemErrorCode error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773995"></a>

## cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 673 · prototype

```
cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1773996"></a>

## cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 678 · prototype

```
cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const Win32ErrorLogMessage &)
```

Явное объявление · строки 678–678

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1773997"></a>

## cef::logging::Win32ErrorLogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 679 · prototype

```
Win32ErrorLogMessage & cef::logging::Win32ErrorLogMessage::operator =(const Win32ErrorLogMessage &)
```

Явное объявление · строки 679–679

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1773998"></a>

## cef::logging::Win32ErrorLogMessage::~Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 682 · prototype

```
cef::logging::Win32ErrorLogMessage::~Win32ErrorLogMessage()
```

Комментарий исходника

```
Appends the error message before destructing the encapsulated class.
```

<a id="sym-1773999"></a>

## cef::logging::Win32ErrorLogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 684 · function

```
std::ostream & cef::logging::Win32ErrorLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 684–684

```
684 Возвращает log_message_.stream()
```

<a id="sym-1774000"></a>

## cef::logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138_linux64/include/base/cef_logging.h, строка 694 · prototype

```
cef::logging::ErrnoLogMessage::ErrnoLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Реализация для этой записи пока не установлена.

