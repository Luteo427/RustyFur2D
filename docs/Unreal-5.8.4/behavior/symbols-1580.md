# Записи 1579001–1580000

[По модулям](README.md) · [Предыдущий том](symbols-1579.md) · [Следующий том](symbols-1581.md)

<a id="sym-1579001"></a>

## syms_msf_sub_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.c, строка 382 · function

```
SYMS_API SYMS_MsfRange syms_msf_sub_range(SYMS_MsfRange range,SYMS_U32 off,SYMS_U32 size)
```

AST · строки 382–390

```
383 Объявляет — SYMS_MsfRange result = {0};
384 Если (off + size <= range.size)
385   Записывает в result.sn значение range.sn
386   Записывает в result.off значение range.off + off
387   Записывает в result.size значение size
389 Возвращает (result)
```

<a id="sym-1579002"></a>

## syms_msf_sub_range_from_off_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.c, строка 393 · function

```
SYMS_API SYMS_MsfRange syms_msf_sub_range_from_off_range(SYMS_MsfRange range,SYMS_U32Range off_range)
```

AST · строки 393–396

```
394 Объявляет — SYMS_MsfRange result = syms_msf_sub_range(range, off_range.min, off_range.max - off_range.min);
395 Возвращает (result)
```

<a id="sym-1579003"></a>

## syms_msf_bounds_check_in_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.c, строка 402 · function

```
SYMS_API SYMS_B32 syms_msf_bounds_check_in_range(SYMS_MsfRange range,SYMS_U32 off)
```

AST · строки 402–405

```
403 Объявляет — SYMS_B32 result = (off <= range.size);
404 Возвращает (result)
```

<a id="sym-1579004"></a>

## syms_msf_read_in_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.c, строка 408 · function

```
SYMS_API SYMS_B32 syms_msf_read_in_range(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range,SYMS_U32 off,SYMS_U32 size,void * out)
```

AST · строки 408–415

```
410 Объявляет — SYMS_B32 result = syms_false;
411 Если (off + size <= range.size)
412   Записывает в result значение syms_msf_read(data, msf, range.sn, range.off + off, size, out)
414 Возвращает (result)
```

<a id="sym-1579005"></a>

## syms_msf_read_whole_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.c, строка 418 · function

```
SYMS_API SYMS_String8 syms_msf_read_whole_range(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range)
```

AST · строки 418–424

```
419 Объявляет — SYMS_String8 result = {0};
420 Записывает в result.str значение syms_push_array(arena, SYMS_U8, range.size)
421 Записывает в result.size значение range.size
422 Вызывает syms_msf_read(data, msf, range.sn, range.off, range.size, result.str)
423 Возвращает (result)
```

<a id="sym-1579006"></a>

## syms_msf_read_zstring_in_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.c, строка 427 · function

```
SYMS_API SYMS_String8 syms_msf_read_zstring_in_range(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range,SYMS_U32 r_off)
```

AST · строки 427–506

```
429 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
432 Объявляет — SYMS_String8List list = {0};
434 Объявляет — SYMS_U32 off = range.off + r_off;
435 Объявляет — SYMS_U32 max_off = range.off + range.size;
437 Объявляет — SYMS_MsfStreamInfo stream_info = syms_msf_stream_info_from_sn(msf, range.sn);
438 Если (off < stream_info.size && off < max_off)
440   Объявляет — SYMS_U64 file_size = data.size;
441   Объявляет — SYMS_U32 block_size = msf->header.block_size;
442   Объявляет — SYMS_U32 size_of_block_index = msf->header.index_size;
443   Объявляет — SYMS_U32 block_count_in_whole_file_max = SYMS_CeilIntegerDiv(file_size, block_size);
444   Объявляет — SYMS_U32 block_count_in_whole_file = SYMS_ClampTop(msf->header.block_count, block_count_in_whole_file_max);
445   Объявляет — SYMS_U32 block_count_in_stream = SYMS_CeilIntegerDiv(stream_info.size, block_size);
447   Объявляет — SYMS_U32 max_scan_amount = max_off - off;
448   Объявляет — SYMS_U32 scanned_amount = 0;
449   Цикл — for (;;)
451     Объявляет — SYMS_U32 remaining_off = off + scanned_amount;
452     Объявляет — SYMS_U32 src_part_index = remaining_off/block_size;
453     Если (src_part_index >= block_count_in_stream)
454       Выходит из ближайшего цикла или switch — break;
458     Объявляет — SYMS_U32 src_block_index_off = src_part_index*size_of_block_index;
459     Объявляет — SYMS_U32 src_block_index = 0;
460     Вызывает syms_memmove(&src_block_index, stream_info.stream_indices + src_block_index_off, size_of_block_index)
461     Если (src_block_index >= block_count_in_whole_file)
463       Выходит из ближайшего цикла или switch — break;
465     Если (src_block_index >= block_count_in_whole_file)
468       Выходит из ближайшего цикла или switch — break;
472     Объявляет — SYMS_U64 src_block_base = (SYMS_U64)(src_block_index)*block_size;
473     Объявляет — SYMS_U32 relative_off = remaining_off%block_size;
474     Объявляет — SYMS_U32 remaining_max_size = max_off - remaining_off;
475     Объявляет — SYMS_U32 relative_opl = SYMS_ClampTop(relative_off + remaining_max_size, block_size);
476     Вызывает SYMS_ASSERT(src_block_base + block_size <= file_size)
479     Объявляет — SYMS_U8 *start = data.str + src_block_base + relative_off;
480     Объявляет — SYMS_U8 *opl = start + relative_opl - relative_off;
481     Объявляет — SYMS_U8 *ptr = start;
482     Цикл — for (;ptr < opl && *ptr != 0; ptr += 1)
482       Операция — ;
483     Обновляет scanned_amount операцией += с (SYMS_U64)(ptr - start)
486     Если (start < ptr)
487       Объявляет — SYMS_String8 str_range = syms_str8_range(start, ptr);
488       Вызывает syms_string_list_push(scratch.arena, &list, str_range)
492     Если (ptr < opl)
493       Выходит из ближайшего цикла или switch — break;
495     Если (scanned_amount >= max_scan_amount)
496       Выходит из ближайшего цикла или switch — break;
503 Объявляет — SYMS_String8 result = syms_string_list_join(arena, &list, 0);
504 Вызывает syms_release_scratch(scratch)
505 Возвращает (result)
```

<a id="sym-1579007"></a>

## syms_msf_header_info_from_data_slow

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 47 · prototype

```
SYMS_API SYMS_MsfHeaderInfo syms_msf_header_info_from_data_slow(SYMS_String8 data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579008"></a>

## syms_msf_accel_from_data

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 52 · prototype

```
SYMS_API SYMS_MsfAccel * syms_msf_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579009"></a>

## syms_msf_deep_copy

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 53 · prototype

```
SYMS_API SYMS_MsfAccel * syms_msf_deep_copy(SYMS_Arena * arena,SYMS_MsfAccel * msf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579010"></a>

## syms_msf_accel_dummy_from_raw_data

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 55 · prototype

```
SYMS_API SYMS_MsfAccel * syms_msf_accel_dummy_from_raw_data(SYMS_Arena * arena,SYMS_String8 data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579011"></a>

## syms_msf_header_info_from_msf

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 60 · prototype

```
SYMS_API SYMS_MsfHeaderInfo syms_msf_header_info_from_msf(SYMS_MsfAccel * msf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579012"></a>

## syms_msf_get_stream_count

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 62 · prototype

```
SYMS_API SYMS_U32 syms_msf_get_stream_count(SYMS_MsfAccel * msf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579013"></a>

## syms_msf_stream_info_from_sn

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 64 · prototype

```
SYMS_API SYMS_MsfStreamInfo syms_msf_stream_info_from_sn(SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579014"></a>

## syms_msf_bounds_check

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 66 · prototype

```
SYMS_API SYMS_B32 syms_msf_bounds_check(SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn,SYMS_U32 off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579015"></a>

## syms_msf_read

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 67 · prototype

```
SYMS_API SYMS_B32 syms_msf_read(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn,SYMS_U32 off,SYMS_U32 size,void * out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 422](symbols-1580.md#sym-1579005)

<a id="sym-1579016"></a>

## syms_msf_make_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 72 · prototype

```
SYMS_API SYMS_MsfRange syms_msf_make_range(SYMS_MsfStreamNumber sn,SYMS_U32 off,SYMS_U32 len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579017"></a>

## syms_msf_range_from_sn

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 73 · prototype

```
SYMS_API SYMS_MsfRange syms_msf_range_from_sn(SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579018"></a>

## syms_msf_sub_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 74 · prototype

```
SYMS_API SYMS_MsfRange syms_msf_sub_range(SYMS_MsfRange range,SYMS_U32 off,SYMS_U32 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579019"></a>

## syms_msf_sub_range_from_off_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 75 · prototype

```
SYMS_API SYMS_MsfRange syms_msf_sub_range_from_off_range(SYMS_MsfRange range,SYMS_U32Range off_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579020"></a>

## syms_msf_bounds_check_in_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 80 · prototype

```
SYMS_API SYMS_B32 syms_msf_bounds_check_in_range(SYMS_MsfRange range,SYMS_U32 off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579021"></a>

## syms_msf_read_in_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 81 · prototype

```
SYMS_API SYMS_B32 syms_msf_read_in_range(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range,SYMS_U32 off,SYMS_U32 size,void * out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 95](symbols-1579.md#sym-1578940) · [строка 405](symbols-1579.md#sym-1578946) · [строка 531](symbols-1580.md#sym-1579037) · [строка 629](symbols-1580.md#sym-1579040)

<a id="sym-1579022"></a>

## syms_msf_read_whole_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 84 · prototype

```
SYMS_API SYMS_String8 syms_msf_read_whole_range(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579023"></a>

## syms_msf_read_zstring_in_range

Source/Runtime/SymsLib/syms/core/pdb/syms_msf_parser.h, строка 89 · prototype

```
SYMS_API SYMS_String8 syms_msf_read_zstring_in_range(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range,SYMS_U32 off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579024"></a>

## syms_pdb_hashV1

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb.c, строка 9 · prototype

```
SYMS_API SYMS_U32 syms_pdb_hashV1(SYMS_String8 string)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579025)

<a id="sym-1579025"></a>

## syms_pdb_hashV1

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb.c, строка 12 · function

```
SYMS_API SYMS_U32 syms_pdb_hashV1(SYMS_String8 string)
```

AST · строки 12–21

```
13 Объявляет — SYMS_U32 result = 0;
14 Объявляет — SYMS_U8 *ptr = string.str;
15 Объявляет — SYMS_U8 *opl = ptr + (string.size&(~3));
16 Цикл — for (; ptr < opl; ptr += 4)
16   Обновляет result операцией ^= с *(SYMS_U32*)ptr
17 Если ((string.size&2) != 0)
17   Обновляет result операцией ^= с *(SYMS_U16*)ptr
17   Обновляет ptr операцией += с 2
18 Если ((string.size&1) != 0)
18   Обновляет result операцией ^= с * ptr
19 Обновляет result операцией |= с 0x20202020
19 Обновляет result операцией ^= с (result >> 11)
19 Обновляет result операцией ^= с (result >> 16)
20 Возвращает (result)
```

<a id="sym-1579026"></a>

## syms_pdb_hashV1

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb.h, строка 319 · prototype

```
SYMS_API SYMS_U32 syms_pdb_hashV1(SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579027"></a>

## syms_pdb_tpi__hint_from_index

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 10 · function

```
SYMS_API SYMS_PdbTpiOffRange syms_pdb_tpi__hint_from_index(SYMS_PdbTpiAccel * tpi,SYMS_CvTypeIndex ti)
```

AST · строки 10–46

```
13 Объявляет — SYMS_PdbTpiOffHint *hints = tpi->hints;
14 Объявляет — SYMS_U32 index = tpi->count;
15 Объявляет — SYMS_U32 min = 0;
16 Объявляет — SYMS_U32 max = tpi->count;
17 Цикл — for (;;)
18   Объявляет — SYMS_U32 mid = (min + max)/2;
19   Объявляет — SYMS_PdbTpiOffHint *h = hints + mid;
20   Если (h->ti > ti)
21     Записывает в max значение mid
22     Если (max == 0)
23       Выходит из ближайшего цикла или switch — break;
26   Иначе
27     Записывает в min значение mid
28     Если (min + 1 >= max)
29       Записывает в index значение min
30       Выходит из ближайшего цикла или switch — break;
36 Объявляет — SYMS_PdbTpiOffRange result = {0};
37 Если (index < tpi->count)
38   Записывает в result.first_off значение tpi->base_off + tpi->hints[index].off
39   Записывает в result.first_ti значение tpi->hints[index].ti
40   Записывает в result.opl_ti значение SYMS_U32_MAX
41   Если (index + 1 < tpi->count)
42     Записывает в result.opl_ti значение tpi->hints[index + 1].ti
45 Возвращает (result)
```

<a id="sym-1579028"></a>

## syms_pdb_tpi__fill_off_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 49 · function

```
SYMS_API void syms_pdb_tpi__fill_off_range(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_PdbTpiAccel * tpi,SYMS_PdbTpiOffRange * fill)
```

AST · строки 49–79

```
52 Объявляет — SYMS_U32 first_off = fill->first_off;
53 Объявляет — SYMS_CvTypeIndex first_ti = SYMS_ClampBot(tpi->first_ti, fill->first_ti);
54 Объявляет — SYMS_CvTypeIndex opl_ti = SYMS_ClampTop(fill->opl_ti, tpi->opl_ti);
55 Объявляет — SYMS_MsfStreamNumber sn = tpi->type_sn;
60 Объявляет — SYMS_U32 *type_off_ptr = tpi->off + first_ti - tpi->first_ti;
61 Вызывает syms_memset(type_off_ptr, 0xFF, sizeof(*type_off_ptr)*(opl_ti - first_ti))
64 Объявляет — SYMS_U32 cursor = first_off;
65 Цикл — for (SYMS_CvTypeIndex ti = first_ti; ti < opl_ti; ti += 1, type_off_ptr += 1)
69   Записывает в *type_off_ptr значение cursor
71   Объявляет — SYMS_U16 size = 0;
72   Вызывает syms_msf_read_struct(data, msf, sn, cursor, &size)
74   Обновляет cursor операцией += с 2 + size
75   Если (size == 0 || !syms_msf_bounds_check(msf, sn, cursor))
76     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1579029"></a>

## syms_pdb_tpi_accel_from_sn

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 82 · function

```
SYMS_API SYMS_PdbTpiAccel syms_pdb_tpi_accel_from_sn(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

AST с фрагментами · строки 82–181

```
83 Вызывает SYMS_ProfBegin("syms_pdb_tpi_accel_from_sn")
86 Объявляет — SYMS_PdbTpiAccel result = {0};
88 Объявляет — SYMS_PdbTpiHeader hdr = {0};
89 Вызывает syms_msf_read_struct(data, msf, sn, 0, &hdr)
90 Если (hdr.version == SYMS_PdbTpiVersion_IMPV80)
93   Объявляет — SYMS_PdbChain **buckets = 0;
94   Объявляет — SYMS_U32 bucket_count = 0;
96   Если (hdr.hash_bucket_count != 0)
98     Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
101     Записывает в bucket_count значение hdr.hash_bucket_count
102     Записывает в buckets значение syms_push_array(arena, SYMS_PdbChain*, bucket_count)
103     Вызывает syms_memset(buckets, 0, sizeof(*buckets)*bucket_count)
106     Объявляет — SYMS_MsfRange hash_range = syms_msf_range_from_sn(msf, hdr.hash_sn);
107     Объявляет — SYMS_MsfRange range = syms_msf_sub_range(hash_range, hdr.hash_vals.off, hdr.hash_vals.size);
108     Объявляет — SYMS_String8 hash_array = syms_msf_read_whole_range(scratch.arena, data, msf, range);
111     Объявляет — SYMS_U32 stride = hdr.hash_key_size;
112     Объявляет — SYMS_U8 *cursor = hash_array.str;
113     Объявляет — SYMS_U8 *opl_cursor = hash_array.str + hash_array.size;
114     Объявляет — SYMS_CvTypeIndex ti = hdr.ti_lo;
115     Цикл — for (;;)
117       Объявляет — SYMS_U32 bucket_index = 0;
118       Вызывает syms_memmove(&bucket_index, cursor, stride)
121       Объявляет — SYMS_PdbChain *entry = 0;
122       Если (bucket_index < bucket_count)
123         Записывает в entry значение syms_push_array(arena, SYMS_PdbChain, 1)
124         Вызывает syms_memzero_struct(entry)
125         Вызывает SYMS_StackPush(buckets[bucket_index], entry)
126         Записывает в entry->v значение ti
130       Обновляет cursor операцией += с stride
131       Обновляет ti операцией += с 1
134       Если (cursor >= opl_cursor)
135         Выходит из ближайшего цикла или switch — break;
140     Вызывает syms_release_scratch(scratch)
144   Объявляет — SYMS_PdbTpiOffHint *hints = 0;
145   Объявляет — SYMS_U32 hint_count = 0;
147   Объявляет — SYMS_MsfRange hash_range = syms_msf_range_from_sn(msf, hdr.hash_sn);
148   Объявляет — SYMS_MsfRange range = syms_msf_sub_range(hash_range, hdr.ti_off.off, hdr.ti_off.size);
149   Объявляет — SYMS_String8 hint_memory = syms_msf_read_whole_range(arena, data, msf, range);
150   Записывает в hints значение (SYMS_PdbTpiOffHint*)hint_memory.str
151   Записывает в hint_count значение (hint_memory.size)/sizeof(*hints)
155   Объявляет — SYMS_CvTypeIndex first_ti = 0;
156   Объявляет — SYMS_CvTypeIndex opl_ti = 0;
157   Объявляет — SYMS_U32 *off = 0;
159   Записывает в first_ti значение hdr.ti_lo
160   Записывает в opl_ti значение SYMS_ClampBot(first_ti, hdr.ti_hi)
162   Объявляет — SYMS_U64 count = opl_ti - first_ti;
163   Записывает в off значение syms_push_array_zero(arena, SYMS_U32, count)
167   Записывает в result.type_sn значение sn
168   Записывает в result.buckets значение buckets
169   Записывает в result.bucket_count значение bucket_count
170   Записывает в result.count значение hint_count
171   Записывает в result.hints значение hints
172   Записывает в result.base_off значение hdr.header_size
173   Записывает в result.first_ti значение first_ti
174   Записывает в result.opl_ti значение opl_ti
175   Записывает в result.off значение off
178 Вызывает SYMS_ProfEnd()
180 Возвращает (result)
```

<a id="sym-1579030"></a>

## syms_pdb_tpi_off_from_ti

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 184 · function

```
SYMS_API SYMS_U32 syms_pdb_tpi_off_from_ti(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_PdbTpiAccel * tpi,SYMS_CvTypeIndex ti)
```

AST · строки 184–210

```
186 Объявляет — SYMS_U32 result = 0;
187 Если (tpi->first_ti <= ti && ti < tpi->opl_ti)
189   Объявляет — SYMS_U32 relative_index = ti - tpi->first_ti;
190   Объявляет — SYMS_U32 off = tpi->off[relative_index];
193   Если (off != 0)
194     Записывает в result значение off
198   Иначе
199     Объявляет — SYMS_PdbTpiOffRange hint = syms_pdb_tpi__hint_from_index(tpi, ti);
200     Вызывает syms_pdb_tpi__fill_off_range(data, msf, tpi, &hint)
201     Записывает в result значение tpi->off[relative_index]
205   Если (result == SYMS_U32_MAX)
206     Записывает в result значение 0
209 Возвращает (result)
```

<a id="sym-1579031"></a>

## syms_pdb_tpi_base_off

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 213 · function

```
SYMS_API SYMS_U32 syms_pdb_tpi_base_off(SYMS_PdbTpiAccel * tpi)
```

AST · строки 213–215

```
214 Возвращает (tpi->base_off)
```

<a id="sym-1579032"></a>

## syms_pdb_tpi_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 218 · function

```
SYMS_API SYMS_MsfRange syms_pdb_tpi_range(SYMS_MsfAccel * msf,SYMS_PdbTpiAccel * map)
```

AST · строки 218–222

```
219 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, map->type_sn);
220 Объявляет — SYMS_MsfRange result = syms_msf_sub_range(range, map->base_off, range.size - map->base_off);
221 Возвращает (result)
```

<a id="sym-1579033"></a>

## syms_pdb_types_from_name

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 225 · function

```
SYMS_API SYMS_USIDList syms_pdb_types_from_name(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_String8 name)
```

AST · строки 225–262

```
228 Объявляет — SYMS_PdbTpiAccel *tpi = &dbg->tpi;
230 Объявляет — SYMS_USIDList result = {0};
231 Если (tpi->bucket_count > 0)
234   Объявляет — SYMS_UnitID uid = unit->uid;
237   Объявляет — SYMS_U32 name_hash = syms_pdb_hashV1(name);
238   Объявляет — SYMS_U32 bucket_index = name_hash%tpi->bucket_count;
241   Цикл — for (SYMS_PdbChain *bucket = tpi->buckets[bucket_index]; bucket != 0; bucket = bucket->next)
244     Объявляет — SYMS_CvTypeIndex ti = bucket->v;
245     Если (unit->top_min_index <= ti)
246       Объявляет — SYMS_U64 index = ti - unit->top_min_index;
247       Если (index < unit->ti_count)
248         Объявляет — SYMS_CvStub *stub = unit->ti_indirect_stubs[index];
249         Если (stub != 0 && syms_string_match(stub->name, name, 0))
250           Объявляет — SYMS_USIDNode *usid_node = syms_push_array(arena, SYMS_USIDNode, 1);
251           Вызывает SYMS_QueuePush(result.first, result.last, usid_node)
252           Обновляет result.count операцией += с 1
253           Записывает в usid_node->usid.uid значение uid
254           Записывает в usid_node->usid.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, ti)
261 Возвращает (result)
```

<a id="sym-1579034"></a>

## syms_pdb_gsi_accel_from_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 268 · function

```
SYMS_API SYMS_PdbGsiAccel syms_pdb_gsi_accel_from_range(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range)
```

AST с фрагментами · строки 268–400

```
269 Вызывает SYMS_ProfBegin("syms_pdb_parse_info")
272 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
274 Объявляет — SYMS_B32 has_gsi = syms_false;
275 Объявляет — SYMS_PdbGsiHeader header = {0};
276 Если (syms_msf_read_struct_in_range(data, msf, range, 0, &header))
277   Если (header.sig == SYMS_PdbGsiSignature_Basic && header.ver == SYMS_PdbGsiVersion_V70 && header.num_buckets != 0)
280     Записывает в has_gsi значение syms_true
285 Объявляет — SYMS_U32 hash_record_array_off = sizeof(header);
288 Объявляет — SYMS_U32 bucket_count = 4096;
289 Объявляет — SYMS_U32 slot_count = bucket_count + 1;
292 Объявляет — SYMS_U32 *unpacked_offsets = 0;
293 Если (has_gsi)
294   Записывает в unpacked_offsets значение syms_push_array(scratch.arena, SYMS_U32, slot_count)
296   Объявляет — SYMS_ArenaTemp temp = syms_arena_temp_begin(scratch.arena);
299   Объявляет — SYMS_U32 bitmask_count = ((slot_count + 31)/32);
300   Объявляет — SYMS_U32 bitmask_size = bitmask_count*4;
301   Объявляет — SYMS_U32 bitmask_off = hash_record_array_off + header.hr_len;
302   Объявляет — SYMS_U32 offsets_off = bitmask_off + bitmask_size;
305   Объявляет — SYMS_MsfRange bitmask_range = syms_msf_sub_range(range, bitmask_off, bitmask_size);
306   Объявляет — SYMS_String8 bitmask = syms_msf_read_whole_range(scratch.arena, data, msf, bitmask_range);
307   Объявляет — SYMS_U32 bitmask_count_clamped = bitmask.size/4;
310   Объявляет — SYMS_MsfRange offsets_range = syms_msf_sub_range(range, offsets_off, range.size - offsets_off);
311   Объявляет — SYMS_String8 packed_offsets = syms_msf_read_whole_range(scratch.arena, data, msf, offsets_range);
312   Объявляет — SYMS_U32 packed_offsets_count = packed_offsets.size/4;
315   Объявляет — SYMS_U32 *bitmask_ptr = (SYMS_U32*)(bitmask.str);
316   Объявляет — SYMS_U32 *bitmask_opl = bitmask_ptr + bitmask_count_clamped;
317   Объявляет — SYMS_U32 *dst_ptr = unpacked_offsets;
318   Объявляет — SYMS_U32 *dst_opl = dst_ptr + slot_count;
319   Объявляет — SYMS_U32 *src_ptr = (SYMS_U32*)packed_offsets.str;
320   Объявляет — SYMS_U32 *src_opl = src_ptr + packed_offsets_count;
321   Цикл — for (; bitmask_ptr < bitmask_opl && src_ptr < src_opl; bitmask_ptr += 1)
322     Объявляет — SYMS_U32 bits = *bitmask_ptr;
323     Объявляет — SYMS_U32 dst_max = (SYMS_U32)(dst_opl - dst_ptr);
324     Объявляет — SYMS_U32 src_max = (SYMS_U32)(src_opl - src_ptr);
325     Объявляет — SYMS_U32 k_max0 = SYMS_ClampTop(32, dst_max);
326     Объявляет — SYMS_U32 k_max = SYMS_ClampTop(k_max0, src_max);
327     Цикл — for (SYMS_U32 k = 0; k < k_max; k += 1)
328       Если ((bits & 1) == 1)
329         Записывает в *dst_ptr значение *src_ptr
330         Обновляет src_ptr операцией += с 1
332       Иначе
333         Записывает в *dst_ptr значение SYMS_U32_MAX
335       Обновляет dst_ptr операцией += с 1
336       Обновляет bits операцией >>= с 1
339   Цикл — for (; dst_ptr < dst_opl; dst_ptr += 1)
340     Записывает в *dst_ptr значение SYMS_U32_MAX
343   Вызывает syms_arena_temp_end(temp)
347 Объявляет — SYMS_PdbChain **table = 0;
348 Объявляет — SYMS_B32 table_build_success = syms_true;
349 Если (unpacked_offsets != 0)
350   Записывает в table значение syms_push_array(arena, SYMS_PdbChain*, bucket_count + 1)
353   Объявляет — SYMS_MsfRange hash_record_range = syms_msf_sub_range(range, hash_record_array_off, header.hr_len);
354   Объявляет — SYMS_String8 hash_records = syms_msf_read_whole_range(scratch.arena, data, msf, hash_record_range);
355   Объявляет — SYMS_U32 entry_count = hash_records.size/sizeof(SYMS_PdbGsiHashRecord);
361   Объявляет — SYMS_U32 last_index = entry_count - 1;
362   Объявляет — SYMS_PdbGsiHashRecord *in_ptr = (SYMS_PdbGsiHashRecord*)(hash_records.str) + last_index;
363   Объявляет — SYMS_U32 prev_n = entry_count;
364   Цикл — for (SYMS_U32 i = bucket_count + 1; i > 0;)
365     Обновляет i операцией -= с 1
366     Объявляет — SYMS_PdbChain *table_ptr = 0;
367     Если (unpacked_offsets[i] != SYMS_U32_MAX)
368       Объявляет — SYMS_U32 n = unpacked_offsets[i]/sizeof(SYMS_PdbGsiHrOffsetCalc);
369       Если (n > prev_n)
370         Записывает в table_build_success значение syms_false
371         Выходит из ближайшего цикла или switch — break;
373       Объявляет — SYMS_U32 num_steps = prev_n - n;
374       Цикл — for (SYMS_U32 j = 0; j < num_steps; j += 1)
375         Объявляет — SYMS_PdbChain *bucket = syms_push_array(arena, SYMS_PdbChain, 1);
376         Записывает в bucket->next значение 0
377         Записывает в bucket->v значение in_ptr->off - 1
378         Вызывает SYMS_StackPush(table_ptr, bucket)
379         Обновляет in_ptr операцией -= с 1
381       Записывает в prev_n значение n
383     Записывает в table[i] значение table_ptr
388 Объявляет — SYMS_PdbGsiAccel result = {0};
389 Если (table_build_success)
390   Записывает в result.buckets значение table
391   Записывает в result.bucket_count значение bucket_count
395 Вызывает syms_release_scratch(scratch)
397 Вызывает SYMS_ProfEnd()
399 Возвращает (result)
```

<a id="sym-1579035"></a>

## syms_pdb_gsi_part_from_psi_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 403 · function

```
SYMS_API SYMS_MsfRange syms_pdb_gsi_part_from_psi_range(SYMS_MsfRange psi_range)
```

AST · строки 403–417

```
408 Ветка препроцессора — #if 0
410   Объявляет — SYMS_PdbPsiHeader header = {0};
411   Вызывает syms_msf_read_struct_in_range(data, accel, psi_range, 0, &header)
414 Объявляет — SYMS_MsfRange result = syms_msf_sub_range(psi_range, sizeof(SYMS_PdbPsiHeader), psi_range.size - sizeof(SYMS_PdbPsiHeader));
416 Возвращает (result)
```

<a id="sym-1579036"></a>

## syms_pdb_symbols_from_name

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 420 · function

```
SYMS_API SYMS_USIDList syms_pdb_symbols_from_name(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_PdbGsiAccel * gsi,SYMS_CvUnitAccel * unit,SYMS_String8 name)
```

AST · строки 420–473

```
422 Объявляет — SYMS_USIDList result = {0};
424 Если (gsi->bucket_count > 0)
426   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
429   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
432   Объявляет — SYMS_U32 name_hash = syms_pdb_hashV1(name);
433   Объявляет — SYMS_U32 bucket_index = name_hash%gsi->bucket_count;
436   Цикл — for (SYMS_PdbChain *bucket = gsi->buckets[bucket_index]; bucket != 0; bucket = bucket->next)
439     Объявляет — SYMS_U32 off = bucket->v;
440     Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, off);
441     Если (stub != 0 && syms_string_match(stub->name, name, 0))
442       Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
444       Объявляет — SYMS_UnitID uid = 0;
445       Объявляет — SYMS_SymbolID sid = 0;
446       Выбор ветви — switch (element.kind)
447         Ветка SYMS_CvSymKind_PROCREF
448         Ветка SYMS_CvSymKind_LPROCREF
449         Ветка SYMS_CvSymKind_DATAREF
451           Объявляет — SYMS_CvRef2 ref2 = {0};
452           Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &ref2)
453           Записывает в uid значение SYMS_PdbPseudoUnit_COUNT + ref2.imod
454           Записывает в sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Off, ref2.sym_off)
455           Выходит из ближайшего цикла или switch — break;
458       Если (uid != 0)
459         Объявляет — SYMS_USIDNode *chain = syms_push_array(arena, SYMS_USIDNode, 1);
460         Вызывает SYMS_QueuePush(result.first, result.last, chain)
461         Обновляет result.count операцией += с 1
462         Записывает в chain->usid.uid значение uid
463         Записывает в chain->usid.sid значение sid
469   Вызывает syms_release_scratch(scratch)
472 Возвращает (result)
```

<a id="sym-1579037"></a>

## syms_pdb_dbi_from_msf

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 481 · function

```
SYMS_API SYMS_PdbDbiAccel syms_pdb_dbi_from_msf(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

AST · строки 481–538

```
482 Вызывает SYMS_ProfBegin("syms_pdb_dbi_from_msf")
485 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, sn);
488 Объявляет — SYMS_PdbDbiHeader header = {0};
489 Вызывает syms_msf_read_struct_in_range(data, msf, range, 0, &header)
492 Объявляет — SYMS_PdbDbiAccel result = {0};
493 Если (header.sig == SYMS_PdbDbiHeaderSignature_V1)
495   Записывает в result.valid значение 1
496   Записывает в result.machine_type значение header.machine
497   Записывает в result.gsi_sn значение header.gsi_sn
498   Записывает в result.psi_sn значение header.psi_sn
499   Записывает в result.sym_sn значение header.sym_sn
502   Объявляет — SYMS_U64 range_size[SYMS_PdbDbiRange_COUNT];
503   Записывает в range_size[SYMS_PdbDbiRange_ModuleInfo] значение header.module_info_size
504   Записывает в range_size[SYMS_PdbDbiRange_SecCon] значение header.sec_con_size
505   Записывает в range_size[SYMS_PdbDbiRange_SecMap] значение header.sec_map_size
506   Записывает в range_size[SYMS_PdbDbiRange_FileInfo] значение header.file_info_size
507   Записывает в range_size[SYMS_PdbDbiRange_TSM] значение header.tsm_size
508   Записывает в range_size[SYMS_PdbDbiRange_EcInfo] значение header.ec_info_size
509   Записывает в range_size[SYMS_PdbDbiRange_DbgHeader] значение header.dbg_header_size
513   Объявляет — SYMS_U64 cursor = sizeof(header);
514   Объявляет — SYMS_U64 i = 0;
515   Цикл — for (; i < (SYMS_U64)(SYMS_PdbDbiRange_COUNT); i += 1)
516     Записывает в result.range_off[i] значение cursor
517     Обновляет cursor операцией += с range_size[i]
518     Записывает в cursor значение SYMS_ClampTop(cursor, range.size)
521   Записывает в result.range_off[i] значение cursor
528   Вызывает syms_memset(result.dbg_sn, 0xFF, sizeof(result.dbg_sn))
529   Объявляет — SYMS_MsfRange dbg_sub_range = syms_pdb_dbi_sub_range(&result, sn, SYMS_PdbDbiRange_DbgHeader);
530   Объявляет — SYMS_U64 read_size = SYMS_ClampTop(sizeof(result.dbg_sn), dbg_sub_range.size);
531   Вызывает syms_msf_read_in_range(data, msf, dbg_sub_range, 0, read_size, result.dbg_sn)
535 Вызывает SYMS_ProfEnd()
537 Возвращает (result)
```

<a id="sym-1579038"></a>

## syms_pdb_dbi_sub_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 541 · function

```
SYMS_API SYMS_MsfRange syms_pdb_dbi_sub_range(SYMS_PdbDbiAccel * dbi,SYMS_MsfStreamNumber sn,SYMS_PdbDbiRange n)
```

AST · строки 541–547

```
542 Объявляет — SYMS_MsfRange result = {0};
543 Записывает в result.sn значение sn
544 Записывает в result.off значение dbi->range_off[n]
545 Записывает в result.size значение dbi->range_off[n + 1] - result.off
546 Возвращает (result)
```

<a id="sym-1579039"></a>

## syms_pdb_dbi_stream

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 550 · function

```
SYMS_API SYMS_MsfRange syms_pdb_dbi_stream(SYMS_MsfAccel * msf,SYMS_PdbDbiAccel * dbi,SYMS_PdbDbiStream n)
```

AST · строки 550–553

```
551 Объявляет — SYMS_MsfRange result = syms_msf_range_from_sn(msf, dbi->dbg_sn[n]);
552 Возвращает (result)
```

<a id="sym-1579040"></a>

## syms_pdb_parse_info

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 556 · function

```
SYMS_API SYMS_PdbInfoTable syms_pdb_parse_info(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf)
```

AST · строки 556–649

```
557 Вызывает SYMS_ProfBegin("syms_pdb_parse_info")
560 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, SYMS_PdbFixedStream_PDB);
563 Объявляет — SYMS_PdbInfoHeader header = {0};
564 Вызывает syms_msf_read_struct_in_range(data, msf, range, 0, &header)
565 Объявляет — SYMS_U32 after_header_off = sizeof(header);
568 Объявляет — SYMS_PeGuid auth_guid = {0};
569 Объявляет — SYMS_U32 after_auth_guid_off = after_header_off;
570 Выбор ветви — switch (header.version)
571   Ветка SYMS_PdbVersion_VC70_DEP
572   Ветка SYMS_PdbVersion_VC70
573   Ветка SYMS_PdbVersion_VC80
574   Ветка SYMS_PdbVersion_VC110
575   Ветка SYMS_PdbVersion_VC140
577     Вызывает syms_msf_read_struct_in_range(data, msf, range, after_header_off, &auth_guid)
578     Записывает в after_auth_guid_off значение after_header_off + sizeof(auth_guid)
579     Выходит из ближайшего цикла или switch — break;
581   Ветка default
582     Выходит из ближайшего цикла или switch — break;
586 Объявляет — SYMS_U32 names_base_off = 0;
587 Объявляет — SYMS_U32 hash_table_count = 0;
588 Объявляет — SYMS_U32 hash_table_max = 0;
589 Объявляет — SYMS_U32 epilogue_base_off = 0;
591 Если (header.version != 0)
592   Объявляет — SYMS_U32 names_len_off = after_auth_guid_off;
594   Объявляет — SYMS_U32 names_len = 0;
595   Вызывает syms_msf_read_struct_in_range(data, msf, range, names_len_off, &names_len)
597   Записывает в names_base_off значение names_len_off + 4
599   Объявляет — SYMS_U32 hash_table_count_off = names_base_off + names_len;
600   Вызывает syms_msf_read_struct_in_range(data, msf, range, hash_table_count_off, &hash_table_count)
602   Объявляет — SYMS_U32 hash_table_max_off = hash_table_count_off + 4;
603   Вызывает syms_msf_read_struct_in_range(data, msf, range, hash_table_max_off, &hash_table_max)
605   Объявляет — SYMS_U32 num_present_words_off = hash_table_max_off + 4;
606   Объявляет — SYMS_U32 num_present_words = 0;
607   Вызывает syms_msf_read_struct_in_range(data, msf, range, num_present_words_off, &num_present_words)
609   Объявляет — SYMS_U32 present_words_array_off = num_present_words_off + 4;
611   Объявляет — SYMS_U32 num_deleted_words_off = present_words_array_off + num_present_words*sizeof(SYMS_U32);
612   Объявляет — SYMS_U32 num_deleted_words = 0;
613   Вызывает syms_msf_read_struct_in_range(data, msf, range, num_deleted_words_off, &num_deleted_words)
615   Объявляет — SYMS_U32 deleted_words_array_off = num_deleted_words_off + 4;
617   Записывает в epilogue_base_off значение deleted_words_array_off + num_deleted_words*sizeof(SYMS_U32)
621 Объявляет — SYMS_PdbInfoTable result = {0};
622 Если (hash_table_count > 0 && syms_msf_bounds_check_in_range(range, epilogue_base_off))
623   Объявляет — SYMS_U32 record_off = epilogue_base_off;
624   Цикл — for (SYMS_U32 i = 0; i < hash_table_count; i += 1, record_off += 8)
628     Объявляет — SYMS_U32 record[2];
629     Вызывает syms_msf_read_in_range(data, msf, range, record_off, 8, record)
630     Объявляет — SYMS_U32 relative_name_off = record[0];
631     Объявляет — SYMS_MsfStreamNumber sn = (SYMS_MsfStreamNumber)record[1];
634     Объявляет — SYMS_U32 name_off = names_base_off + relative_name_off;
635     Объявляет — SYMS_String8 name = syms_msf_read_zstring_in_range(arena, data, msf, range, name_off);
638     Объявляет — SYMS_PdbInfoSlot *slot = syms_push_array(arena, SYMS_PdbInfoSlot, 1);
639     Вызывает SYMS_QueuePush(result.first, result.last, slot)
640     Записывает в slot->string значение name
641     Записывает в slot->sn значение sn
644 Записывает в result.auth_guid значение auth_guid
646 Вызывает SYMS_ProfEnd()
648 Возвращает (result)
```

<a id="sym-1579041"></a>

## syms_pdb_named_stream_array

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 652 · function

```
SYMS_API SYMS_PdbNamedStreamArray syms_pdb_named_stream_array(SYMS_PdbInfoTable * table)
```

AST · строки 652–690

```
653 Вызывает SYMS_ProfBegin("syms_pdb_named_stream_array")
656 Операция — struct StreamNameIndexPair{ SYMS_PdbNamedStream index; SYMS_String8 name; }
660 Объявляет — struct StreamNameIndexPair pairs[] = { {SYMS_PdbNamedStream_HEADER_BLOCK, syms_str8_lit("/src/headerblock")}, {SYMS_PdbNamedStream_STRTABLE , syms_str8_lit("/names")}, {SYMS_PdbNamedStream_LINK_INFO , syms_str8_lit("/LinkInfo")}, };
667 Объявляет — SYMS_PdbNamedStreamArray result = {0};
668 Объявляет — struct StreamNameIndexPair *p = pairs;
669 Цикл — for (SYMS_U64 i = 0; i < SYMS_ARRAY_SIZE(pairs); i += 1, p += 1)
670   Объявляет — SYMS_String8 name = p->name;
672   Объявляет — SYMS_PdbInfoSlot *matching_slot = 0;
673   Цикл — for (SYMS_PdbInfoSlot *slot = table->first; slot != 0; slot = slot->next)
676     Если (syms_string_match(name, slot->string, 0))
677       Записывает в matching_slot значение slot
678       Выходит из ближайшего цикла или switch — break;
682   Если (matching_slot != 0)
683     Записывает в result.sn[p->index] значение matching_slot->sn
687 Вызывает SYMS_ProfEnd()
689 Возвращает (result)
```

<a id="sym-1579042"></a>

## syms_pdb_dbi_parse_strtbl

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 693 · function

```
SYMS_API SYMS_PdbStrtblAccel syms_pdb_dbi_parse_strtbl(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

AST · строки 693–731

```
694 Вызывает SYMS_ProfBegin("syms_pdb_dbi_parse_strtbl")
697 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, sn);
700 Объявляет — SYMS_PdbDbiStrTableHeader header = {0};
701 Вызывает syms_msf_read_struct_in_range(data, msf, range, 0, &header)
704 Объявляет — SYMS_PdbStrtblAccel result = {0};
705 Если (header.magic == SYMS_PdbDbiStrTableHeader_MAGIC && header.version == 1)
706   Объявляет — SYMS_U32 strblock_size_off = sizeof(header);
707   Объявляет — SYMS_U32 strblock_size = 0;
708   Вызывает syms_msf_read_struct_in_range(data, msf, range, strblock_size_off, &strblock_size)
709   Объявляет — SYMS_U32 strblock_off = strblock_size_off + 4;
711   Объявляет — SYMS_U32 bucket_count_off = strblock_off + strblock_size;
712   Объявляет — SYMS_U32 bucket_count = 0;
713   Вызывает syms_msf_read_struct_in_range(data, msf, range, bucket_count_off, &bucket_count)
715   Объявляет — SYMS_U32 bucket_array_off = bucket_count_off + 4;
716   Объявляет — SYMS_U32 bucket_array_size = bucket_count*sizeof(SYMS_PdbStringIndex);
718   Если (syms_msf_bounds_check_in_range(range, bucket_array_off + bucket_array_size))
719     Записывает в result.bucket_count значение bucket_count
720     Записывает в result.sn значение sn
721     Записывает в result.strblock.min значение range.off + strblock_off
722     Записывает в result.strblock.max значение result.strblock.min + strblock_size
723     Записывает в result.buckets.min значение range.off + bucket_array_off
724     Записывает в result.buckets.max значение result.buckets.min + bucket_array_size
728 Вызывает SYMS_ProfEnd()
730 Возвращает (result)
```

<a id="sym-1579043"></a>

## syms_pdb_strtbl_string_from_off

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 737 · function

```
SYMS_API SYMS_String8 syms_pdb_strtbl_string_from_off(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_U32 off)
```

AST · строки 737–749

```
739 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
740 Объявляет — SYMS_PdbStrtblAccel *strtbl = &dbg->strtbl;
743 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, strtbl->sn);
744 Объявляет — SYMS_MsfRange str_range = syms_msf_sub_range_from_off_range(range, strtbl->strblock);
747 Объявляет — SYMS_String8 result = syms_msf_read_zstring_in_range(arena, data, msf, str_range, off);
748 Возвращает (result)
```

<a id="sym-1579044"></a>

## syms_pdb_strtbl_string_from_index

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 752 · function

```
SYMS_API SYMS_String8 syms_pdb_strtbl_string_from_index(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbStringIndex n)
```

AST · строки 752–778

```
755 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
756 Объявляет — SYMS_PdbStrtblAccel *strtbl = &dbg->strtbl;
758 Объявляет — SYMS_String8 result = {0};
759 Если (n < strtbl->bucket_count)
761   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, strtbl->sn);
762   Объявляет — SYMS_MsfRange bkt_range = syms_msf_sub_range_from_off_range(range, strtbl->buckets);
765   Объявляет — SYMS_U32 offset_off = n*4;
766   Объявляет — SYMS_U32 offset = 0;
767   Если (syms_msf_read_struct_in_range(data, msf, bkt_range, offset_off, &offset))
770     Объявляет — SYMS_MsfRange str_range = syms_msf_sub_range_from_off_range(range, strtbl->strblock);
773     Записывает в result значение syms_msf_read_zstring_in_range(arena, data, msf, str_range, offset)
777 Возвращает (result)
```

<a id="sym-1579045"></a>

## syms_pdb_file_accel_from_data

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 784 · function

```
SYMS_API SYMS_PdbFileAccel * syms_pdb_file_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

AST · строки 784–793

```
785 Объявляет — SYMS_PdbFileAccel *result = (SYMS_PdbFileAccel*)&syms_format_nil;
786 Объявляет — SYMS_MsfAccel *msf = syms_msf_accel_from_data(arena, data);
787 Если (msf != 0)
788   Записывает в result значение syms_push_array(arena, SYMS_PdbFileAccel, 1)
789   Записывает в result->format значение SYMS_FileFormat_PDB
790   Записывает в result->msf значение msf
792 Возвращает (result)
```

<a id="sym-1579046"></a>

## syms_pdb_dbg_accel_from_file

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 796 · function

```
SYMS_API SYMS_PdbDbgAccel * syms_pdb_dbg_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbFileAccel * file)
```

AST · строки 796–868

```
798 Объявляет — SYMS_MsfAccel *msf = file->msf;
801 Объявляет — SYMS_PdbDbgAccel *result = (SYMS_PdbDbgAccel*)&syms_format_nil;
804 Объявляет — SYMS_PdbDbiAccel dbi = syms_pdb_dbi_from_msf(data, msf, SYMS_PdbFixedStream_DBI);
805 Если (dbi.valid)
808   Объявляет — SYMS_MsfAccel *dbg_msf = syms_msf_deep_copy(arena, msf);
811   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
812   Объявляет — SYMS_PdbInfoTable info_table = syms_pdb_parse_info(scratch.arena, data, msf);
815   Объявляет — SYMS_MsfRange gsi_range = syms_msf_range_from_sn(msf, dbi.gsi_sn);
816   Объявляет — SYMS_MsfRange psi_range = syms_msf_range_from_sn(msf, dbi.psi_sn);
817   Объявляет — SYMS_MsfRange gsi_part_psi_range = syms_pdb_gsi_part_from_psi_range(psi_range);
820   Объявляет — SYMS_MsfRange section_data_range = syms_pdb_dbi_stream(msf, &dbi, SYMS_PdbDbiStream_SECTION_HEADER);
823   Объявляет — SYMS_U64Array section_voff_array = {0};
826   Объявляет — SYMS_U64 sec_count = section_data_range.size/sizeof(SYMS_CoffSectionHeader);
827   Объявляет — SYMS_CoffSectionHeader *sec_hdrs = syms_push_array(scratch.arena, SYMS_CoffSectionHeader, sec_count);
828   Вызывает syms_msf_read_in_range(data, msf, section_data_range, 0, sec_count*sizeof(*sec_hdrs), sec_hdrs)
831   Записывает в section_voff_array значение syms_pecoff_voff_array_from_coff_hdr_array(arena, sec_hdrs, sec_count)
836   Записывает в result значение syms_push_array(arena, SYMS_PdbDbgAccel, 1)
837   Записывает в result->format значение SYMS_FileFormat_PDB
840   Записывает в result->msf значение dbg_msf
843   Записывает в result->dbi значение dbi
844   Записывает в result->named значение syms_pdb_named_stream_array(&info_table)
845   Записывает в result->strtbl значение syms_pdb_dbi_parse_strtbl(arena, data, msf, result->named.sn[SYMS_PdbNamedStream_STRTABLE])
846   Записывает в result->tpi значение syms_pdb_tpi_accel_from_sn(arena, data, msf, SYMS_PdbFixedStream_TPI)
847   Записывает в result->ipi значение syms_pdb_tpi_accel_from_sn(arena, data, msf, SYMS_PdbFixedStream_IPI)
848   Записывает в result->gsi значение syms_pdb_gsi_accel_from_range(arena, data, msf, gsi_range)
849   Записывает в result->psi значение syms_pdb_gsi_accel_from_range(arena, data, msf, gsi_part_psi_range)
850   Записывает в result->auth_guid значение info_table.auth_guid
853   Записывает в result->arch значение syms_arch_from_coff_machine_type(dbi.machine_type)
856   Записывает в result->type_uid значение SYMS_PdbPseudoUnit_TPI
859   Записывает в result->section_data_range значение section_data_range
860   Записывает в result->section_voffs значение section_voff_array.u64
861   Записывает в result->section_count значение section_voff_array.count
865   Вызывает syms_release_scratch(scratch)
867 Возвращает (result)
```

<a id="sym-1579047"></a>

## syms_pdb_arch_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 875 · function

```
SYMS_API SYMS_Arch syms_pdb_arch_from_dbg(SYMS_PdbDbgAccel * dbg)
```

AST · строки 875–878

```
876 Объявляет — SYMS_Arch result = dbg->arch;
877 Возвращает (result)
```

<a id="sym-1579048"></a>

## syms_pdb_ext_match_key_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 885 · function

```
SYMS_API SYMS_ExtMatchKey syms_pdb_ext_match_key_from_dbg(SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST · строки 885–889

```
886 Объявляет — SYMS_ExtMatchKey result = {0};
887 Вызывает syms_memmove(&result, &dbg->auth_guid, sizeof(dbg->auth_guid))
888 Возвращает (result)
```

<a id="sym-1579049"></a>

## syms_pdb_coff_section

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 898 · function

```
SYMS_API SYMS_CoffSectionHeader syms_pdb_coff_section(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_U64 n)
```

AST · строки 898–906

```
899 Объявляет — SYMS_CoffSectionHeader result = {0};
900 Если (1 <= n)
901   Объявляет — SYMS_MsfRange range = dbg->section_data_range;
902   Объявляет — SYMS_U64 off = (n - 1)*sizeof(SYMS_CoffSectionHeader);
903   Вызывает syms_msf_read_struct_in_range(data, dbg->msf, range, off, &result)
905 Возвращает (result)
```

<a id="sym-1579050"></a>

## syms_pdb_voff_from_section_n

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 909 · function

```
SYMS_API SYMS_U64 syms_pdb_voff_from_section_n(SYMS_PdbDbgAccel * dbg,SYMS_U64 n)
```

AST · строки 909–915

```
910 Объявляет — SYMS_U64 result = 0;
911 Если (1 <= n && n <= dbg->section_count)
912   Записывает в result значение dbg->section_voffs[n - 1]
914 Возвращает (result)
```

<a id="sym-1579051"></a>

## syms_pdb_sec_info_array_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 920 · function

```
SYMS_API SYMS_SecInfoArray syms_pdb_sec_info_array_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST · строки 920–926

```
922 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
923 Объявляет — SYMS_MsfRange range = dbg->section_data_range;
924 Объявляет — SYMS_SecInfoArray result = syms_cv_sec_info_array_from_bin(arena, data, msf, range);
925 Возвращает (result)
```

<a id="sym-1579052"></a>

## syms_pdb_comp_unit_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 934 · function

```
SYMS_API SYMS_PdbCompUnit * syms_pdb_comp_unit_from_id(SYMS_PdbUnitSetAccel * accel,SYMS_UnitID id)
```

AST · строки 934–943

```
935 Объявляет — SYMS_PdbCompUnit *result = 0;
936 Если (SYMS_PdbPseudoUnit_FIRST_COMP_UNIT <= id)
937   Объявляет — SYMS_U64 index = id - SYMS_PdbPseudoUnit_FIRST_COMP_UNIT;
938   Если (index < accel->comp_count)
939     Записывает в result значение accel->comp_units[index]
942 Возвращает (result)
```

<a id="sym-1579053"></a>

## syms_pdb_msf_range_from_comp_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 946 · function

```
SYMS_API SYMS_MsfRange syms_pdb_msf_range_from_comp_unit(SYMS_PdbCompUnit * unit,SYMS_PdbCompUnitRange n)
```

AST · строки 946–952

```
947 Объявляет — SYMS_MsfRange result = {0};
948 Записывает в result.sn значение unit->sn
949 Записывает в result.off значение unit->range_off[n]
950 Записывает в result.size значение unit->range_off[n + 1] - result.off
951 Возвращает (result)
```

<a id="sym-1579054"></a>

## syms_pdb_unit_set_accel_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 957 · function

```
SYMS_API SYMS_PdbUnitSetAccel * syms_pdb_unit_set_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST с фрагментами · строки 957–1069

```
959 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
960 Объявляет — SYMS_PdbDbiAccel *dbi = &dbg->dbi;
963 Объявляет — SYMS_PdbCompUnitNode *first = 0;
964 Объявляет — SYMS_PdbCompUnitNode *last = 0;
965 Объявляет — SYMS_U64 count = 0;
969 Объявляет — SYMS_MsfRange range = syms_pdb_dbi_sub_range(dbi, SYMS_PdbFixedStream_DBI, SYMS_PdbDbiRange_ModuleInfo);
972 Объявляет — SYMS_U64 off = 0;
973 Цикл — for (;;)
975   Если (off >= range.size)
976     Выходит из ближайшего цикла или switch — break;
980   Объявляет — SYMS_B32 got_comp_unit = syms_false;
981   Объявляет — SYMS_PdbCompUnit comp_unit = {0};
982   Объявляет — SYMS_U32 next_comp_unit_off = 0;
984   Объявляет — SYMS_PdbDbiCompUnitHeader header = {0};
985   Если (syms_msf_read_struct_in_range(data, msf, range, off, &header))
986     Записывает в got_comp_unit значение syms_true
989     Объявляет — SYMS_U32 name_off = off + sizeof(header);
990     Объявляет — SYMS_String8 name = syms_msf_read_zstring_in_range(arena, data, msf, range, name_off);
992     Объявляет — SYMS_U32 name2_off = name_off + name.size + 1;
993     Объявляет — SYMS_String8 name2 = syms_msf_read_zstring_in_range(arena, data, msf, range, name2_off);
995     Объявляет — SYMS_U32 after_name2_off = name2_off + name2.size + 1;
996     Записывает в next_comp_unit_off значение (after_name2_off + 3)&~3
999     Объявляет — SYMS_MsfStreamInfo stream_info = syms_msf_stream_info_from_sn(msf, header.sn);
1000     Объявляет — SYMS_U64 stream_size = stream_info.size;
1003     Объявляет — SYMS_U64 range_size[SYMS_PdbCompUnitRange_COUNT];
1004     Записывает в range_size[SYMS_PdbCompUnitRange_Symbols] значение header.symbol_bytes
1005     Записывает в range_size[SYMS_PdbCompUnitRange_C11] значение header.c11_lines_size
1006     Записывает в range_size[SYMS_PdbCompUnitRange_C13] значение header.c13_lines_size
1010     Объявляет — SYMS_U64 cursor = 0;
1011     Объявляет — SYMS_U64 i = 0;
1012     Цикл — for (; i < (SYMS_U64)(SYMS_PdbCompUnitRange_COUNT); i += 1)
1013       Записывает в comp_unit.range_off[i] значение cursor
1014       Обновляет cursor операцией += с range_size[i]
1015       Записывает в cursor значение SYMS_ClampTop(cursor, stream_size)
1018     Записывает в comp_unit.range_off[i] значение cursor
1022     Если (range_size[SYMS_PdbCompUnitRange_Symbols] > 4)
1023       Обновляет comp_unit.range_off[0] операцией += с 4
1027     Записывает в comp_unit.sn значение header.sn
1028     Записывает в comp_unit.src_file значение header.src_file
1029     Записывает в comp_unit.pdb_file значение header.pdb_file
1031     Записывает в comp_unit.group_name значение name
1032     Записывает в comp_unit.obj_name значение name2
1036   Если (!got_comp_unit)
1037     Выходит из ближайшего цикла или switch — break;
1041   Объявляет — SYMS_PdbCompUnitNode *node = syms_push_array(arena, SYMS_PdbCompUnitNode, 1);
1042   Вызывает SYMS_QueuePush(first, last, node)
1043   Обновляет count операцией += с 1
1044   Вызывает syms_memmove(&node->comp_unit, &comp_unit, sizeof(comp_unit))
1047   Записывает в off значение next_comp_unit_off
1052 Объявляет — SYMS_PdbCompUnit **comp_units = syms_push_array(arena, SYMS_PdbCompUnit*, count);
1054 Объявляет — SYMS_PdbCompUnit **comp_unit_ptr = comp_units;
1055 Цикл — for (SYMS_PdbCompUnitNode *node = first; node != 0; node = node->next, comp_unit_ptr += 1)
1058   Записывает в *comp_unit_ptr значение &node->comp_unit
1063 Объявляет — SYMS_PdbUnitSetAccel *result = syms_push_array(arena, SYMS_PdbUnitSetAccel, 1);
1064 Записывает в result->format значение SYMS_FileFormat_PDB
1065 Записывает в result->comp_units значение comp_units
1066 Записывает в result->comp_count значение count
1068 Возвращает (result)
```

<a id="sym-1579055"></a>

## syms_pdb_unit_count_from_set

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1072 · function

```
SYMS_API SYMS_U64 syms_pdb_unit_count_from_set(SYMS_PdbUnitSetAccel * unit_set)
```

AST · строки 1072–1075

```
1073 Объявляет — SYMS_U64 result = unit_set->comp_count + SYMS_PdbPseudoUnit_COUNT;
1074 Возвращает (result)
```

<a id="sym-1579056"></a>

## syms_pdb_unit_info_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1078 · function

```
SYMS_API SYMS_UnitInfo syms_pdb_unit_info_from_uid(SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 1078–1108

```
1079 Объявляет — SYMS_UnitInfo result = {0};
1083 Выбор ветви — switch (uid)
1084   Ветка SYMS_PdbPseudoUnit_SYM
1086     Записывает в result.features значение (SYMS_UnitFeature_StaticVariables| SYMS_UnitFeature_ExternVariables| SYMS_UnitFeature_FunctionStubs)
1089     Выходит из ближайшего цикла или switch — break;
1091   Ветка SYMS_PdbPseudoUnit_TPI
1093     Записывает в result.features значение SYMS_UnitFeature_Types
1094     Выходит из ближайшего цикла или switch — break;
1096   Ветка default
1098     Объявляет — SYMS_PdbCompUnit *unit = syms_pdb_comp_unit_from_id(unit_set, uid);
1099     Если (unit != 0)
1100       Записывает в result.features значение (SYMS_UnitFeature_CompilationUnit| SYMS_UnitFeature_StaticVariables| SYMS_UnitFeature_Functions)
1104     Выходит из ближайшего цикла или switch — break;
1107 Возвращает (result)
```

<a id="sym-1579057"></a>

## syms_pdb_unit_names_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1111 · function

```
SYMS_API SYMS_UnitNames syms_pdb_unit_names_from_uid(SYMS_Arena * arena,SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 1111–1120

```
1112 Объявляет — SYMS_UnitNames result = {0};
1114 Объявляет — SYMS_PdbCompUnit *unit = syms_pdb_comp_unit_from_id(unit_set, uid);
1115 Если (unit != 0)
1116   Записывает в result.object_file значение syms_push_string_copy(arena, unit->group_name)
1117   Записывает в result.archive_file значение syms_push_string_copy(arena, unit->obj_name)
1119 Возвращает (result)
```

<a id="sym-1579058"></a>

## syms_pdb_unit_ranges_from_set

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1123 · function

```
SYMS_API SYMS_UnitRangeArray syms_pdb_unit_ranges_from_set(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * unit_set)
```

AST · строки 1123–1208

```
1125 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
1128 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1129 Объявляет — SYMS_PdbDbiAccel *dbi = &dbg->dbi;
1132 Объявляет — SYMS_U64 range_count = 0;
1133 Объявляет — SYMS_UnitRange *ranges = 0;
1136 Объявляет — SYMS_MsfRange range = syms_pdb_dbi_sub_range(dbi, SYMS_PdbFixedStream_DBI, SYMS_PdbDbiRange_SecCon);
1139 Объявляет — SYMS_PdbDbiSectionContribVersion version = 0;
1140 Вызывает syms_msf_read_struct_in_range(data, msf, range, 0, &version)
1143 Объявляет — SYMS_U32 item_size = 0;
1144 Объявляет — SYMS_U32 array_off = 0;
1145 Выбор ветви — switch (version)
1146   Ветка default
1149     Записывает в version значение 0
1150     Записывает в item_size значение sizeof(SYMS_PdbDbiSectionContrib40)
1151     Выходит из ближайшего цикла или switch — break;
1152   Ветка SYMS_PdbDbiSectionContribVersion_1
1154     Записывает в item_size значение sizeof(SYMS_PdbDbiSectionContrib)
1155     Записывает в array_off значение sizeof(version)
1156     Выходит из ближайшего цикла или switch — break;
1157   Ветка SYMS_PdbDbiSectionContribVersion_2
1159     Записывает в item_size значение sizeof(SYMS_PdbDbiSectionContrib2)
1160     Записывает в array_off значение sizeof(version)
1161     Выходит из ближайшего цикла или switch — break;
1165 Объявляет — SYMS_U64 max_count = (range.size - array_off)/item_size;
1166 Записывает в ranges значение syms_push_array(arena, SYMS_UnitRange, max_count)
1169 Объявляет — SYMS_MsfRange sub_range = syms_msf_sub_range(range, array_off, range.size - array_off);
1170 Объявляет — SYMS_String8 contrib_data = syms_msf_read_whole_range(scratch.arena, data, msf, sub_range);
1173 Объявляет — SYMS_U64 section_count = dbg->section_count;
1174 Объявляет — SYMS_U64 *section_voffs = dbg->section_voffs;
1178 Объявляет — SYMS_UnitRange *unit_range = ranges;
1179 Объявляет — SYMS_UnitRange *opl = ranges + max_count;
1180 Объявляет — SYMS_U8 *ptr = contrib_data.str;
1181 Объявляет — SYMS_U8 *ptr_opl = contrib_data.str + contrib_data.size;
1182 Цикл — for (; ptr < ptr_opl; ptr += item_size)
1183   Объявляет — SYMS_PdbDbiSectionContrib40 *sc = (SYMS_PdbDbiSectionContrib40*)ptr;
1184   Если (sc->size > 0 && 1 <= sc->sec && sc->sec <= section_count)
1186     Объявляет — SYMS_U64 section_voff = section_voffs[sc->sec - 1];
1187     Объявляет — SYMS_U64 min = section_voff + sc->sec_off;
1190     Записывает в unit_range->vrange.min значение min
1191     Записывает в unit_range->vrange.max значение min + sc->size
1192     Записывает в unit_range->uid значение sc->mod + SYMS_PdbPseudoUnit_FIRST_COMP_UNIT
1193     Обновляет unit_range операцией += с 1
1197 Записывает в range_count значение (SYMS_U64)(unit_range - ranges)
1199 Вызывает syms_arena_put_back(arena, sizeof(SYMS_UnitRange)*(max_count - range_count))
1203 Вызывает syms_release_scratch(scratch)
1206 Объявляет — SYMS_UnitRangeArray result = {ranges, range_count};
1207 Возвращает (result)
```

<a id="sym-1579059"></a>

## syms_pdb_pub_sym_accel_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1216 · function

```
SYMS_API SYMS_CvUnitAccel * syms_pdb_pub_sym_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST · строки 1216–1230

```
1217 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1218 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, dbg->dbi.sym_sn);
1219 Объявляет — SYMS_U64Range r = {range.off, range.off + range.size};
1220 Объявляет — SYMS_U64RangeArray range_array = {&r, 1};
1222 Объявляет — SYMS_CvSymConsParams params = {SYMS_FileFormat_Null};
1223 Записывает в params.format значение SYMS_FileFormat_PDB
1224 Записывает в params.uid значение SYMS_PdbPseudoUnit_SYM
1225 Записывает в params.align значение SYMS_CV_SYMBOL_ALIGN_IN_PDB
1227 Объявляет — SYMS_CvUnitAccel *result = syms_cv_sym_unit_from_ranges(arena, data, msf, range.sn, range_array, &params);
1229 Возвращает (result)
```

<a id="sym-1579060"></a>

## syms_pdb_leaf_accel_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1235 · function

```
SYMS_API SYMS_CvUnitAccel * syms_pdb_leaf_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_UnitID uid)
```

AST · строки 1235–1255

```
1238 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1239 Объявляет — SYMS_PdbTpiAccel *tpi = &dbg->tpi;
1240 Объявляет — SYMS_MsfRange msf_range = syms_pdb_tpi_range(msf, tpi);
1241 Объявляет — SYMS_U64Range range = {msf_range.off, msf_range.off + msf_range.size};
1244 Объявляет — SYMS_CvLeafConsParams params = {SYMS_FileFormat_Null};
1245 Записывает в params.format значение dbg->format
1246 Записывает в params.uid значение uid
1247 Записывает в params.first_ti значение tpi->first_ti
1248 Записывает в params.align значение 4
1251 Объявляет — SYMS_CvUnitAccel *result = syms_cv_leaf_unit_from_range(arena, data, msf, msf_range.sn, range, &params);
1254 Возвращает (result)
```

<a id="sym-1579061"></a>

## syms_pdb_unit_accel_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1260 · function

```
SYMS_API SYMS_CvUnitAccel * syms_pdb_unit_accel_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 1260–1295

```
1263 Объявляет — SYMS_CvUnitAccel *result = (SYMS_CvUnitAccel*)&syms_format_nil;
1265 Выбор ветви — switch (uid)
1266   Ветка SYMS_PdbPseudoUnit_SYM
1268     Записывает в result значение syms_pdb_pub_sym_accel_from_dbg(arena, data, dbg)
1269     Выходит из ближайшего цикла или switch — break;
1271   Ветка SYMS_PdbPseudoUnit_TPI
1273     Записывает в result значение syms_pdb_leaf_accel_from_dbg(arena, data, dbg, uid)
1274     Выходит из ближайшего цикла или switch — break;
1276   Ветка default
1278     Объявляет — SYMS_PdbCompUnit *unit = syms_pdb_comp_unit_from_id(unit_set, uid);
1279     Если (unit != 0)
1280       Объявляет — SYMS_MsfRange range = syms_pdb_msf_range_from_comp_unit(unit, SYMS_PdbCompUnitRange_Symbols);
1281       Объявляет — SYMS_U64Range r = {range.off, range.off + range.size};
1282       Объявляет — SYMS_U64RangeArray range_array = {&r, 1};
1284       Объявляет — SYMS_CvSymConsParams params = {SYMS_FileFormat_Null};
1285       Записывает в params.format значение SYMS_FileFormat_PDB
1286       Записывает в params.uid значение SYMS_PdbPseudoUnit_SYM
1287       Записывает в params.align значение SYMS_CV_SYMBOL_ALIGN_IN_PDB
1289       Записывает в result значение syms_cv_sym_unit_from_ranges(arena, data, dbg->msf, range.sn, range_array, &params)
1291     Выходит из ближайшего цикла или switch — break;
1294 Возвращает (result)
```

<a id="sym-1579062"></a>

## syms_pdb_tls_var_uid_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1298 · function

```
SYMS_API SYMS_UnitID syms_pdb_tls_var_uid_from_dbg(SYMS_PdbDbgAccel * dbg)
```

AST · строки 1298–1303

```
1302 Возвращает (SYMS_PdbPseudoUnit_SYM)
```

<a id="sym-1579063"></a>

## syms_pdb_tls_var_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1306 · function

```
SYMS_API SYMS_SymbolIDArray syms_pdb_tls_var_sid_array_from_unit(SYMS_Arena * arena,SYMS_CvUnitAccel * thread_unit)
```

AST · строки 1306–1328

```
1307 Объявляет — SYMS_SymbolIDArray result = {0};
1308 Если (!thread_unit->leaf_set)
1311   Объявляет — SYMS_U64 count = thread_unit->tls_var_count;
1312   Объявляет — SYMS_SymbolID *ids = syms_push_array(arena, SYMS_SymbolID, count);
1315   Объявляет — SYMS_SymbolID *id_ptr = ids;
1316   Объявляет — SYMS_CvStub **stub_ptr = thread_unit->tls_var_stubs;
1317   Объявляет — SYMS_CvStub **opl = stub_ptr + count;
1318   Цикл — for (; stub_ptr < opl; id_ptr += 1, stub_ptr += 1)
1319     Записывает в *id_ptr значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Off, (**stub_ptr).off)
1323   Записывает в result.count значение count
1324   Записывает в result.ids значение ids
1327 Возвращает (result)
```

<a id="sym-1579064"></a>

## syms_pdb_symbol_count_from_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1331 · function

```
SYMS_API SYMS_U64 syms_pdb_symbol_count_from_unit(SYMS_CvUnitAccel * unit)
```

AST · строки 1331–1334

```
1332 Объявляет — SYMS_U64 result = unit->top_count;
1333 Возвращает (result)
```

<a id="sym-1579065"></a>

## syms_pdb_symbol_kind_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1337 · function

```
SYMS_API SYMS_SymbolKind syms_pdb_symbol_kind_from_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1337–1341

```
1339 Объявляет — SYMS_SymbolKind result = syms_cv_symbol_kind_from_sid(data, dbg->msf, unit, sid);
1340 Возвращает (result)
```

<a id="sym-1579066"></a>

## syms_pdb_type_info_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1344 · function

```
SYMS_API SYMS_TypeInfo syms_pdb_type_info_from_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1344–1412

```
1346 Объявляет — SYMS_TypeInfo result = {SYMS_TypeKind_Null};
1347 Если (unit->leaf_set)
1349   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1350   Объявляет — SYMS_UnitID uid = unit->uid;
1353   Записывает в result значение syms_cv_type_info_from_sid(data, msf, unit, sid)
1356   Если (SYMS_ID_u32_0(sid) == SYMS_CvSymbolIDKind_Index)
1357     Объявляет — SYMS_CvTypeIndex ti = SYMS_ID_u32_1(sid);
1359     Объявляет — SYMS_PdbTpiAccel *ipi = &dbg->ipi;
1360     Объявляет — SYMS_MsfRange ipi_range = syms_msf_range_from_sn(msf, ipi->type_sn);
1362     Если (ipi->bucket_count > 0)
1365       Объявляет — SYMS_String8 id_data = {(SYMS_U8*)&ti, sizeof(ti)};
1366       Объявляет — SYMS_U32 ti_hash = syms_pdb_hashV1(id_data);
1367       Объявляет — SYMS_U32 bucket_index = ti_hash%ipi->bucket_count;
1370       Цикл — for (SYMS_PdbChain *bucket = ipi->buckets[bucket_index]; bucket != 0; bucket = bucket->next)
1373         Объявляет — SYMS_CvItemId item_id = bucket->v;
1374         Объявляет — SYMS_U32 item_off = syms_pdb_tpi_off_from_ti(data, msf, ipi, item_id);
1376         Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, ipi_range, item_off, 1);
1377         Выбор ветви — switch (element.kind)
1378           Ветка default
1378             Выходит из ближайшего цикла или switch — break;
1380           Ветка SYMS_CvLeaf_UDT_MOD_SRC_LINE
1384             Вызывает SYMS_ASSERT_PARANOID(!"not implemented")
1385             Ветка препроцессора — #if 0
1386               Объявляет — SYMS_CvLeafModSrcLine mod_src_line = {0};
1387               Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &mod_src_line))
1390             Выходит из ближайшего цикла или switch — break;
1392           Ветка SYMS_CvLeaf_UDT_SRC_LINE
1394             Объявляет — SYMS_CvLeafUDTSrcLine udt_src_line = {0};
1395             Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &udt_src_line))
1396               Если (udt_src_line.udt_itype == ti)
1397                 Записывает в result.src_coord.file_id значение SYMS_ID_u32_u32(SYMS_CvFileIDKind_IPIStringID, udt_src_line.src)
1398                 Записывает в result.src_coord.line значение udt_src_line.ln
1399                 Переходит к метке — goto dbl_break;
1402             Выходит из ближайшего цикла или switch — break;
1406       Операция — dbl_break:;
1411 Возвращает (result)
```

<a id="sym-1579067"></a>

## syms_pdb_const_info_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1415 · function

```
SYMS_API SYMS_ConstInfo syms_pdb_const_info_from_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1415–1419

```
1417 Объявляет — SYMS_ConstInfo result = syms_cv_const_info_from_sid(data, dbg->msf, unit, sid);
1418 Возвращает (result)
```

<a id="sym-1579068"></a>

## syms_pdb_sym_type_from_var_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1428 · function

```
SYMS_API SYMS_USID syms_pdb_sym_type_from_var_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 1428–1490

```
1431 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1434 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
1435 Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(id));
1438 Объявляет — SYMS_UnitID type_uid = dbg->type_uid;
1441 Объявляет — SYMS_USID result = {0};
1444 Если (stub != 0)
1445   Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
1446   Выбор ветви — switch (element.kind)
1447     Ветка default
1447       Выходит из ближайшего цикла или switch — break;
1449     Ветка SYMS_CvSymKind_LDATA32
1450     Ветка SYMS_CvSymKind_GDATA32
1452       Объявляет — SYMS_CvData32 data32 = {0};
1453       Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &data32)
1455       Записывает в result.uid значение type_uid
1456       Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, data32.itype)
1457       Выходит из ближайшего цикла или switch — break;
1459     Ветка SYMS_CvSymKind_LOCAL
1461       Объявляет — SYMS_CvLocal loc = {0};
1462       Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &loc)
1464       Записывает в result.uid значение type_uid
1465       Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, loc.itype)
1466       Выходит из ближайшего цикла или switch — break;
1468     Ветка SYMS_CvSymKind_REGREL32
1470       Объявляет — SYMS_CvRegrel32 regrel32 = {0};
1471       Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &regrel32)
1473       Записывает в result.uid значение type_uid
1474       Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, regrel32.itype)
1475       Выходит из ближайшего цикла или switch — break;
1477     Ветка SYMS_CvSymKind_LTHREAD32
1478     Ветка SYMS_CvSymKind_GTHREAD32
1480       Объявляет — SYMS_CvThread32 thread32 = {0};
1481       Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &thread32)
1483       Записывает в result.uid значение type_uid
1484       Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, thread32.itype)
1485       Выходит из ближайшего цикла или switch — break;
1489 Возвращает (result)
```

<a id="sym-1579069"></a>

## syms_pdb_sym_voff_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1494 · function

```
SYMS_API SYMS_U64 syms_pdb_sym_voff_from_var_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1494–1524

```
1497 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1500 Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
1501 Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(sid));
1504 Объявляет — SYMS_U64 result = 0;
1507 Если (stub != 0)
1508   Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
1509   Выбор ветви — switch (element.kind)
1510     Ветка default
1510       Выходит из ближайшего цикла или switch — break;
1512     Ветка SYMS_CvSymKind_LDATA32
1513     Ветка SYMS_CvSymKind_GDATA32
1515       Объявляет — SYMS_CvData32 data32 = {0};
1516       Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &data32)
1517       Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, data32.sec);
1518       Записывает в result значение section_voff + data32.sec_off
1519       Выходит из ближайшего цикла или switch — break;
1523 Возвращает (result)
```

<a id="sym-1579070"></a>

## syms_pdb_reg_section_from_x86_reg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1527 · function

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_x86_reg(SYMS_CvReg cv_reg)
```

AST · строки 1527–1539

```
1528 Объявляет — SYMS_RegSection result = {0};
1529 Если (cv_reg < SYMS_ARRAY_SIZE(syms_reg_slices_X86))
1530   Объявляет — SYMS_RegSlice *slice = syms_reg_slices_X86 + cv_reg;
1531   Объявляет — SYMS_RegID reg_id = slice->reg_id;
1532   Если (reg_id < SYMS_RegX86Code_COUNT)
1533     Объявляет — SYMS_RegSection *section = syms_reg_section_X86 + reg_id;
1534     Записывает в result.off значение section->off + slice->byte_off
1535     Записывает в result.size значение slice->byte_size
1538 Возвращает (result)
```

<a id="sym-1579071"></a>

## syms_pdb_reg_section_from_x64_reg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1542 · function

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_x64_reg(SYMS_CvReg cv_reg)
```

AST · строки 1542–1554

```
1543 Объявляет — SYMS_RegSection result = {0};
1544 Если (cv_reg < SYMS_ARRAY_SIZE(syms_reg_slices_X64))
1545   Объявляет — SYMS_RegSlice *slice = syms_reg_slices_X64 + cv_reg;
1546   Объявляет — SYMS_RegID reg_id = slice->reg_id;
1547   Если (reg_id < SYMS_RegX64Code_COUNT)
1548     Объявляет — SYMS_RegSection *section = syms_reg_section_X64 + reg_id;
1549     Записывает в result.off значение section->off + slice->byte_off
1550     Записывает в result.size значение slice->byte_size
1553 Возвращает (result)
```

<a id="sym-1579072"></a>

## syms_pdb_reg_section_from_arch_reg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1557 · function

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_arch_reg(SYMS_Arch arch,SYMS_CvReg cv_reg)
```

AST · строки 1557–1564

```
1558 Объявляет — SYMS_RegSection result = {0};
1559 Выбор ветви — switch (arch)
1560   Ветка SYMS_Arch_X86
1560     Записывает в result значение syms_pdb_reg_section_from_x86_reg(cv_reg)
1560     Выходит из ближайшего цикла или switch — break;
1561   Ветка SYMS_Arch_X64
1561     Записывает в result значение syms_pdb_reg_section_from_x64_reg(cv_reg)
1561     Выходит из ближайшего цикла или switch — break;
1563 Возвращает (result)
```

<a id="sym-1579073"></a>

## syms_pdb_reg_section_from_framepointer

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1567 · function

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_framepointer(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_MsfRange range,SYMS_CvStub * framepointer_stub)
```

AST · строки 1567–1681

```
1570 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1573 Объявляет — SYMS_CvStub *local_stub = framepointer_stub->parent;
1574 Объявляет — SYMS_CvElement local_element = {0};
1575 Объявляет — SYMS_B32 got_local = syms_false;
1576 Если (local_stub != 0)
1577   Записывает в local_element значение syms_cv_element(data, msf, range, local_stub->off, 1)
1578   Если (local_element.kind == SYMS_CvSymKind_LOCAL)
1579     Записывает в got_local значение syms_true
1584 Объявляет — SYMS_CvElement root_element = {0};
1585 Если (got_local)
1586   Объявляет — SYMS_CvStub *root_stub = local_stub->parent;
1587   Цикл — for (;root_stub->parent != 0;)
1588     Записывает в root_stub значение root_stub->parent
1590   Записывает в root_element значение syms_cv_element(data, msf, range, root_stub->off, 1)
1592 Объявляет — SYMS_B32 got_proc32 = (root_element.kind == SYMS_CvSymKind_LPROC32 || root_element.kind == SYMS_CvSymKind_GPROC32);
1596 Объявляет — SYMS_B32 got_fp_flags = syms_false;
1597 Объявляет — SYMS_CvFrameprocFlags fp_flags = 0;
1598 Если (got_proc32)
1599   Объявляет — SYMS_U64 fp_off = root_element.range.off + root_element.range.size;
1600   Объявляет — SYMS_CvElement fp_element = syms_cv_element(data, msf, range, fp_off, 1);
1601   Если (fp_element.kind == SYMS_CvSymKind_FRAMEPROC)
1602     Объявляет — SYMS_U64 flags_off = SYMS_MEMBER_OFFSET(SYMS_CvFrameproc, flags);
1603     Записывает в got_fp_flags значение syms_msf_read_struct_in_range(data, msf, fp_element.range, flags_off, &fp_flags)
1609 Объявляет — SYMS_RegSection result = {0};
1610 Объявляет — SYMS_Arch arch = syms_pdb_arch_from_dbg(dbg);
1611 Если (got_fp_flags)
1613   Объявляет — SYMS_U64 flags_off = SYMS_MEMBER_OFFSET(SYMS_CvLocal, flags);
1614   Объявляет — SYMS_CvLocalFlags local_flags = 0;
1615   Вызывает syms_msf_read_struct_in_range(data, msf, local_element.range, flags_off, &local_flags)
1616   Объявляет — SYMS_B32 is_parameter = (local_flags & SYMS_CvLocalFlag_PARAM);
1619   Объявляет — SYMS_CvEncodedFramePtrReg frame_ptr_reg = 0;
1620   Если (is_parameter)
1621     Записывает в frame_ptr_reg значение SYMS_CvFrameprocFlags_Extract_ParamBasePointer(fp_flags)
1623   Иначе
1624     Записывает в frame_ptr_reg значение SYMS_CvFrameprocFlags_Extract_LocalBasePointer(fp_flags)
1628   Выбор ветви — switch (arch)
1629     Ветка SYMS_Arch_X86
1631       Выбор ветви — switch (frame_ptr_reg)
1632         Ветка SYMS_CvEncodedFramePtrReg_StackPtr
1635           Выходит из ближайшего цикла или switch — break;
1636         Ветка SYMS_CvEncodedFramePtrReg_FramePtr
1638           Записывает в result значение syms_pdb_reg_section_from_x86_reg(SYMS_CvRegx86_EBP)
1639           Выходит из ближайшего цикла или switch — break;
1640         Ветка SYMS_CvEncodedFramePtrReg_BasePtr
1642           Записывает в result значение syms_pdb_reg_section_from_x86_reg(SYMS_CvRegx86_EBX)
1643           Выходит из ближайшего цикла или switch — break;
1645       Выходит из ближайшего цикла или switch — break;
1646     Ветка SYMS_Arch_X64
1648       Выбор ветви — switch (frame_ptr_reg)
1649         Ветка SYMS_CvEncodedFramePtrReg_StackPtr
1651           Записывает в result значение syms_pdb_reg_section_from_x64_reg(SYMS_CvRegx64_RSP)
1652           Выходит из ближайшего цикла или switch — break;
1653         Ветка SYMS_CvEncodedFramePtrReg_FramePtr
1655           Записывает в result значение syms_pdb_reg_section_from_x64_reg(SYMS_CvRegx64_RBP)
1656           Выходит из ближайшего цикла или switch — break;
1657         Ветка SYMS_CvEncodedFramePtrReg_BasePtr
1659           Записывает в result значение syms_pdb_reg_section_from_x64_reg(SYMS_CvRegx64_R13)
1660           Выходит из ближайшего цикла или switch — break;
1662       Выходит из ближайшего цикла или switch — break;
1667 Иначе
1668   Выбор ветви — switch (arch)
1669     Ветка SYMS_Arch_X86
1671       Записывает в result значение syms_reg_section_X86[SYMS_RegX86Code_ebp]
1672       Выходит из ближайшего цикла или switch — break;
1673     Ветка SYMS_Arch_X64
1675       Записывает в result значение syms_reg_section_X64[SYMS_RegX64Code_rbp]
1676       Выходит из ближайшего цикла или switch — break;
1680 Возвращает (result)
```

<a id="sym-1579074"></a>

## syms_pdb_type_from_var_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1686 · function

```
SYMS_API SYMS_USID syms_pdb_type_from_var_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 1686–1692

```
1687 Объявляет — SYMS_USID result = {0};
1688 Если (!unit->leaf_set)
1689   Записывает в result значение syms_pdb_sym_type_from_var_id(data, dbg, unit, id)
1691 Возвращает (result)
```

<a id="sym-1579075"></a>

## syms_pdb_voff_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1695 · function

```
SYMS_API SYMS_U64 syms_pdb_voff_from_var_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1695–1701

```
1696 Объявляет — SYMS_U64 result = 0;
1697 Если (!unit->leaf_set)
1698   Записывает в result значение syms_pdb_sym_voff_from_var_sid(data, dbg, unit, sid)
1700 Возвращает (result)
```

<a id="sym-1579076"></a>

## syms_pdb_location_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1704 · function

```
SYMS_API SYMS_Location syms_pdb_location_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1704–1822

```
1706 Объявляет — SYMS_Location result = {0};
1707 Если (!unit->leaf_set)
1709   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1712   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
1713   Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(sid));
1716   Если (stub != 0)
1717     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
1719     Выбор ветви — switch (element.kind)
1720       Ветка SYMS_CvSymKind_LDATA32
1721       Ветка SYMS_CvSymKind_GDATA32
1723         Объявляет — SYMS_CvData32 data32 = {0};
1724         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &data32)
1725         Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, data32.sec);
1726         Объявляет — SYMS_U32 voff = section_voff + data32.sec_off;
1729         Объявляет — SYMS_EvalOpList list = {0};
1730         Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_ModuleOff, syms_eval_op_params(voff))
1732         Записывает в result.op_list значение list
1733         Записывает в result.mode значение SYMS_EvalMode_Address
1734         Выходит из ближайшего цикла или switch — break;
1736       Ветка SYMS_CvSymKind_REGREL32
1739         Объявляет — SYMS_U32 frame_size = 0;
1742         Объявляет — SYMS_CvStub *containing_proc = 0;
1743         Цикл — for (SYMS_CvStub *node = stub->parent; node != 0; node = node->parent)
1746           Объявляет — SYMS_CvElement el = syms_cv_element(data, msf, range, node->off, 1);
1747           Если (el.kind == SYMS_CvSymKind_LPROC32 || el.kind == SYMS_CvSymKind_GPROC32)
1749             Записывает в containing_proc значение node
1750             Выходит из ближайшего цикла или switch — break;
1755         Если (containing_proc != 0)
1756           Цикл — for (SYMS_CvStub *node = containing_proc->first; node != 0; node = node->sibling_next)
1759             Объявляет — SYMS_CvElement el = syms_cv_element(data, msf, range, node->off, 1);
1760             Если (el.kind == SYMS_CvSymKind_FRAMEPROC)
1761               Вызывает syms_msf_read_struct_in_range(data, msf, el.range, 0, &frame_size)
1762               Выходит из ближайшего цикла или switch — break;
1769         Объявляет — SYMS_CvRegrel32 regrel32 = {0};
1770         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &regrel32)
1772         Объявляет — SYMS_CvReg cv_reg = regrel32.reg;
1773         Объявляет — SYMS_U32 off = regrel32.reg_off;
1774         Объявляет — SYMS_Arch arch = syms_pdb_arch_from_dbg(dbg);
1776         Объявляет — SYMS_RegSection sec = syms_pdb_reg_section_from_arch_reg(arch, cv_reg);
1779         Объявляет — SYMS_B32 stack_reg = ((arch == SYMS_Arch_X64 && cv_reg == SYMS_CvReg_X64_RSP) || (arch == SYMS_Arch_X86 && cv_reg == SYMS_CvReg_X86_ESP));
1783         Объявляет — SYMS_B32 is_param = (stack_reg && off > frame_size);
1786         Объявляет — SYMS_EvalOpList list = {0};
1787         Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_RegRead, syms_eval_op_params_2u16(sec.off, sec.size))
1788         Если (off != 0)
1789           Вызывает syms_eval_op_encode_u(arena, &list, off)
1790           Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_Add, syms_eval_op_params(SYMS_EvalTypeGroup_U))
1793         Записывает в result.op_list значение list
1794         Записывает в result.mode значение SYMS_EvalMode_Address
1795         Записывает в result.is_parameter значение is_param
1796         Выходит из ближайшего цикла или switch — break;
1798       Ветка SYMS_CvSymKind_GTHREAD32
1799       Ветка SYMS_CvSymKind_LTHREAD32
1801         Объявляет — SYMS_CvThread32 thread32 = {0};
1802         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &thread32)
1805         Объявляет — SYMS_EvalOpList list = {0};
1806         Если (thread32.tls_off <= 0xFFFF)
1807           Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_TLSOff, syms_eval_op_params(thread32.tls_off))
1809         Иначе
1810           Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_TLSOff, syms_eval_op_params(0xFFFF))
1811           Вызывает syms_eval_op_encode_u(arena, &list, (thread32.tls_off - 0xFFFF))
1812           Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_Add, syms_eval_op_params(SYMS_EvalTypeGroup_U))
1815         Записывает в result.op_list значение list
1816         Записывает в result.mode значение SYMS_EvalMode_Address
1817         Выходит из ближайшего цикла или switch — break;
1821 Возвращает (result)
```

<a id="sym-1579077"></a>

## syms_pdb_location_ranges_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1825 · function

```
SYMS_API SYMS_LocRangeArray syms_pdb_location_ranges_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1825–1974

```
1827 Объявляет — SYMS_LocRangeArray result = {0};
1828 Если (!unit->leaf_set)
1830   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1833   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
1834   Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(sid));
1837   Если (stub != 0)
1838     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
1839     Если (element.kind == SYMS_CvSymKind_LOCAL)
1840       Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
1843       Объявляет — SYMS_LocRangeList list = {0};
1844       Цикл — for (SYMS_CvStub *child = stub->first; child != 0; child = child->sibling_next)
1847         Объявляет — SYMS_CvElement child_element = syms_cv_element(data, msf, range, child->off, 1);
1848         Объявляет — SYMS_LocID loc_id = SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Off, child->off);
1851         Объявляет — SYMS_B32 do_standard_range = syms_true;
1852         Объявляет — SYMS_U64 range_off = 0;
1853         Выбор ветви — switch (child_element.kind)
1854           Ветка SYMS_CvSymKind_DEFRANGE_2005
1855           Ветка SYMS_CvSymKind_DEFRANGE2_2005
1858             Записывает в do_standard_range значение syms_false
1859             Выходит из ближайшего цикла или switch — break;
1861           Ветка SYMS_CvSymKind_DEFRANGE
1863             Записывает в range_off значение SYMS_MEMBER_OFFSET(SYMS_CvDefrange, range)
1864             Выходит из ближайшего цикла или switch — break;
1866           Ветка SYMS_CvSymKind_DEFRANGE_SUBFIELD
1868             Записывает в range_off значение SYMS_MEMBER_OFFSET(SYMS_CvDefrangeSubfield, range)
1869             Выходит из ближайшего цикла или switch — break;
1871           Ветка SYMS_CvSymKind_DEFRANGE_REGISTER
1873             Записывает в range_off значение SYMS_MEMBER_OFFSET(SYMS_CvDefrangeRegister, range)
1874             Выходит из ближайшего цикла или switch — break;
1876           Ветка SYMS_CvSymKind_DEFRANGE_FRAMEPOINTER_REL
1878             Записывает в range_off значение SYMS_MEMBER_OFFSET(SYMS_CvDefrangeFramepointerRel, range)
1879             Выходит из ближайшего цикла или switch — break;
1881           Ветка SYMS_CvSymKind_DEFRANGE_SUBFIELD_REGISTER
1883             Записывает в range_off значение SYMS_MEMBER_OFFSET(SYMS_CvDefrangeSubfieldRegister, range)
1884             Выходит из ближайшего цикла или switch — break;
1886           Ветка SYMS_CvSymKind_DEFRANGE_FRAMEPOINTER_REL_FULL_SCOPE
1888             Записывает в do_standard_range значение syms_false
1891             Объявляет — SYMS_LocRangeNode *node = syms_push_array(scratch.arena, SYMS_LocRangeNode, 1);
1892             Вызывает SYMS_QueuePush(list.first, list.last, node)
1893             Обновляет list.count операцией += с 1
1894             Записывает в node->loc_range.vrange.min значение 0
1895             Записывает в node->loc_range.vrange.max значение SYMS_U64_MAX
1896             Записывает в node->loc_range.loc_id значение loc_id
1897             Выходит из ближайшего цикла или switch — break;
1899           Ветка SYMS_CvSymKind_DEFRANGE_REGISTER_REL
1901             Записывает в range_off значение SYMS_MEMBER_OFFSET(SYMS_CvDefrangeRegisterRel, range)
1902             Выходит из ближайшего цикла или switch — break;
1906         Если (do_standard_range)
1907           Объявляет — SYMS_CvLvarAddrRange addr_range = {0};
1908           Если (syms_msf_read_struct_in_range(data, msf, child_element.range, range_off, &addr_range))
1910             Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, addr_range.sec);
1911             Объявляет — SYMS_U64 vaddr_base = section_voff + addr_range.off;
1912             Объявляет — SYMS_U64 vaddr_last = vaddr_base + addr_range.len;
1915             Объявляет — SYMS_U64 gap_off = range_off + sizeof(addr_range);
1916             Объявляет — SYMS_U64 gap_count = (child_element.range.size - gap_off)/sizeof(SYMS_CvLvarAddrGap);
1917             Объявляет — SYMS_U64 gap_opl = gap_off + gap_count*sizeof(SYMS_CvLvarAddrGap);
1920             Объявляет — SYMS_U64 vaddr_cursor = vaddr_base;
1921             Цикл — for (SYMS_U64 gap_cursor = gap_off; gap_cursor < gap_opl; gap_cursor += sizeof(SYMS_CvLvarAddrGap))
1924               Объявляет — SYMS_CvLvarAddrGap gap = {0};
1925               Вызывает syms_msf_read_struct_in_range(data, msf, child_element.range, gap_off, &gap)
1927               Объявляет — SYMS_U64 gap_first = vaddr_base + gap.off;
1931               Объявляет — SYMS_LocRangeNode *node = syms_push_array(scratch.arena, SYMS_LocRangeNode, 1);
1932               Вызывает SYMS_QueuePush(list.first, list.last, node)
1933               Обновляет list.count операцией += с 1
1934               Записывает в node->loc_range.vrange.min значение vaddr_cursor
1935               Записывает в node->loc_range.vrange.max значение gap_first
1936               Записывает в node->loc_range.loc_id значение loc_id
1940               Записывает в vaddr_cursor значение gap_first + gap.len
1945             Объявляет — SYMS_LocRangeNode *node = syms_push_array(scratch.arena, SYMS_LocRangeNode, 1);
1946             Вызывает SYMS_QueuePush(list.first, list.last, node)
1947             Обновляет list.count операцией += с 1
1948             Записывает в node->loc_range.vrange.min значение vaddr_cursor
1949             Записывает в node->loc_range.vrange.max значение vaddr_last
1950             Записывает в node->loc_range.loc_id значение loc_id
1957       Объявляет — SYMS_LocRange *loc_ranges = syms_push_array(arena, SYMS_LocRange, list.count);
1958       Объявляет — SYMS_LocRange *loc_range_ptr = loc_ranges;
1959       Цикл — for (SYMS_LocRangeNode *node = list.first; node != 0; node = node->next, loc_range_ptr += 1)
1962         Вызывает syms_memmove(loc_range_ptr, &node->loc_range, sizeof(node->loc_range))
1966       Записывает в result.loc_ranges значение loc_ranges
1967       Записывает в result.count значение list.count
1969       Вызывает syms_release_scratch(scratch)
1973 Возвращает (result)
```

<a id="sym-1579078"></a>

## syms_pdb_location_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 1977 · function

```
SYMS_API SYMS_Location syms_pdb_location_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_LocID loc_id)
```

AST · строки 1977–2104

```
1979 Объявляет — SYMS_Location result = {0};
1980 Если (!unit->leaf_set)
1982   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
1985   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
1986   Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(loc_id));
1989   Если (stub != 0)
1992     Объявляет — SYMS_B32 is_param = syms_false;
1994     Объявляет — SYMS_CvStub *parent = stub->parent;
1995     Если (parent != 0)
1996       Объявляет — SYMS_CvElement el = syms_cv_element(data, msf, range, parent->off, 1);
1997       Если (el.kind == SYMS_CvSymKind_LOCAL)
1998         Объявляет — SYMS_CvLocal slocal = {0};
1999         Вызывает syms_msf_read_struct_in_range(data, msf, el.range, 0, &slocal)
2000         Если (slocal.flags & SYMS_CvLocalFlag_PARAM)
2001           Записывает в is_param значение syms_true
2006     Записывает в result.is_parameter значение is_param
2009     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
2011     Выбор ветви — switch (element.kind)
2012       Ветка SYMS_CvSymKind_DEFRANGE_2005
2013       Ветка SYMS_CvSymKind_DEFRANGE2_2005
2016         Выходит из ближайшего цикла или switch — break;
2018       Ветка SYMS_CvSymKind_DEFRANGE
2021         Выходит из ближайшего цикла или switch — break;
2023       Ветка SYMS_CvSymKind_DEFRANGE_SUBFIELD
2027         Выходит из ближайшего цикла или switch — break;
2029       Ветка SYMS_CvSymKind_DEFRANGE_REGISTER
2032         Объявляет — SYMS_CvDefrangeRegister defrange_register = {0};
2033         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &defrange_register)
2035         Объявляет — SYMS_CvReg cv_reg = defrange_register.reg;
2036         Объявляет — SYMS_Arch arch = syms_pdb_arch_from_dbg(dbg);
2037         Объявляет — SYMS_RegSection sec = syms_pdb_reg_section_from_arch_reg(arch, cv_reg);
2040         Объявляет — SYMS_EvalOpList list = {0};
2041         Вызывает syms_eval_op_encode_reg_section(arena, &list, sec)
2044         Записывает в result.op_list значение list
2045         Записывает в result.mode значение SYMS_EvalMode_Register
2046         Выходит из ближайшего цикла или switch — break;
2048       Ветка SYMS_CvSymKind_DEFRANGE_FRAMEPOINTER_REL
2049       Ветка SYMS_CvSymKind_DEFRANGE_FRAMEPOINTER_REL_FULL_SCOPE
2052         Объявляет — SYMS_RegSection sec = syms_pdb_reg_section_from_framepointer(data, dbg, range, stub);
2055         Объявляет — SYMS_U32 offset = 0;
2056         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &offset)
2059         Объявляет — SYMS_EvalOpList list = {0};
2060         Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_RegRead, syms_eval_op_params_2u16(sec.off, sec.size))
2061         Если (offset != 0)
2062           Вызывает syms_eval_op_encode_u(arena, &list, offset)
2063           Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_Add, syms_eval_op_params(SYMS_EvalTypeGroup_U))
2067         Записывает в result.op_list значение list
2068         Записывает в result.mode значение SYMS_EvalMode_Address
2069         Выходит из ближайшего цикла или switch — break;
2071       Ветка SYMS_CvSymKind_DEFRANGE_SUBFIELD_REGISTER
2074         Выходит из ближайшего цикла или switch — break;
2076       Ветка SYMS_CvSymKind_DEFRANGE_REGISTER_REL
2079         Объявляет — SYMS_CvDefrangeRegisterRel defrange_register_rel = {0};
2080         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &defrange_register_rel)
2082         Объявляет — SYMS_CvReg cv_reg = defrange_register_rel.reg;
2083         Объявляет — SYMS_U32 off = defrange_register_rel.reg_off;
2084         Объявляет — SYMS_Arch arch = syms_pdb_arch_from_dbg(dbg);
2085         Объявляет — SYMS_RegSection sec = syms_pdb_reg_section_from_arch_reg(arch, cv_reg);
2088         Объявляет — SYMS_EvalOpList list = {0};
2089         Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_RegRead, syms_eval_op_params_2u16(sec.off, sec.size))
2090         Если (off != 0)
2091           Вызывает syms_eval_op_encode_u(arena, &list, off)
2092           Вызывает syms_eval_op_push(arena, &list, SYMS_EvalOp_Add, syms_eval_op_params(SYMS_EvalTypeGroup_U))
2096         Записывает в result.op_list значение list
2097         Записывает в result.mode значение SYMS_EvalMode_Address
2097         Операция — ;
2098         Выходит из ближайшего цикла или switch — break;
2103 Возвращает (result)
```

<a id="sym-1579079"></a>

## syms_pdb__field_list_parse

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2113 · function

```
SYMS_API void syms_pdb__field_list_parse(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_CvUnitAccel * unit,SYMS_U32 index,SYMS_PdbMemStubList * out)
```

AST · строки 2113–2197

```
2116 Объявляет — SYMS_CvStub *list_stub = syms_cv_stub_from_unit_index(unit, index);
2119 Если (list_stub != 0)
2121   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2124   Цикл — for (SYMS_CvStub *field_stub = list_stub->first; field_stub != 0; field_stub = field_stub->sibling_next)
2128     Объявляет — SYMS_U32 lf_off = field_stub->off;
2129     Объявляет — SYMS_CvLeaf lf_kind = 0;
2130     Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2133     Если (lf_kind == SYMS_CvLeaf_INDEX)
2135       Объявляет — SYMS_CvLeafIndex index = {0};
2136       Если (syms_msf_read_struct_in_range(data, msf, range, lf_off, &index))
2137         Вызывает syms_pdb__field_list_parse(arena, data, msf, unit, index.itype, out)
2142     Иначе
2143       Выбор ветви — switch (lf_kind)
2144         Ветка SYMS_CvLeaf_MEMBER
2145         Ветка SYMS_CvLeaf_STMEMBER
2146         Ветка SYMS_CvLeaf_ONEMETHOD
2147         Ветка SYMS_CvLeaf_NESTTYPE
2148         Ветка SYMS_CvLeaf_NESTTYPEEX
2149         Ветка SYMS_CvLeaf_BCLASS
2150         Ветка SYMS_CvLeaf_VBCLASS
2151         Ветка SYMS_CvLeaf_IVBCLASS
2152         Ветка SYMS_CvLeaf_VFUNCTAB
2153         Ветка SYMS_CvLeaf_VFUNCOFF
2155           Объявляет — SYMS_CvMemStubNode *node = syms_push_array(arena, SYMS_CvMemStubNode, 1);
2156           Записывает в node->name значение syms_push_string_copy(arena, field_stub->name)
2157           Записывает в node->num значение field_stub->num
2158           Записывает в node->off значение field_stub->off
2159           Записывает в node->off2 значение 0
2160           Вызывает SYMS_QueuePush(out->first, out->last, node)
2161           Обновляет out->mem_count операцией += с 1
2162           Выходит из ближайшего цикла или switch — break;
2164         Ветка SYMS_CvLeaf_METHOD
2166           Объявляет — SYMS_U32 off = field_stub->off;
2168           Объявляет — SYMS_U32 num = field_stub->num;
2169           Объявляет — SYMS_String8 name = syms_push_string_copy(arena, field_stub->name);
2171           Объявляет — SYMS_U32 method_off = lf_off + sizeof(lf_kind);
2172           Объявляет — SYMS_CvLeafMethod method = {0};
2173           Вызывает syms_msf_read_struct_in_range(data, msf, range, method_off, &method)
2175           Объявляет — SYMS_CvStub *method_list_stub = syms_cv_stub_from_unit_index(unit, method.itype_list);
2177           Если (method_list_stub != 0)
2178             Объявляет — SYMS_U32 method_list_off = method_list_stub->off;
2179             Объявляет — SYMS_CvStub *method_stub = method_list_stub->first;
2180             Цикл — for (SYMS_U32 i = 0; i < method.count && method_stub != 0; i += 1, method_stub = method_stub->sibling_next)
2183               Объявляет — SYMS_CvMemStubNode *node = syms_push_array(arena, SYMS_CvMemStubNode, 1);
2184               Записывает в node->name значение name
2185               Записывает в node->num значение num
2186               Записывает в node->off значение off
2187               Записывает в node->off2 значение method_stub->off - method_list_off
2188               Вызывает SYMS_QueuePush(out->first, out->last, node)
2189               Обновляет out->mem_count операцией += с 1
2192           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1579080"></a>

## syms_pdb_mems_accel_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2202 · function

```
SYMS_API SYMS_CvMemsAccel * syms_pdb_mems_accel_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

AST с фрагментами · строки 2202–2279

```
2205 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2208 Объявляет — SYMS_CvMemsAccel *result = (SYMS_CvMemsAccel*)&syms_format_nil;
2209 Если (unit->leaf_set)
2212   Объявляет — SYMS_CvStub *stub = 0;
2213   Если (SYMS_ID_u32_0(id) == SYMS_CvSymbolIDKind_Index)
2214     Записывает в stub значение syms_cv_stub_from_unit_index(unit, SYMS_ID_u32_1(id))
2218   Объявляет — SYMS_CvTypeIndex ti = 0;
2219   Если (stub != 0)
2220     Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2221     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
2222     Выбор ветви — switch (element.kind)
2223       Ветка SYMS_CvLeaf_CLASS
2224       Ветка SYMS_CvLeaf_STRUCTURE
2225       Ветка SYMS_CvLeaf_INTERFACE
2227         Объявляет — SYMS_CvLeafStruct struct_ = {0};
2228         Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &struct_))
2229           Записывает в ti значение struct_.field
2231         Выходит из ближайшего цикла или switch — break;
2233       Ветка SYMS_CvLeaf_UNION
2235         Объявляет — SYMS_CvLeafUnion union_ = {0};
2236         Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &union_))
2237           Записывает в ti значение union_.field
2239         Выходит из ближайшего цикла или switch — break;
2241       Ветка SYMS_CvLeaf_CLASSPTR
2242       Ветка SYMS_CvLeaf_CLASSPTR2
2244         Объявляет — SYMS_CvLeafClassPtr class_ptr = {0};
2245         Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &class_ptr))
2246           Записывает в ti значение class_ptr.field
2248         Выходит из ближайшего цикла или switch — break;
2252   Если (ti != 0)
2254     Объявляет — SYMS_PdbMemStubList list = {0};
2255     Вызывает syms_pdb__field_list_parse(arena, data, msf, unit, ti, &list)
2258     Объявляет — SYMS_String8 type_name = syms_push_string_copy(arena, stub->name);
2259     Объявляет — SYMS_CvMemStubNode **members = syms_push_array(arena, SYMS_CvMemStubNode*, list.mem_count);
2261     Объявляет — SYMS_U64 i = 0;
2262     Цикл — for (SYMS_CvMemStubNode *node = list.first; node != 0; node = node->next, i += 1)
2265       Записывает в members[i] значение node
2269     Записывает в result значение syms_push_array(arena, SYMS_CvMemsAccel, 1)
2270     Вызывает syms_memzero_struct(result)
2271     Записывает в result->format значение SYMS_FileFormat_PDB
2272     Записывает в result->type_name значение type_name
2273     Записывает в result->count значение list.mem_count
2274     Записывает в result->members значение members
2278 Возвращает (result)
```

<a id="sym-1579081"></a>

## syms_pdb_mem_count_from_mems

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2282 · function

```
SYMS_API SYMS_U64 syms_pdb_mem_count_from_mems(SYMS_CvMemsAccel * mems)
```

AST · строки 2282–2285

```
2283 Объявляет — SYMS_U64 result = mems->count;
2284 Возвращает (result)
```

<a id="sym-1579082"></a>

## syms_pdb__fill_method_mem_info

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2288 · function

```
SYMS_API void syms_pdb__fill_method_mem_info(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range,SYMS_U32 vbaseoff_off,SYMS_CvFieldAttribs attribs,SYMS_String8 type_name,SYMS_String8 name,SYMS_MemInfo * out)
```

AST · строки 2288–2350

```
2291 Объявляет — SYMS_CvMemberAccess access = SYMS_CvFieldAttribs_Extract_ACCESS(attribs);
2292 Объявляет — SYMS_MemVisibility visibility = syms_mem_visibility_from_member_access(access);
2294 Объявляет — SYMS_U32 vbaseoff = 0;
2295 Объявляет — SYMS_B32 is_virtual = syms_false;
2296 Объявляет — SYMS_B32 is_static = syms_false;
2298 Объявляет — SYMS_CvMethodProp mprop = SYMS_CvFieldAttribs_Extract_MPROP(attribs);
2299 Выбор ветви — switch (mprop)
2300   Ветка SYMS_CvMethodProp_INTRO
2301   Ветка SYMS_CvMethodProp_PUREINTRO
2303     Вызывает syms_msf_read_struct_in_range(data, msf, range, vbaseoff_off, &vbaseoff)
2305   Ветка SYMS_CvMethodProp_VIRTUAL
2306   Ветка SYMS_CvMethodProp_PUREVIRT
2308     Записывает в is_virtual значение syms_true
2309     Выходит из ближайшего цикла или switch — break;
2310   Ветка SYMS_CvMethodProp_STATIC
2312     Записывает в is_static значение syms_true
2313     Выходит из ближайшего цикла или switch — break;
2316 Объявляет — SYMS_MemKind kind = SYMS_MemKind_Method;
2317 Если (is_static)
2318   Записывает в kind значение SYMS_MemKind_StaticMethod
2321 Объявляет — SYMS_MemFlags flags = 0;
2322 Если (is_virtual)
2323   Обновляет flags операцией |= с SYMS_MemFlag_Virtual
2326 Объявляет — SYMS_B32 destructor_flag = syms_false;
2327 Объявляет — SYMS_String8 name_destructor_skipped = name;
2328 Если (name.size > 0 && name.str[0] == '~')
2329   Обновляет name_destructor_skipped.str операцией += с 1
2330   Обновляет name_destructor_skipped.size операцией -= с 1
2331   Записывает в destructor_flag значение syms_true
2334 Объявляет — SYMS_String8 type_name_trunc = syms_string_trunc_symbol_heuristic(type_name);
2335 Объявляет — SYMS_String8 name_trunc = syms_string_trunc_symbol_heuristic(name_destructor_skipped);
2337 Если (syms_string_match(type_name_trunc, name_trunc, 0))
2338   Если (destructor_flag)
2339     Обновляет flags операцией |= с SYMS_MemFlag_Destructor
2341   Иначе
2342     Обновляет flags операцией |= с SYMS_MemFlag_Constructor
2346 Записывает в out->kind значение kind
2347 Записывает в out->visibility значение visibility
2348 Записывает в out->flags значение flags
2349 Записывает в out->virtual_off значение vbaseoff
```

<a id="sym-1579083"></a>

## syms_pdb_mem_info_from_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2353 · function

```
SYMS_API SYMS_MemInfo syms_pdb_mem_info_from_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvMemsAccel * mems,SYMS_U64 n)
```

AST · строки 2353–2496

```
2356 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2358 Объявляет — SYMS_MemInfo result = {SYMS_MemKind_Null};
2359 Если (1 <= n && n <= mems->count)
2360   Объявляет — SYMS_U64 index = n - 1;
2361   Объявляет — SYMS_CvMemStubNode *stub = mems->members[index];
2363   Если (stub != 0)
2365     Объявляет — SYMS_U32 lf_off = stub->off;
2366     Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2367     Объявляет — SYMS_CvLeaf lf_kind = 0;
2368     Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2370     Объявляет — SYMS_U32 data_off = lf_off + sizeof(lf_kind);
2372     Выбор ветви — switch (lf_kind)
2373       Ветка default
2373         Выходит из ближайшего цикла или switch — break;
2375       Ветка SYMS_CvLeaf_MEMBER
2377         Объявляет — SYMS_CvLeafMember member = {0};
2378         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &member)
2380         Объявляет — SYMS_CvMemberAccess access = SYMS_CvFieldAttribs_Extract_ACCESS(member.attribs);
2381         Объявляет — SYMS_MemVisibility visibility = syms_mem_visibility_from_member_access(access);
2383         Записывает в result.kind значение SYMS_MemKind_DataField
2384         Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2385         Записывает в result.visibility значение visibility
2386         Записывает в result.off значение stub->num
2387         Выходит из ближайшего цикла или switch — break;
2389       Ветка SYMS_CvLeaf_STMEMBER
2391         Объявляет — SYMS_CvLeafStMember stmember = {0};
2392         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &stmember)
2394         Объявляет — SYMS_CvMemberAccess access = SYMS_CvFieldAttribs_Extract_ACCESS(stmember.attribs);
2395         Объявляет — SYMS_MemVisibility visibility = syms_mem_visibility_from_member_access(access);
2397         Записывает в result.kind значение SYMS_MemKind_StaticData
2398         Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2399         Записывает в result.visibility значение visibility
2400         Выходит из ближайшего цикла или switch — break;
2402       Ветка SYMS_CvLeaf_METHOD
2404         Объявляет — SYMS_CvLeafMethod method = {0};
2405         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &method)
2407         Объявляет — SYMS_CvStub *method_list_stub = syms_cv_stub_from_unit_index(unit, method.itype_list);
2409         Если (method_list_stub != 0)
2410           Объявляет — SYMS_U32 rec_off = method_list_stub->off + stub->off2;
2411           Объявляет — SYMS_CvMethod methodrec = {0};
2412           Вызывает syms_msf_read_struct_in_range(data, msf, range, rec_off, &methodrec)
2413           Вызывает syms_pdb__fill_method_mem_info(data, msf, range, rec_off + sizeof(methodrec), methodrec.attribs, mems->type_name, stub->name, &result)
2415           Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2417         Выходит из ближайшего цикла или switch — break;
2419       Ветка SYMS_CvLeaf_ONEMETHOD
2421         Объявляет — SYMS_CvLeafOneMethod onemethod = {0};
2422         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &onemethod)
2424         Вызывает syms_pdb__fill_method_mem_info(data, msf, range, data_off + sizeof(onemethod), onemethod.attribs, mems->type_name, stub->name, &result)
2426         Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2427         Выходит из ближайшего цикла или switch — break;
2429       Ветка SYMS_CvLeaf_NESTTYPE
2430       Ветка SYMS_CvLeaf_NESTTYPEEX
2432         Объявляет — SYMS_MemVisibility visibility = SYMS_MemVisibility_Public;
2433         Если (lf_kind == SYMS_CvLeaf_NESTTYPEEX)
2434           Объявляет — SYMS_CvLeafNestTypeEx nest_type_ex = {0};
2435           Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &nest_type_ex)
2436           Объявляет — SYMS_CvMemberAccess access = SYMS_CvFieldAttribs_Extract_ACCESS(nest_type_ex.attribs);
2437           Записывает в visibility значение syms_mem_visibility_from_member_access(access)
2440         Записывает в result.kind значение SYMS_MemKind_NestedType
2441         Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2442         Записывает в result.visibility значение visibility
2443         Выходит из ближайшего цикла или switch — break;
2445       Ветка SYMS_CvLeaf_BCLASS
2447         Объявляет — SYMS_CvLeafBClass bclass = {0};
2448         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &bclass)
2450         Объявляет — SYMS_CvMemberAccess access = SYMS_CvFieldAttribs_Extract_ACCESS(bclass.attribs);
2451         Объявляет — SYMS_MemVisibility visibility = syms_mem_visibility_from_member_access(access);
2453         Записывает в result.kind значение SYMS_MemKind_BaseClass
2454         Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2455         Записывает в result.visibility значение visibility
2456         Записывает в result.off значение stub->num
2457         Выходит из ближайшего цикла или switch — break;
2459       Ветка SYMS_CvLeaf_VBCLASS
2460       Ветка SYMS_CvLeaf_IVBCLASS
2462         Объявляет — SYMS_CvLeafVBClass vbclass = {0};
2463         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &vbclass)
2465         Объявляет — SYMS_CvMemberAccess access = SYMS_CvFieldAttribs_Extract_ACCESS(vbclass.attribs);
2466         Объявляет — SYMS_MemVisibility visibility = syms_mem_visibility_from_member_access(access);
2468         Записывает в result.kind значение SYMS_MemKind_VBaseClassPtr
2469         Записывает в result.name значение syms_push_string_copy(arena, stub->name)
2470         Записывает в result.visibility значение visibility
2471         Записывает в result.off значение stub->num
2472         Выходит из ближайшего цикла или switch — break;
2474       Ветка SYMS_CvLeaf_VFUNCTAB
2476         Объявляет — SYMS_CvLeafVFuncTab vfunctab = {0};
2477         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &vfunctab)
2479         Записывает в result.kind значение SYMS_MemKind_VTablePtr
2480         Записывает в result.off значение 0
2481         Выходит из ближайшего цикла или switch — break;
2483       Ветка SYMS_CvLeaf_VFUNCOFF
2485         Объявляет — SYMS_CvLeafVFuncOff vfuncoff = {0};
2486         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &vfuncoff)
2488         Записывает в result.kind значение SYMS_MemKind_VTablePtr
2489         Записывает в result.off значение vfuncoff.off
2490         Выходит из ближайшего цикла или switch — break;
2495 Возвращает (result)
```

<a id="sym-1579084"></a>

## syms_pdb_type_from_mem_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2499 · function

```
SYMS_API SYMS_USID syms_pdb_type_from_mem_number(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvMemsAccel * mems,SYMS_U64 n)
```

AST · строки 2499–2570

```
2502 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2504 Объявляет — SYMS_USID result = {0};
2505 Если (1 <= n && n <= mems->count)
2506   Объявляет — SYMS_U64 index = n - 1;
2507   Объявляет — SYMS_CvMemStubNode *stub = mems->members[index];
2509   Если (stub != 0)
2510     Объявляет — SYMS_U32 lf_off = stub->off;
2511     Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2512     Объявляет — SYMS_CvLeaf lf_kind = 0;
2513     Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2515     Объявляет — SYMS_U32 data_off = lf_off + sizeof(lf_kind);
2517     Записывает в result.uid значение unit->uid
2519     Выбор ветви — switch (lf_kind)
2520       Ветка default
2522         Записывает в result.uid значение 0
2523         Выходит из ближайшего цикла или switch — break;
2525       Ветка SYMS_CvLeaf_MEMBER
2527         Объявляет — SYMS_CvLeafMember member = {0};
2528         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &member)
2530         Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, member.itype)
2531         Выходит из ближайшего цикла или switch — break;
2533       Ветка SYMS_CvLeaf_STMEMBER
2535         Объявляет — SYMS_CvLeafStMember stmember = {0};
2536         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &stmember)
2537         Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, stmember.itype)
2538         Выходит из ближайшего цикла или switch — break;
2540       Ветка SYMS_CvLeaf_NESTTYPE
2541       Ветка SYMS_CvLeaf_NESTTYPEEX
2543         Объявляет — SYMS_CvLeafNestTypeEx nest_type_ex = {0};
2544         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &nest_type_ex)
2546         Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, nest_type_ex.itype)
2547         Выходит из ближайшего цикла или switch — break;
2549       Ветка SYMS_CvLeaf_BCLASS
2551         Объявляет — SYMS_CvLeafBClass bclass = {0};
2552         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &bclass)
2554         Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, bclass.itype)
2555         Выходит из ближайшего цикла или switch — break;
2557       Ветка SYMS_CvLeaf_VBCLASS
2558       Ветка SYMS_CvLeaf_IVBCLASS
2560         Объявляет — SYMS_CvLeafVBClass vbclass = {0};
2561         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &vbclass)
2563         Записывает в result.sid значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, vbclass.itype)
2564         Выходит из ближайшего цикла или switch — break;
2569 Возвращает (result)
```

<a id="sym-1579085"></a>

## syms_pdb_sig_info_from_mem_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2573 · function

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_mem_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvMemsAccel * mems,SYMS_U64 n)
```

AST · строки 2573–2621

```
2576 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2578 Объявляет — SYMS_SigInfo result = {0};
2579 Если (1 <= n && n <= mems->count)
2580   Объявляет — SYMS_U64 index = n - 1;
2581   Объявляет — SYMS_CvMemStubNode *stub = mems->members[index];
2583   Если (stub != 0)
2585     Объявляет — SYMS_U32 lf_off = stub->off;
2586     Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2587     Объявляет — SYMS_CvLeaf lf_kind = 0;
2588     Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2590     Объявляет — SYMS_U32 data_off = lf_off + sizeof(lf_kind);
2592     Выбор ветви — switch (lf_kind)
2593       Ветка default
2594         Выходит из ближайшего цикла или switch — break;
2596       Ветка SYMS_CvLeaf_METHOD
2598         Объявляет — SYMS_CvLeafMethod method = {0};
2599         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &method)
2601         Объявляет — SYMS_CvStub *method_list_stub = syms_cv_stub_from_unit_index(unit, method.itype_list);
2602         Если (method_list_stub != 0)
2603           Объявляет — SYMS_U32 rec_off = method_list_stub->off + stub->off2;
2604           Объявляет — SYMS_CvMethod methodrec = {0};
2605           Вызывает syms_msf_read_struct_in_range(data, msf, range, rec_off, &methodrec)
2606           Записывает в result значение syms_pdb_sig_info_from_sig_index(arena, data, dbg, unit, methodrec.itype)
2608         Выходит из ближайшего цикла или switch — break;
2610       Ветка SYMS_CvLeaf_ONEMETHOD
2612         Объявляет — SYMS_CvLeafOneMethod onemethod = {0};
2613         Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &onemethod)
2614         Записывает в result значение syms_pdb_sig_info_from_sig_index(arena, data, dbg, unit, onemethod.itype)
2615         Выходит из ближайшего цикла или switch — break;
2620 Возвращает (result)
```

<a id="sym-1579086"></a>

## syms_pdb_enum_member_array_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2624 · function

```
SYMS_API SYMS_EnumMemberArray syms_pdb_enum_member_array_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 2624–2691

```
2627 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2630 Объявляет — SYMS_EnumMemberArray result = {0};
2631 Если (unit->leaf_set)
2632   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2635   Объявляет — SYMS_CvStub *stub = 0;
2636   Если (SYMS_ID_u32_0(sid) == SYMS_CvSymbolIDKind_Index)
2637     Записывает в stub значение syms_cv_stub_from_unit_index(unit, SYMS_ID_u32_1(sid))
2641   Объявляет — SYMS_CvTypeIndex ti = 0;
2642   Если (stub != 0)
2643     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
2644     Если (element.kind == SYMS_CvLeaf_ENUM)
2645       Объявляет — SYMS_CvLeafEnum enum_ = {0};
2646       Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &enum_))
2647         Записывает в ti значение enum_.field
2653   Объявляет — SYMS_CvStub *list_stub = syms_cv_stub_from_unit_index(unit, ti);
2656   Если (list_stub != 0)
2658     Объявляет — SYMS_U64 count = 0;
2659     Цикл — for (SYMS_CvStub *field_stub = list_stub->first; field_stub != 0; field_stub = field_stub->sibling_next)
2662       Объявляет — SYMS_U32 lf_off = field_stub->off;
2663       Объявляет — SYMS_CvLeaf lf_kind = 0;
2664       Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2665       Если (lf_kind == SYMS_CvLeaf_ENUMERATE)
2666         Обновляет count операцией += с 1
2671     Записывает в result.count значение count
2672     Записывает в result.enum_members значение syms_push_array(arena, SYMS_EnumMember, count)
2674     Объявляет — SYMS_EnumMember *enum_mem_ptr = result.enum_members;
2675     Цикл — for (SYMS_CvStub *field_stub = list_stub->first; field_stub != 0; field_stub = field_stub->sibling_next)
2678       Объявляет — SYMS_U32 lf_off = field_stub->off;
2679       Объявляет — SYMS_CvLeaf lf_kind = 0;
2680       Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2681       Если (lf_kind == SYMS_CvLeaf_ENUMERATE)
2682         Записывает в enum_mem_ptr->name значение syms_push_string_copy(arena, field_stub->name)
2683         Записывает в enum_mem_ptr->val значение field_stub->num
2684         Обновляет enum_mem_ptr операцией += с 1
2690 Возвращает (result)
```

<a id="sym-1579087"></a>

## syms_pdb_proc_sig_handle_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2700 · function

```
SYMS_API SYMS_UnitIDAndSig syms_pdb_proc_sig_handle_from_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 2700–2734

```
2702 Объявляет — SYMS_UnitIDAndSig result = {0};
2704 Если (!unit->leaf_set)
2706   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2709   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2710   Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(id));
2713   Если (stub != 0)
2714     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
2715     Выбор ветви — switch (element.kind)
2716       Ветка default
2716         Выходит из ближайшего цикла или switch — break;
2718       Ветка SYMS_CvSymKind_LPROC32_ID
2719       Ветка SYMS_CvSymKind_GPROC32_ID
2720       Ветка SYMS_CvSymKind_LPROC32
2721       Ветка SYMS_CvSymKind_GPROC32
2723         Объявляет — SYMS_CvProc32 proc32 = {0};
2724         Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &proc32))
2725           Записывает в result.uid значение dbg->type_uid
2726           Записывает в result.sig.v значение proc32.itype
2728         Выходит из ближайшего цикла или switch — break;
2733 Возвращает (result)
```

<a id="sym-1579088"></a>

## syms_pdb_sig_info_from_handle

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2737 · function

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_handle(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SigHandle handle)
```

AST · строки 2737–2744

```
2739 Объявляет — SYMS_SigInfo result = {0};
2740 Если (unit->leaf_set)
2741   Записывает в result значение syms_pdb_sig_info_from_sig_index(arena, data, dbg, unit, handle.v)
2743 Возвращает (result)
```

<a id="sym-1579089"></a>

## syms_pdb_scope_vranges_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2747 · function

```
SYMS_API SYMS_U64RangeArray syms_pdb_scope_vranges_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 2747–2803

```
2749 Объявляет — SYMS_U64RangeArray result = {0};
2750 Если (!unit->leaf_set)
2752   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2755   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2756   Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(sid));
2759   Если (stub != 0)
2760     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
2761     Выбор ветви — switch (element.kind)
2762       Ветка default
2762         Выходит из ближайшего цикла или switch — break;
2764       Ветка SYMS_CvSymKind_LPROC32_ID
2765       Ветка SYMS_CvSymKind_GPROC32_ID
2766       Ветка SYMS_CvSymKind_LPROC32
2767       Ветка SYMS_CvSymKind_GPROC32
2769         Объявляет — SYMS_CvProc32 proc32 = {0};
2770         Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &proc32))
2771           Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, proc32.sec);
2773           Объявляет — SYMS_U64Range range = {0};
2774           Записывает в range.min значение section_voff + proc32.off
2775           Записывает в range.max значение range.min + proc32.len
2777           Записывает в result.count значение 1
2778           Записывает в result.ranges значение syms_push_array(arena, SYMS_U64Range, 1)
2779           Записывает в result.ranges[0] значение range
2781         Выходит из ближайшего цикла или switch — break;
2783       Ветка SYMS_CvSymKind_BLOCK32
2785         Объявляет — SYMS_CvBlock32 block32 = {0};
2786         Если (syms_msf_read_struct_in_range(data, msf, element.range, 0, &block32))
2787           Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, block32.sec);
2789           Объявляет — SYMS_U64Range range = {0};
2790           Записывает в range.min значение section_voff + block32.off
2791           Записывает в range.max значение range.min + block32.len
2793           Записывает в result.count значение 1
2794           Записывает в result.ranges значение syms_push_array(arena, SYMS_U64Range, 1)
2795           Записывает в result.ranges[0] значение range
2797         Выходит из ближайшего цикла или switch — break;
2802 Возвращает (result)
```

<a id="sym-1579090"></a>

## syms_pdb_scope_children_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2806 · function

```
SYMS_API SYMS_SymbolIDArray syms_pdb_scope_children_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 2806–2850

```
2809 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
2810 Объявляет — SYMS_SymbolIDList list = {0};
2811 Если (!unit->leaf_set)
2813   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2816   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2817   Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(id));
2820   Если (stub != 0)
2821     Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
2822     Выбор ветви — switch (element.kind)
2823       Ветка default
2823         Выходит из ближайшего цикла или switch — break;
2825       Ветка SYMS_CvSymKind_LPROC32_ID
2826       Ветка SYMS_CvSymKind_GPROC32_ID
2827       Ветка SYMS_CvSymKind_LPROC32
2828       Ветка SYMS_CvSymKind_GPROC32
2829       Ветка SYMS_CvSymKind_BLOCK32
2831         Цикл — for (SYMS_CvStub *child = stub->first; child != 0; child = child->sibling_next)
2834           Объявляет — SYMS_SymbolIDNode *node = syms_push_array(arena, SYMS_SymbolIDNode, 1);
2835           Вызывает SYMS_QueuePush(list.first, list.last, node)
2836           Записывает в node->id значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Off, child->off)
2837           Обновляет list.count операцией += с 1
2839         Выходит из ближайшего цикла или switch — break;
2845 Объявляет — SYMS_SymbolIDArray result = syms_sid_array_from_list(arena, &list);
2847 Вызывает syms_release_scratch(scratch)
2849 Возвращает (result)
```

<a id="sym-1579091"></a>

## syms_pdb_sig_info_from_sig_index

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2857 · function

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_sig_index(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvTypeIndex index)
```

AST · строки 2857–2944

```
2859 Объявляет — SYMS_SigInfo result = {0};
2861 Если (unit->leaf_set)
2863   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2866   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2869   Объявляет — SYMS_CvTypeIndex arg_itype = 0;
2870   Объявляет — SYMS_CvTypeIndex ret_itype = 0;
2871   Объявляет — SYMS_CvTypeIndex this_itype = 0;
2874   Объявляет — SYMS_CvStub *sig_stub = syms_cv_stub_from_unit_index(unit, index);
2875   Если (sig_stub != 0)
2876     Объявляет — SYMS_CvElement sig_element = syms_cv_element(data, msf, range, sig_stub->off, 1);
2877     Выбор ветви — switch (sig_element.kind)
2878       Ветка SYMS_CvLeaf_PROCEDURE
2880         Объявляет — SYMS_CvLeafProcedure proc = {0};
2881         Вызывает syms_msf_read_struct_in_range(data, msf, sig_element.range, 0, &proc)
2882         Записывает в arg_itype значение proc.arg_itype
2883         Записывает в ret_itype значение proc.ret_itype
2884         Выходит из ближайшего цикла или switch — break;
2886       Ветка SYMS_CvLeaf_MFUNCTION
2888         Объявляет — SYMS_CvLeafMFunction mfunc = {0};
2889         Вызывает syms_msf_read_struct_in_range(data, msf, sig_element.range, 0, &mfunc)
2890         Записывает в arg_itype значение mfunc.arg_itype
2891         Записывает в ret_itype значение mfunc.ret_itype
2892         Записывает в this_itype значение mfunc.this_itype
2893         Выходит из ближайшего цикла или switch — break;
2899   Объявляет — SYMS_CvLeafArgList args_list = {0};
2900   Объявляет — SYMS_MsfRange args_list_range = {0};
2901   Если (arg_itype != 0)
2902     Объявляет — SYMS_CvStub *args_stub = syms_cv_stub_from_unit_index(unit, arg_itype);
2903     Если (args_stub != 0)
2904       Объявляет — SYMS_CvElement args_element = syms_cv_element(data, msf, range, args_stub->off, 1);
2905       Если (args_element.kind == SYMS_CvLeaf_ARGLIST)
2906         Вызывает syms_msf_read_struct_in_range(data, msf, args_element.range, 0, &args_list)
2907         Записывает в args_list_range значение syms_msf_sub_range(args_element.range, sizeof(args_list), args_element.range.size - sizeof(args_list))
2915   Объявляет — SYMS_SymbolIDArray param_array = {0};
2916   Если (args_list.count > 0)
2917     Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
2918     Объявляет — SYMS_String8 args_list_data = syms_msf_read_whole_range(scratch.arena, data, msf, args_list_range);
2920     Объявляет — SYMS_CvTypeIndex *ti_array = (SYMS_CvTypeIndex*)args_list_data.str;
2921     Объявляет — SYMS_U32 data_max_count = args_list_data.size/sizeof(SYMS_CvTypeIndex);
2922     Объявляет — SYMS_U32 count = SYMS_ClampTop(args_list.count, data_max_count);
2924     Объявляет — SYMS_SymbolID *ids = syms_push_array(arena, SYMS_SymbolID, count);
2925     Объявляет — SYMS_SymbolID *id_ptr = ids;
2926     Объявляет — SYMS_CvTypeIndex *ti = ti_array;
2927     Цикл — for (SYMS_U32 i = 0; i < count; i += 1, ti += 1, id_ptr += 1)
2928       Записывает в *id_ptr значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, *ti)
2931     Записывает в param_array.ids значение ids
2932     Записывает в param_array.count значение count
2933     Вызывает syms_release_scratch(scratch)
2936   Записывает в result.uid значение unit->uid
2937   Записывает в result.param_type_ids значение param_array
2938   Записывает в result.return_type_id значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, ret_itype)
2939   Записывает в result.this_type_id значение SYMS_ID_u32_u32(SYMS_CvSymbolIDKind_Index, this_itype)
2943 Возвращает (result)
```

<a id="sym-1579092"></a>

## syms_pdb_sig_info_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 2948 · function

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 2948–3000

```
2950 Объявляет — SYMS_SigInfo result = {0};
2952 Если (unit->leaf_set)
2954   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
2955   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
2958   Если (SYMS_ID_u32_0(id) == SYMS_CvSymbolIDKind_Off)
2959     Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(unit, SYMS_ID_u32_1(id));
2960     Если (stub != 0)
2961       Объявляет — SYMS_U32 lf_off = stub->off;
2962       Объявляет — SYMS_CvLeaf lf_kind = 0;
2963       Вызывает syms_msf_read_struct_in_range(data, msf, range, lf_off, &lf_kind)
2965       Объявляет — SYMS_U32 data_off = lf_off + sizeof(lf_kind);
2967       Выбор ветви — switch (lf_kind)
2968         Ветка SYMS_CvLeaf_METHOD
2970           Объявляет — SYMS_CvLeafMethod method = {0};
2971           Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &method)
2973           Объявляет — SYMS_CvStub *method_list_stub = syms_cv_stub_from_unit_index(unit, method.itype_list);
2975           Если (method_list_stub != 0)
2976             Объявляет — SYMS_U32 rec_off = method_list_stub->off + SYMS_ID_u16_1(id);
2977             Объявляет — SYMS_CvMethod methodrec = {0};
2978             Вызывает syms_msf_read_struct_in_range(data, msf, range, rec_off, &methodrec)
2979             Записывает в result значение syms_pdb_sig_info_from_sig_index(arena, data, dbg, unit, methodrec.itype)
2981           Выходит из ближайшего цикла или switch — break;
2983         Ветка SYMS_CvLeaf_ONEMETHOD
2985           Объявляет — SYMS_CvLeafOneMethod onemethod = {0};
2986           Вызывает syms_msf_read_struct_in_range(data, msf, range, data_off, &onemethod)
2987           Записывает в result значение syms_pdb_sig_info_from_sig_index(arena, data, dbg, unit, onemethod.itype)
2988           Выходит из ближайшего цикла или switch — break;
2994   Иначе
2995     Записывает в result значение syms_pdb_sig_info_from_sig_index(arena, data, dbg, unit, SYMS_ID_u32_1(id))
2999 Возвращает (result)
```

<a id="sym-1579093"></a>

## syms_pdb_file_name_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3007 · function

```
SYMS_API SYMS_String8 syms_pdb_file_name_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid,SYMS_FileID id)
```

AST · строки 3007–3052

```
3010 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
3013 Объявляет — SYMS_String8 result = {0};
3014 Выбор ветви — switch (SYMS_ID_u32_0(id))
3015   Ветка SYMS_CvFileIDKind_IPIOff
3017     Объявляет — SYMS_PdbTpiAccel *ipi = &dbg->ipi;
3018     Объявляет — SYMS_MsfRange ipi_range = syms_msf_range_from_sn(msf, ipi->type_sn);
3019     Записывает в result значение syms_msf_read_zstring_in_range(arena, data, msf, ipi_range, SYMS_ID_u32_1(id))
3020     Выходит из ближайшего цикла или switch — break;
3022   Ветка SYMS_CvFileIDKind_IPIStringID
3024     Объявляет — SYMS_PdbTpiAccel *ipi = &dbg->ipi;
3025     Объявляет — SYMS_MsfRange ipi_range = syms_msf_range_from_sn(msf, ipi->type_sn);
3026     Объявляет — SYMS_U32 src_item_off = syms_pdb_tpi_off_from_ti(data, msf, ipi, SYMS_ID_u32_1(id));
3027     Объявляет — SYMS_CvElement src_element = syms_cv_element(data, msf, ipi_range, src_item_off, 1);
3028     Если (src_element.kind == SYMS_CvLeaf_STRING_ID)
3029       Объявляет — SYMS_CvLeafStringId string_id = {0};
3030       Если (syms_msf_read_struct_in_range(data, msf, src_element.range, 0, &string_id))
3031         Записывает в result значение syms_msf_read_zstring_in_range(arena, data, msf, src_element.range, sizeof(string_id))
3034     Выходит из ближайшего цикла или switch — break;
3036   Ветка SYMS_CvFileIDKind_StrTblOff
3038     Записывает в result значение syms_pdb_strtbl_string_from_off(arena, data, dbg, SYMS_ID_u32_1(id))
3039     Выходит из ближайшего цикла или switch — break;
3041   Ветка SYMS_CvFileIDKind_C11Off
3043     Объявляет — SYMS_PdbCompUnit *comp_unit = syms_pdb_comp_unit_from_id(unit_set, uid);
3044     Объявляет — SYMS_MsfRange c11_range = syms_pdb_msf_range_from_comp_unit(comp_unit, SYMS_PdbCompUnitRange_C11);
3045     Объявляет — SYMS_U32 off = SYMS_ID_u32_1(id);
3046     Вызывает syms_msf_read_in_range(data, msf, c11_range, off, 1, &result.size)
3047     Записывает в result.str значение syms_push_array(arena, SYMS_U8, result.size)
3048     Вызывает syms_msf_read_in_range(data, msf, c11_range, off + 1, result.size, result.str)
3049     Выходит из ближайшего цикла или switch — break;
3051 Возвращает (result)
```

<a id="sym-1579094"></a>

## syms_pdb_line_parse_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3055 · function

```
SYMS_API SYMS_LineParseOut syms_pdb_line_parse_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 3055–3092

```
3057 Объявляет — SYMS_LineParseOut result = {0};
3060 Объявляет — SYMS_PdbCompUnit *comp_unit = syms_pdb_comp_unit_from_id(unit_set, uid);
3061 Если (comp_unit != 0)
3062   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
3065   Объявляет — SYMS_CvLineTableLoose loose = {0};
3067   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
3070   Объявляет — SYMS_MsfRange c13_range = syms_pdb_msf_range_from_comp_unit(comp_unit, SYMS_PdbCompUnitRange_C13);
3071   Если (c13_range.size > 0)
3072     Объявляет — SYMS_CvC13SubSectionList list = {0};
3073     Вызывает syms_cv_c13_sub_sections_from_range(scratch.arena, data, msf, c13_range, &list)
3074     Вызывает syms_cv_loose_lines_from_c13(scratch.arena, data, msf, c13_range, list.first, dbg->section_voffs, dbg->section_count, &loose)
3079   Объявляет — SYMS_MsfRange c11_range = syms_pdb_msf_range_from_comp_unit(comp_unit, SYMS_PdbCompUnitRange_C11);
3080   Если (c11_range.size > 0)
3081     Вызывает syms_cv_loose_lines_from_c11(scratch.arena, data, msf, c11_range, dbg->section_voffs, dbg->section_count, &loose)
3086   Записывает в result значение syms_cv_line_parse_from_loose(arena, &loose)
3088   Вызывает syms_release_scratch(scratch)
3091 Возвращает (result)
```

<a id="sym-1579095"></a>

## syms_pdb_type_map_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3099 · function

```
SYMS_API SYMS_PdbMapAccel * syms_pdb_type_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST · строки 3099–3104

```
3100 Объявляет — SYMS_PdbMapAccel *result = syms_push_array(arena, SYMS_PdbMapAccel, 1);
3101 Записывает в result->format значение SYMS_FileFormat_PDB
3102 Записывает в result->uid значение SYMS_PdbPseudoUnit_TPI
3103 Возвращает (result)
```

<a id="sym-1579096"></a>

## syms_pdb_unmangled_symbol_map_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3107 · function

```
SYMS_API SYMS_PdbMapAccel * syms_pdb_unmangled_symbol_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST · строки 3107–3112

```
3108 Объявляет — SYMS_PdbMapAccel *result = syms_push_array(arena, SYMS_PdbMapAccel, 1);
3109 Записывает в result->format значение SYMS_FileFormat_PDB
3110 Записывает в result->uid значение SYMS_PdbPseudoUnit_SYM
3111 Возвращает (result)
```

<a id="sym-1579097"></a>

## syms_pdb_partner_uid_from_map

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3115 · function

```
SYMS_API SYMS_UnitID syms_pdb_partner_uid_from_map(SYMS_PdbMapAccel * map)
```

AST · строки 3115–3117

```
3116 Возвращает (map->uid)
```

<a id="sym-1579098"></a>

## syms_pdb_usid_list_from_string

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3120 · function

```
SYMS_API SYMS_USIDList syms_pdb_usid_list_from_string(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_PdbMapAccel * map,SYMS_String8 string)
```

AST · строки 3120–3137

```
3122 Объявляет — SYMS_USIDList result = {0};
3123 Если (unit->format == SYMS_FileFormat_PDB)
3124   Выбор ветви — switch (map->uid)
3125     Ветка SYMS_PdbPseudoUnit_SYM
3127       Записывает в result значение syms_pdb_symbols_from_name(arena, data, dbg->msf, &dbg->gsi, unit, string)
3128       Выходит из ближайшего цикла или switch — break;
3130     Ветка SYMS_PdbPseudoUnit_TPI
3132       Записывает в result значение syms_pdb_types_from_name(arena, data, dbg, unit, string)
3133       Выходит из ближайшего цикла или switch — break;
3136 Возвращает (result)
```

<a id="sym-1579099"></a>

## syms_pdb_link_names_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3144 · function

```
SYMS_API SYMS_UnitID syms_pdb_link_names_uid(void)
```

AST · строки 3144–3146

```
3145 Возвращает (SYMS_PdbPseudoUnit_SYM)
```

<a id="sym-1579100"></a>

## syms_pdb_link_map_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3149 · function

```
SYMS_API SYMS_PdbLinkMapAccel * syms_pdb_link_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

AST · строки 3149–3153

```
3150 Объявляет — SYMS_PdbLinkMapAccel *result = syms_push_array(arena, SYMS_PdbLinkMapAccel, 1);
3151 Записывает в result->format значение SYMS_FileFormat_PDB
3152 Возвращает (result)
```

<a id="sym-1579101"></a>

## syms_pdb_voff_from_link_name

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3156 · function

```
SYMS_API SYMS_U64 syms_pdb_voff_from_link_name(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbLinkMapAccel * map,SYMS_CvUnitAccel * link_unit,SYMS_String8 name)
```

AST · строки 3156–3198

```
3158 Объявляет — SYMS_U64 result = 0;
3161 Объявляет — SYMS_MsfAccel *msf = dbg->msf;
3162 Объявляет — SYMS_PdbGsiAccel *psi = &dbg->psi;
3164 Если (psi->bucket_count > 0)
3166   Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, link_unit->sn);
3169   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
3172   Объявляет — SYMS_U32 name_hash = syms_pdb_hashV1(name);
3173   Объявляет — SYMS_U32 bucket_index = name_hash%psi->bucket_count;
3176   Цикл — for (SYMS_PdbChain *bucket = psi->buckets[bucket_index]; bucket != 0; bucket = bucket->next)
3179     Объявляет — SYMS_U32 off = bucket->v;
3180     Объявляет — SYMS_CvStub *stub = syms_cv_stub_from_unit_off(link_unit, off);
3181     Если (stub != 0 && syms_string_match(stub->name, name, 0))
3182       Объявляет — SYMS_CvElement element = syms_cv_element(data, msf, range, stub->off, 1);
3183       Если (element.kind == SYMS_CvSymKind_PUB32)
3184         Объявляет — SYMS_CvPubsym32 pub = {0};
3185         Вызывает syms_msf_read_struct_in_range(data, msf, element.range, 0, &pub)
3186         Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, pub.sec);
3187         Записывает в result значение section_voff + pub.off
3188         Выходит из ближайшего цикла или switch — break;
3194   Вызывает syms_release_scratch(scratch)
3197 Возвращает (result)
```

<a id="sym-1579102"></a>

## syms_pdb_link_name_array_from_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3201 · function

```
SYMS_API SYMS_LinkNameRecArray syms_pdb_link_name_array_from_unit(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit)
```

AST · строки 3201–3243

```
3203 Объявляет — SYMS_LinkNameRecArray result = {0};
3205 Если (unit->pub_count != 0)
3207   Объявляет — SYMS_MsfAccel *msf = dbg->msf;
3210   Объявляет — SYMS_U64 count = unit->pub_count;
3211   Объявляет — SYMS_LinkNameRec *rec = syms_push_array(arena, SYMS_LinkNameRec, count);
3214   Объявляет — SYMS_LinkNameRec *rec_ptr = rec;
3215   Объявляет — SYMS_CvStub **stub_opl = unit->pub_stubs + count;
3216   Цикл — for (SYMS_CvStub **stub_ptr = unit->pub_stubs; stub_ptr < stub_opl; stub_ptr += 1, rec_ptr += 1)
3217     Объявляет — SYMS_CvStub *stub = *stub_ptr;
3220     Объявляет — SYMS_String8 name = stub->name;
3221     Объявляет — SYMS_U64 voff = 0;
3223     Объявляет — SYMS_MsfRange range = syms_msf_range_from_sn(msf, unit->sn);
3224     Объявляет — SYMS_CvElement sig_element = syms_cv_element(data, msf, range, stub->off, 1);
3225     Объявляет — SYMS_CvPubsym32 pubsym32 = {0};
3226     Если (syms_msf_read_struct_in_range(data, msf, sig_element.range, 0, &pubsym32))
3227       Объявляет — SYMS_U64 section_voff = syms_pdb_voff_from_section_n(dbg, pubsym32.sec);
3228       Записывает в voff значение section_voff + pubsym32.off
3233     Записывает в rec_ptr->name значение syms_push_string_copy(arena, name)
3234     Записывает в rec_ptr->voff значение voff
3238   Записывает в result.recs значение rec
3239   Записывает в result.count значение count
3242 Возвращает (result)
```

<a id="sym-1579103"></a>

## syms_pdb_type_kind_from_cv_pointer_mode

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3249 · function

```
SYMS_API SYMS_TypeKind syms_pdb_type_kind_from_cv_pointer_mode(SYMS_CvPointerMode mode)
```

AST · строки 3249–3260

```
3250 Объявляет — SYMS_TypeKind result = SYMS_TypeKind_Null;
3251 Выбор ветви — switch (mode)
3252   Ветка default
3252     Выходит из ближайшего цикла или switch — break;
3253   Ветка SYMS_CvPointerMode_PTR
3253     Записывает в result значение SYMS_TypeKind_Ptr
3253     Выходит из ближайшего цикла или switch — break;
3254   Ветка SYMS_CvPointerMode_LVREF
3254     Записывает в result значение SYMS_TypeKind_LValueReference
3254     Выходит из ближайшего цикла или switch — break;
3255   Ветка SYMS_CvPointerMode_RVREF
3255     Записывает в result значение SYMS_TypeKind_RValueReference
3255     Выходит из ближайшего цикла или switch — break;
3256   Ветка SYMS_CvPointerMode_PMEM
3257   Ветка SYMS_CvPointerMode_PMFUNC
3257     Записывает в result значение SYMS_TypeKind_MemberPtr
3257     Выходит из ближайшего цикла или switch — break;
3259 Возвращает (result)
```

<a id="sym-1579104"></a>

## syms_pdb_modifier_from_cv_pointer_attribs

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3263 · function

```
SYMS_API SYMS_TypeModifiers syms_pdb_modifier_from_cv_pointer_attribs(SYMS_CvPointerAttribs attribs)
```

AST · строки 3263–3284

```
3264 Объявляет — SYMS_TypeModifiers result = 0;
3265 Если (attribs & SYMS_CvPointerAttrib_IS_VOLATILE)
3266   Обновляет result операцией |= с SYMS_TypeModifier_Volatile
3268 Если (attribs & SYMS_CvPointerAttrib_IS_CONST)
3269   Обновляет result операцией |= с SYMS_TypeModifier_Const
3271 Если (attribs & SYMS_CvPointerAttrib_IS_UNALIGNED)
3272   Обновляет result операцией |= с SYMS_TypeModifier_Packed
3274 Если (attribs & SYMS_CvPointerAttrib_IS_RESTRICTED)
3275   Обновляет result операцией |= с SYMS_TypeModifier_Restrict
3277 Если (attribs & SYMS_CvPointerAttrib_IS_LREF)
3278   Обновляет result операцией |= с SYMS_TypeModifier_Reference
3280 Если (attribs & SYMS_CvPointerAttrib_IS_RREF)
3281   Обновляет result операцией |= с SYMS_TypeModifier_RValueReference
3283 Возвращает (result)
```

<a id="sym-1579105"></a>

## syms_pdb_modifier_from_cv_modifier_flags

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3287 · function

```
SYMS_API SYMS_TypeModifiers syms_pdb_modifier_from_cv_modifier_flags(SYMS_CvModifierFlags flags)
```

AST · строки 3287–3299

```
3288 Объявляет — SYMS_TypeModifiers result = 0;
3289 Если (flags & SYMS_CvModifierFlag_VOLATILE)
3290   Обновляет result операцией |= с SYMS_TypeModifier_Volatile
3292 Если (flags & SYMS_CvModifierFlag_CONST)
3293   Обновляет result операцией |= с SYMS_TypeModifier_Const
3295 Если (flags & SYMS_CvModifierFlag_UNALIGNED)
3296   Обновляет result операцией |= с SYMS_TypeModifier_Packed
3298 Возвращает (result)
```

<a id="sym-1579106"></a>

## syms_pdb_call_convention_from_cv_call_kind

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.c, строка 3302 · function

```
SYMS_API SYMS_CallConvention syms_pdb_call_convention_from_cv_call_kind(SYMS_CvCallKind kind)
```

AST · строки 3302–3331

```
3303 Объявляет — SYMS_CallConvention result = SYMS_CallConvention_NULL;
3304 Выбор ветви — switch (kind)
3305   Ветка SYMS_CvCallKind_NEAR_C
3305     Записывает в result значение SYMS_CallConvention_NEAR_C
3305     Выходит из ближайшего цикла или switch — break;
3306   Ветка SYMS_CvCallKind_FAR_C
3306     Записывает в result значение SYMS_CallConvention_FAR_C
3306     Выходит из ближайшего цикла или switch — break;
3307   Ветка SYMS_CvCallKind_NEAR_PASCAL
3307     Записывает в result значение SYMS_CallConvention_NEAR_PASCAL
3307     Выходит из ближайшего цикла или switch — break;
3308   Ветка SYMS_CvCallKind_FAR_PASCAL
3308     Записывает в result значение SYMS_CallConvention_FAR_PASCAL
3308     Выходит из ближайшего цикла или switch — break;
3309   Ветка SYMS_CvCallKind_NEAR_FAST
3309     Записывает в result значение SYMS_CallConvention_NEAR_FAST
3309     Выходит из ближайшего цикла или switch — break;
3310   Ветка SYMS_CvCallKind_FAR_FAST
3310     Записывает в result значение SYMS_CallConvention_FAR_FAST
3310     Выходит из ближайшего цикла или switch — break;
3311   Ветка SYMS_CvCallKind_NEAR_STD
3311     Записывает в result значение SYMS_CallConvention_NEAR_STD
3311     Выходит из ближайшего цикла или switch — break;
3312   Ветка SYMS_CvCallKind_FAR_STD
3312     Записывает в result значение SYMS_CallConvention_FAR_STD
3312     Выходит из ближайшего цикла или switch — break;
3313   Ветка SYMS_CvCallKind_NEAR_SYS
3313     Записывает в result значение SYMS_CallConvention_NEAR_SYS
3313     Выходит из ближайшего цикла или switch — break;
3314   Ветка SYMS_CvCallKind_FAR_SYS
3314     Записывает в result значение SYMS_CallConvention_FAR_SYS
3314     Выходит из ближайшего цикла или switch — break;
3315   Ветка SYMS_CvCallKind_THISCALL
3315     Записывает в result значение SYMS_CallConvention_THISCALL
3315     Выходит из ближайшего цикла или switch — break;
3316   Ветка SYMS_CvCallKind_MIPSCALL
3316     Записывает в result значение SYMS_CallConvention_MIPSCALL
3316     Выходит из ближайшего цикла или switch — break;
3317   Ветка SYMS_CvCallKind_GENERIC
3317     Записывает в result значение SYMS_CallConvention_GENERIC
3317     Выходит из ближайшего цикла или switch — break;
3318   Ветка SYMS_CvCallKind_ALPHACALL
3318     Записывает в result значение SYMS_CallConvention_ALPHACALL
3318     Выходит из ближайшего цикла или switch — break;
3319   Ветка SYMS_CvCallKind_PPCCALL
3319     Записывает в result значение SYMS_CallConvention_PPCCALL
3319     Выходит из ближайшего цикла или switch — break;
3320   Ветка SYMS_CvCallKind_SHCALL
3320     Записывает в result значение SYMS_CallConvention_SHCALL
3320     Выходит из ближайшего цикла или switch — break;
3321   Ветка SYMS_CvCallKind_ARMCALL
3321     Записывает в result значение SYMS_CallConvention_ARMCALL
3321     Выходит из ближайшего цикла или switch — break;
3322   Ветка SYMS_CvCallKind_AM33CALL
3322     Записывает в result значение SYMS_CallConvention_AM33CALL
3322     Выходит из ближайшего цикла или switch — break;
3323   Ветка SYMS_CvCallKind_TRICALL
3323     Записывает в result значение SYMS_CallConvention_TRICALL
3323     Выходит из ближайшего цикла или switch — break;
3324   Ветка SYMS_CvCallKind_SH5CALL
3324     Записывает в result значение SYMS_CallConvention_SH5CALL
3324     Выходит из ближайшего цикла или switch — break;
3325   Ветка SYMS_CvCallKind_M32RCALL
3325     Записывает в result значение SYMS_CallConvention_M32RCALL
3325     Выходит из ближайшего цикла или switch — break;
3326   Ветка SYMS_CvCallKind_CLRCALL
3326     Записывает в result значение SYMS_CallConvention_CLRCALL
3326     Выходит из ближайшего цикла или switch — break;
3327   Ветка SYMS_CvCallKind_INLINE
3327     Записывает в result значение SYMS_CallConvention_INLINE
3327     Выходит из ближайшего цикла или switch — break;
3328   Ветка SYMS_CvCallKind_NEAR_VECTOR
3328     Записывает в result значение SYMS_CallConvention_NEAR_VECTOR
3328     Выходит из ближайшего цикла или switch — break;
3330 Возвращает (result)
```

<a id="sym-1579107"></a>

## syms_pdb_tpi__hint_from_index

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 175 · prototype

```
SYMS_API SYMS_PdbTpiOffRange syms_pdb_tpi__hint_from_index(SYMS_PdbTpiAccel * tpi,SYMS_CvTypeIndex ti)
```

Комментарий исходника

```
- tpi accel helpers
```

<a id="sym-1579108"></a>

## syms_pdb_tpi__fill_off_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 176 · prototype

```
SYMS_API void syms_pdb_tpi__fill_off_range(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_PdbTpiAccel * tpi,SYMS_PdbTpiOffRange * fill)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 200](symbols-1580.md#sym-1579030)

<a id="sym-1579109"></a>

## syms_pdb_tpi_accel_from_sn

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 180 · prototype

```
SYMS_API SYMS_PdbTpiAccel syms_pdb_tpi_accel_from_sn(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

Комментарий исходника

```
- tpi accel
```

<a id="sym-1579110"></a>

## syms_pdb_tpi_off_from_ti

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 182 · prototype

```
SYMS_API SYMS_U32 syms_pdb_tpi_off_from_ti(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_PdbTpiAccel * tpi,SYMS_CvTypeIndex ti)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579111"></a>

## syms_pdb_tpi_base_off

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 184 · prototype

```
SYMS_API SYMS_U32 syms_pdb_tpi_base_off(SYMS_PdbTpiAccel * tpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579112"></a>

## syms_pdb_tpi_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 185 · prototype

```
SYMS_API SYMS_MsfRange syms_pdb_tpi_range(SYMS_MsfAccel * msf,SYMS_PdbTpiAccel * tpi)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579113"></a>

## syms_pdb_types_from_name

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 188 · prototype

```
SYMS_API SYMS_USIDList syms_pdb_types_from_name(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_String8 name)
```

Комментарий исходника

```
- tpi name lookups
```

<a id="sym-1579114"></a>

## syms_pdb_gsi_accel_from_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 196 · prototype

```
SYMS_API SYMS_PdbGsiAccel syms_pdb_gsi_accel_from_range(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfRange range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579115"></a>

## syms_pdb_gsi_part_from_psi_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 198 · prototype

```
SYMS_API SYMS_MsfRange syms_pdb_gsi_part_from_psi_range(SYMS_MsfRange psi_range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579116"></a>

## syms_pdb_symbols_from_name

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 200 · prototype

```
SYMS_API SYMS_USIDList syms_pdb_symbols_from_name(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_PdbGsiAccel * gsi,SYMS_CvUnitAccel * unit,SYMS_String8 name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579117"></a>

## syms_pdb_dbi_from_msf

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 209 · prototype

```
SYMS_API SYMS_PdbDbiAccel syms_pdb_dbi_from_msf(SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

Комментарий исходника

```
pdb specific parsing
```

<a id="sym-1579118"></a>

## syms_pdb_dbi_sub_range

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 211 · prototype

```
SYMS_API SYMS_MsfRange syms_pdb_dbi_sub_range(SYMS_PdbDbiAccel * dbi,SYMS_MsfStreamNumber sn,SYMS_PdbDbiRange n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579119"></a>

## syms_pdb_dbi_stream

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 213 · prototype

```
SYMS_API SYMS_MsfRange syms_pdb_dbi_stream(SYMS_MsfAccel * msf,SYMS_PdbDbiAccel * dbi,SYMS_PdbDbiStream n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579120"></a>

## syms_pdb_parse_info

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 215 · prototype

```
SYMS_API SYMS_PdbInfoTable syms_pdb_parse_info(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579121"></a>

## syms_pdb_named_stream_array

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 216 · prototype

```
SYMS_API SYMS_PdbNamedStreamArray syms_pdb_named_stream_array(SYMS_PdbInfoTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579122"></a>

## syms_pdb_dbi_parse_strtbl

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 217 · prototype

```
SYMS_API SYMS_PdbStrtblAccel syms_pdb_dbi_parse_strtbl(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_MsfStreamNumber sn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579123"></a>

## syms_pdb_strtbl_string_from_off

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 221 · prototype

```
SYMS_API SYMS_String8 syms_pdb_strtbl_string_from_off(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_U32 off)
```

Комментарий исходника

```
pdb specific api
```

<a id="sym-1579124"></a>

## syms_pdb_strtbl_string_from_index

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 223 · prototype

```
SYMS_API SYMS_String8 syms_pdb_strtbl_string_from_index(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbStringIndex n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579125"></a>

## syms_pdb_file_accel_from_data

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 227 · prototype

```
SYMS_API SYMS_PdbFileAccel * syms_pdb_file_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

Комментарий исходника

```
main api
```

<a id="sym-1579126"></a>

## syms_pdb_dbg_accel_from_file

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 228 · prototype

```
SYMS_API SYMS_PdbDbgAccel * syms_pdb_dbg_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbFileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579127"></a>

## syms_pdb_arch_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 236 · prototype

```
SYMS_API SYMS_Arch syms_pdb_arch_from_dbg(SYMS_PdbDbgAccel * dbg)
```

Комментарий исходника

```
main api
```

<a id="sym-1579128"></a>

## syms_pdb_ext_match_key_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 242 · prototype

```
SYMS_API SYMS_ExtMatchKey syms_pdb_ext_match_key_from_dbg(SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579129"></a>

## syms_pdb_coff_section_header

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 249 · prototype

```
SYMS_API SYMS_CoffSectionHeader syms_pdb_coff_section_header(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_U64 n)
```

Комментарий исходника

```
pdb specific
```

<a id="sym-1579130"></a>

## syms_pdb_voff_from_section_n

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 251 · prototype

```
SYMS_API SYMS_U64 syms_pdb_voff_from_section_n(SYMS_PdbDbgAccel * dbg,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579131"></a>

## syms_pdb_sec_info_array_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 254 · prototype

```
SYMS_API SYMS_SecInfoArray syms_pdb_sec_info_array_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Комментарий исходника

```
main api
```

<a id="sym-1579132"></a>

## syms_pdb_comp_unit_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 261 · prototype

```
SYMS_API SYMS_PdbCompUnit * syms_pdb_comp_unit_from_id(SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID id)
```

Комментарий исходника

```
pdb specific
```

<a id="sym-1579133"></a>

## syms_pdb_msf_range_from_comp_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 262 · prototype

```
SYMS_API SYMS_MsfRange syms_pdb_msf_range_from_comp_unit(SYMS_PdbCompUnit * unit,SYMS_PdbCompUnitRange n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579134"></a>

## syms_pdb_unit_set_accel_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 266 · prototype

```
SYMS_API SYMS_PdbUnitSetAccel * syms_pdb_unit_set_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Комментарий исходника

```
main api
```

<a id="sym-1579135"></a>

## syms_pdb_unit_count_from_set

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 268 · prototype

```
SYMS_API SYMS_U64 syms_pdb_unit_count_from_set(SYMS_PdbUnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579136"></a>

## syms_pdb_unit_info_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 269 · prototype

```
SYMS_API SYMS_UnitInfo syms_pdb_unit_info_from_uid(SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579137"></a>

## syms_pdb_unit_names_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 271 · prototype

```
SYMS_API SYMS_UnitNames syms_pdb_unit_names_from_uid(SYMS_Arena * arena,SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579138"></a>

## syms_pdb_unit_ranges_from_set

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 275 · prototype

```
SYMS_API SYMS_UnitRangeArray syms_pdb_unit_ranges_from_set(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579139"></a>

## syms_pdb_unit_features_from_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 279 · prototype

```
SYMS_API SYMS_UnitFeatures syms_pdb_unit_features_from_number(SYMS_PdbUnitSetAccel * unit_set,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579140"></a>

## syms_pdb_pub_sym_accel_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 286 · prototype

```
SYMS_API SYMS_CvUnitAccel * syms_pdb_pub_sym_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Комментарий исходника

```
cv parse
```

<a id="sym-1579141"></a>

## syms_pdb_leaf_accel_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 289 · prototype

```
SYMS_API SYMS_CvUnitAccel * syms_pdb_leaf_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579142"></a>

## syms_pdb_leaf_type_info_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 292 · prototype

```
SYMS_API SYMS_TypeInfo syms_pdb_leaf_type_info_from_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579143"></a>

## syms_pdb_leaf_const_info_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 294 · prototype

```
SYMS_API SYMS_ConstInfo syms_pdb_leaf_const_info_from_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579144"></a>

## syms_pdb_unit_accel_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 298 · prototype

```
SYMS_API SYMS_CvUnitAccel * syms_pdb_unit_accel_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * set,SYMS_UnitID uid)
```

Комментарий исходника

```
main api
```

<a id="sym-1579145"></a>

## syms_pdb_tls_var_uid_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 302 · prototype

```
SYMS_API SYMS_UnitID syms_pdb_tls_var_uid_from_dbg(SYMS_PdbDbgAccel * dbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579146"></a>

## syms_pdb_tls_var_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 303 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_pdb_tls_var_sid_array_from_unit(SYMS_Arena * arena,SYMS_CvUnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579147"></a>

## syms_pdb_symbol_count_from_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 305 · prototype

```
SYMS_API SYMS_U64 syms_pdb_symbol_count_from_unit(SYMS_CvUnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579148"></a>

## syms_pdb_symbol_kind_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 307 · prototype

```
SYMS_API SYMS_SymbolKind syms_pdb_symbol_kind_from_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579149"></a>

## syms_pdb_type_info_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 310 · prototype

```
SYMS_API SYMS_TypeInfo syms_pdb_type_info_from_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579150"></a>

## syms_pdb_const_info_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 312 · prototype

```
SYMS_API SYMS_ConstInfo syms_pdb_const_info_from_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579151"></a>

## syms_pdb_sym_type_from_var_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 319 · prototype

```
SYMS_API SYMS_USID syms_pdb_sym_type_from_var_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Комментарий исходника

```
cv parse
```

<a id="sym-1579152"></a>

## syms_pdb_sym_voff_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 322 · prototype

```
SYMS_API SYMS_U64 syms_pdb_sym_voff_from_var_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579153"></a>

## syms_pdb_reg_section_from_x86_reg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 325 · prototype

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_x86_reg(SYMS_CvReg cv_reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579154"></a>

## syms_pdb_reg_section_from_x64_reg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 326 · prototype

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_x64_reg(SYMS_CvReg cv_reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579155"></a>

## syms_pdb_reg_section_from_arch_reg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 327 · prototype

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_arch_reg(SYMS_Arch arch,SYMS_CvReg cv_reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579156"></a>

## syms_pdb_reg_section_from_framepointer

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 329 · prototype

```
SYMS_API SYMS_RegSection syms_pdb_reg_section_from_framepointer(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_MsfRange range,SYMS_CvStub * framepointer_stub)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579157"></a>

## syms_pdb_type_from_var_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 334 · prototype

```
SYMS_API SYMS_USID syms_pdb_type_from_var_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Комментарий исходника

```
main api
```

<a id="sym-1579158"></a>

## syms_pdb_voff_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 337 · prototype

```
SYMS_API SYMS_U64 syms_pdb_voff_from_var_sid(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579159"></a>

## syms_pdb_location_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 340 · prototype

```
SYMS_API SYMS_Location syms_pdb_location_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579160"></a>

## syms_pdb_location_ranges_from_var_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 343 · prototype

```
SYMS_API SYMS_LocRangeArray syms_pdb_location_ranges_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579161"></a>

## syms_pdb_location_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 347 · prototype

```
SYMS_API SYMS_Location syms_pdb_location_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_LocID loc_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579162"></a>

## syms_pdb__field_list_parse

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 356 · prototype

```
SYMS_API void syms_pdb__field_list_parse(SYMS_Arena * arena,SYMS_String8 data,SYMS_MsfAccel * msf,SYMS_CvUnitAccel * unit,SYMS_U32 index,SYMS_PdbMemStubList * out)
```

Комментарий исходника

```
cv parse
```

<a id="sym-1579163"></a>

## syms_pdb_mems_accel_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 361 · prototype

```
SYMS_API SYMS_CvMemsAccel * syms_pdb_mems_accel_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Комментарий исходника

```
main api
```

<a id="sym-1579164"></a>

## syms_pdb_mem_count_from_mems

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 365 · prototype

```
SYMS_API SYMS_U64 syms_pdb_mem_count_from_mems(SYMS_CvMemsAccel * mems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579165"></a>

## syms_pdb_mem_info_from_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 366 · prototype

```
SYMS_API SYMS_MemInfo syms_pdb_mem_info_from_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvMemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579166"></a>

## syms_pdb_type_from_mem_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 370 · prototype

```
SYMS_API SYMS_USID syms_pdb_type_from_mem_number(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvMemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579167"></a>

## syms_pdb_sig_info_from_mem_number

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 374 · prototype

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_mem_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvMemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579168"></a>

## syms_pdb_enum_member_array_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 378 · prototype

```
SYMS_API SYMS_EnumMemberArray syms_pdb_enum_member_array_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579169"></a>

## syms_pdb_proc_sig_handle_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 387 · prototype

```
SYMS_API SYMS_UnitIDAndSig syms_pdb_proc_sig_handle_from_id(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579170"></a>

## syms_pdb_sig_info_from_handle

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 389 · prototype

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_handle(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SigHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579171"></a>

## syms_pdb_scope_vranges_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 393 · prototype

```
SYMS_API SYMS_U64RangeArray syms_pdb_scope_vranges_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579172"></a>

## syms_pdb_scope_children_from_sid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 396 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_pdb_scope_children_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579173"></a>

## syms_pdb_sig_info_from_sig_index

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 404 · prototype

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_sig_index(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_CvTypeIndex index)
```

Комментарий исходника

```
pdb specific helper
```

<a id="sym-1579174"></a>

## syms_pdb_sig_info_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 408 · prototype

```
SYMS_API SYMS_SigInfo syms_pdb_sig_info_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_SymbolID id)
```

Комментарий исходника

```
main api
```

<a id="sym-1579175"></a>

## syms_pdb_file_name_from_id

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 416 · prototype

```
SYMS_API SYMS_String8 syms_pdb_file_name_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * unit_set,SYMS_UnitID uid,SYMS_FileID id)
```

Комментарий исходника

```
main api
```

<a id="sym-1579176"></a>

## syms_pdb_line_parse_from_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 420 · prototype

```
SYMS_API SYMS_LineParseOut syms_pdb_line_parse_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbUnitSetAccel * set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579177"></a>

## syms_pdb_type_map_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 428 · prototype

```
SYMS_API SYMS_PdbMapAccel * syms_pdb_type_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Комментарий исходника

```
main api
```

<a id="sym-1579178"></a>

## syms_pdb_unmangled_symbol_map_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 429 · prototype

```
SYMS_API SYMS_PdbMapAccel * syms_pdb_unmangled_symbol_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579179"></a>

## syms_pdb_partner_uid_from_map

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 431 · prototype

```
SYMS_API SYMS_UnitID syms_pdb_partner_uid_from_map(SYMS_PdbMapAccel * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579180"></a>

## syms_pdb_usid_list_from_string

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 432 · prototype

```
SYMS_API SYMS_USIDList syms_pdb_usid_list_from_string(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit,SYMS_PdbMapAccel * map,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579181"></a>

## syms_pdb_link_names_uid

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 440 · prototype

```
SYMS_API SYMS_UnitID syms_pdb_link_names_uid(void)
```

Комментарий исходника

```
main api
```

<a id="sym-1579182"></a>

## syms_pdb_link_map_from_dbg

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 442 · prototype

```
SYMS_API SYMS_PdbLinkMapAccel * syms_pdb_link_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579183"></a>

## syms_pdb_voff_from_link_name

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 444 · prototype

```
SYMS_API SYMS_U64 syms_pdb_voff_from_link_name(SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_PdbLinkMapAccel * map,SYMS_CvUnitAccel * link_unit,SYMS_String8 name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579184"></a>

## syms_pdb_link_name_array_from_unit

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 447 · prototype

```
SYMS_API SYMS_LinkNameRecArray syms_pdb_link_name_array_from_unit(SYMS_Arena * arena,SYMS_String8 data,SYMS_PdbDbgAccel * dbg,SYMS_CvUnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579185"></a>

## syms_pdb_type_kind_from_cv_pointer_mode

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 453 · prototype

```
SYMS_API SYMS_TypeKind syms_pdb_type_kind_from_cv_pointer_mode(SYMS_CvPointerMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579186"></a>

## syms_pdb_modifier_from_cv_pointer_attribs

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 454 · prototype

```
SYMS_API SYMS_TypeModifiers syms_pdb_modifier_from_cv_pointer_attribs(SYMS_CvPointerAttribs attribs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579187"></a>

## syms_pdb_modifier_from_cv_modifier_flags

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 455 · prototype

```
SYMS_API SYMS_TypeModifiers syms_pdb_modifier_from_cv_modifier_flags(SYMS_CvModifierFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579188"></a>

## syms_pdb_call_convention_from_cv_call_kind

Source/Runtime/SymsLib/syms/core/pdb/syms_pdb_parser.h, строка 456 · prototype

```
SYMS_API SYMS_CallConvention syms_pdb_call_convention_from_cv_call_kind(SYMS_CvCallKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579189"></a>

## syms_coff_symbol32_from_coff_symbol16

Source/Runtime/SymsLib/syms/core/pe/syms_coff.c, строка 15 · function

```
SYMS_API void syms_coff_symbol32_from_coff_symbol16(SYMS_CoffSymbol32 * sym32,SYMS_CoffSymbol16 * sym16)
```

AST · строки 15–28

```
16 Записывает в sym32->name значение sym16->name
17 Записывает в sym32->value значение sym16->value
18 Если (sym16->section_number == SYMS_COFF_SYMBOL_DEBUG_SECTION_16)
19   Записывает в sym32->section_number значение SYMS_COFF_SYMBOL_DEBUG_SECTION
20 Иначе
20   Если (sym16->section_number == SYMS_COFF_SYMBOL_ABS_SECTION_16)
21     Записывает в sym32->section_number значение SYMS_COFF_SYMBOL_ABS_SECTION
22   Иначе
23     Записывает в sym32->section_number значение (SYMS_U32)sym16->section_number
25 Записывает в sym32->type.v значение sym16->type.v
26 Записывает в sym32->storage_class значение sym16->storage_class
27 Записывает в sym32->aux_symbol_count значение sym16->aux_symbol_count
```

<a id="sym-1579190"></a>

## syms_coff_symbol32_from_coff_symbol16

Source/Runtime/SymsLib/syms/core/pe/syms_coff.h, строка 96 · prototype

```
SYMS_API void syms_coff_symbol32_from_coff_symbol16(SYMS_CoffSymbol32 * sym32,SYMS_CoffSymbol16 * sym16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579191"></a>

## syms_pe_file_accel_from_data

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 10 · function

```
SYMS_API SYMS_PeFileAccel * syms_pe_file_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

AST · строки 10–28

```
12 Объявляет — void *base = data.str;
13 Объявляет — SYMS_U64Range range = {0, data.size};
16 Объявляет — SYMS_DosHeader dos_header = {0};
17 Вызывает syms_based_range_read_struct(base, range, 0, &dos_header)
20 Объявляет — SYMS_PeFileAccel *result = (SYMS_PeFileAccel*)&syms_format_nil;
21 Если (dos_header.magic == SYMS_DOS_MAGIC)
22   Записывает в result значение syms_push_array(arena, SYMS_PeFileAccel, 1)
23   Записывает в result->format значение SYMS_FileFormat_PE
24   Записывает в result->coff_off значение dos_header.coff_file_offset
27 Возвращает (result)
```

<a id="sym-1579192"></a>

## syms_pe_bin_accel_from_file

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 31 · function

```
SYMS_API SYMS_PeBinAccel * syms_pe_bin_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeFileAccel * accel)
```

AST · строки 31–197

```
33 Объявляет — void *base = data.str;
34 Объявляет — SYMS_U64Range range = {0, data.size};
37 Объявляет — SYMS_U32 coff_off = accel->coff_off;
38 Объявляет — SYMS_U32 pe_magic = 0;
39 Вызывает syms_based_range_read_struct(base, range, coff_off, &pe_magic)
42 Объявляет — SYMS_PeBinAccel *result = (SYMS_PeBinAccel*)&syms_format_nil;
43 Если (pe_magic == SYMS_PE_MAGIC)
46   Объявляет — SYMS_U32 coff_header_off = coff_off + sizeof(pe_magic);
47   Объявляет — SYMS_CoffHeader coff_header = {0};
48   Вызывает syms_based_range_read_struct(base, range, coff_header_off, &coff_header)
51   Объявляет — SYMS_U32 optional_size = coff_header.size_of_optional_header;
52   Объявляет — SYMS_U64 after_coff_header_off = coff_header_off + sizeof(coff_header);
53   Объявляет — SYMS_U64 after_optional_header_off = after_coff_header_off + optional_size;
54   Объявляет — SYMS_U64Range optional_range = {0};
55   Записывает в optional_range.min значение SYMS_ClampTop(after_coff_header_off, data.size)
56   Записывает в optional_range.max значение SYMS_ClampTop(after_optional_header_off, data.size)
59   Объявляет — SYMS_U64 sec_array_off = optional_range.max;
60   Объявляет — SYMS_U64 sec_array_raw_opl = sec_array_off + coff_header.section_count*sizeof(SYMS_CoffSectionHeader);
61   Объявляет — SYMS_U64 sec_array_opl = SYMS_ClampTop(sec_array_raw_opl, data.size);
62   Объявляет — SYMS_U64 clamped_sec_count = (sec_array_opl - sec_array_off)/sizeof(SYMS_CoffSectionHeader);
63   Объявляет — SYMS_CoffSectionHeader *sections = (SYMS_CoffSectionHeader*)((SYMS_U8*)base + sec_array_off);
66   Объявляет — SYMS_U64 symbol_array_off = coff_header.pointer_to_symbol_table;
67   Объявляет — SYMS_U64 symbol_count = coff_header.number_of_symbols;
70   Объявляет — SYMS_U64 string_table_off = symbol_array_off + sizeof(SYMS_CoffSymbol16) * symbol_count;
73   Объявляет — SYMS_U16 optional_magic = 0;
74   Объявляет — SYMS_U64 image_base = 0;
75   Объявляет — SYMS_U64 entry_point = 0;
76   Объявляет — SYMS_U32 data_dir_count = 0;
77   Объявляет — SYMS_U64 virt_section_align = 0;
78   Объявляет — SYMS_U64 file_section_align = 0;
79   Объявляет — SYMS_U64Range *data_dir_franges = 0;
80   Если (optional_size > 0)
82     Вызывает syms_based_range_read_struct(base, optional_range, 0, &optional_magic)
85     Объявляет — SYMS_U32 reported_data_dir_offset = 0;
86     Объявляет — SYMS_U32 reported_data_dir_count = 0;
87     Выбор ветви — switch (optional_magic)
88       Ветка SYMS_PE32_MAGIC
90         Объявляет — SYMS_PeOptionalHeader32 pe_optional = {0};
91         Вызывает syms_based_range_read_struct(base, optional_range, 0, &pe_optional)
93         Записывает в image_base значение pe_optional.image_base
94         Записывает в entry_point значение pe_optional.entry_point_va
95         Записывает в virt_section_align значение pe_optional.section_alignment
96         Записывает в file_section_align значение pe_optional.file_alignment
98         Записывает в reported_data_dir_offset значение sizeof(pe_optional)
99         Записывает в reported_data_dir_count значение pe_optional.data_dir_count
100         Выходит из ближайшего цикла или switch — break;
101       Ветка SYMS_PE32PLUS_MAGIC
103         Объявляет — SYMS_PeOptionalHeader32Plus pe_optional = {0};
104         Вызывает syms_based_range_read_struct(base, optional_range, 0, &pe_optional)
106         Записывает в image_base значение pe_optional.image_base
107         Записывает в entry_point значение pe_optional.entry_point_va
108         Записывает в virt_section_align значение pe_optional.section_alignment
109         Записывает в file_section_align значение pe_optional.file_alignment
111         Записывает в reported_data_dir_offset значение sizeof(pe_optional)
112         Записывает в reported_data_dir_count значение pe_optional.data_dir_count
113         Выходит из ближайшего цикла или switch — break;
116     Объявляет — SYMS_U32 data_dir_max = (optional_size - reported_data_dir_offset)/sizeof(SYMS_PeDataDirectory);
117     Записывает в data_dir_count значение SYMS_ClampTop(reported_data_dir_count, data_dir_max)
119     Записывает в data_dir_franges значение syms_push_array(arena, SYMS_U64Range, data_dir_count)
120     Цикл — for (SYMS_U32 dir_idx = 0; dir_idx < data_dir_count; dir_idx += 1)
121       Объявляет — SYMS_U64 dir_offset = optional_range.min + reported_data_dir_offset + sizeof(SYMS_PeDataDirectory)*dir_idx;
122       Объявляет — SYMS_PeDataDirectory dir;
122       Вызывает syms_memzero_struct(&dir)
123       Вызывает syms_based_range_read_struct(base, range, dir_offset, &dir)
124       Объявляет — SYMS_U64 file_off = syms_pe_foff_from_voff(sections, clamped_sec_count, dir.virt_off);
125       Записывает в data_dir_franges[dir_idx] значение syms_make_u64_inrange(range, file_off, dir.virt_size)
130   Объявляет — SYMS_U32 dbg_time = 0;
131   Объявляет — SYMS_U32 dbg_age = 0;
132   Объявляет — SYMS_PeGuid dbg_guid = {0};
133   Объявляет — SYMS_U64 dbg_path_off = 0;
134   Объявляет — SYMS_U64 dbg_path_size = 0;
136   Если (SYMS_PeDataDirectoryIndex_DEBUG < data_dir_count)
138     Объявляет — SYMS_PeDebugDirectory dbg_data = {0};
139     Вызывает syms_based_range_read_struct(base, data_dir_franges[SYMS_PeDataDirectoryIndex_DEBUG], 0, &dbg_data)
141     Если (dbg_data.type == SYMS_PeDebugDirectoryType_CODEVIEW)
142       Объявляет — SYMS_U64 cv_offset = dbg_data.file_offset;
143       Объявляет — SYMS_U32 cv_magic = 0;
144       Вызывает syms_based_range_read_struct(base, range, cv_offset, &cv_magic)
145       Выбор ветви — switch (cv_magic)
146         Ветка default
146           Выходит из ближайшего цикла или switch — break;
147         Ветка SYMS_CODEVIEW_PDB20_MAGIC
149           Объявляет — SYMS_PeCvHeaderPDB20 cv = {0};
150           Вызывает syms_based_range_read_struct(base, range, cv_offset, &cv)
152           Записывает в dbg_time значение cv.time
153           Записывает в dbg_age значение cv.age
154           Записывает в dbg_path_off значение cv_offset + sizeof(cv)
155           Выходит из ближайшего цикла или switch — break;
156         Ветка SYMS_CODEVIEW_PDB70_MAGIC
158           Объявляет — SYMS_PeCvHeaderPDB70 cv = {0};
159           Вызывает syms_based_range_read_struct(base, range, cv_offset, &cv)
160           Записывает в dbg_guid значение cv.guid
161           Записывает в dbg_age значение cv.age
162           Записывает в dbg_path_off значение cv_offset + sizeof(cv)
163           Выходит из ближайшего цикла или switch — break;
165       Если (dbg_path_off > 0)
166         Объявляет — SYMS_String8 dbg_path = syms_based_range_read_string(base, range, dbg_path_off);
167         Записывает в dbg_path_size значение dbg_path.size
173   Записывает в result значение syms_push_array(arena, SYMS_PeBinAccel, 1)
174   Записывает в result->format значение SYMS_FileFormat_PE
175   Записывает в result->image_base значение image_base
176   Записывает в result->entry_point значение entry_point
177   Записывает в result->is_pe32 значение (optional_magic == SYMS_PE32_MAGIC)
178   Записывает в result->virt_section_align значение virt_section_align
179   Записывает в result->file_section_align значение file_section_align
180   Записывает в result->section_array_off значение sec_array_off
181   Записывает в result->section_count значение clamped_sec_count
182   Записывает в result->symbol_array_off значение symbol_array_off
183   Записывает в result->symbol_count значение symbol_count
184   Записывает в result->string_table_off значение string_table_off
185   Записывает в result->dbg_path_off значение dbg_path_off
186   Записывает в result->dbg_path_size значение dbg_path_size
187   Записывает в result->dbg_guid значение dbg_guid
188   Записывает в result->dbg_age значение dbg_age
189   Записывает в result->dbg_time значение dbg_time
190   Записывает в result->arch значение syms_arch_from_coff_machine_type(coff_header.machine)
192   Записывает в result->data_dir_franges значение data_dir_franges
193   Записывает в result->data_dir_count значение data_dir_count
196 Возвращает (result)
```

<a id="sym-1579193"></a>

## syms_pe_arch_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 200 · function

```
SYMS_API SYMS_Arch syms_pe_arch_from_bin(SYMS_PeBinAccel * bin)
```

AST · строки 200–203

```
201 Объявляет — SYMS_Arch result = bin->arch;
202 Возвращает (result)
```

<a id="sym-1579194"></a>

## syms_pe_ext_file_list_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 206 · function

```
SYMS_API SYMS_ExtFileList syms_pe_ext_file_list_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 206–219

```
207 Объявляет — SYMS_ExtFileList result = {0};
208 Если (bin->dbg_path_size > 0 && bin->dbg_path_off + bin->dbg_path_size <= data.size)
209   Объявляет — SYMS_String8 name = {0};
210   Записывает в name.str значение data.str + bin->dbg_path_off
211   Записывает в name.size значение bin->dbg_path_size
212   Объявляет — SYMS_ExtFileNode *node = syms_push_array_zero(arena, SYMS_ExtFileNode, 1);
213   Вызывает SYMS_QueuePush(result.first, result.last, node)
214   Обновляет result.node_count операцией += с 1
215   Записывает в node->ext_file.file_name значение name
216   Вызывает syms_memmove(&node->ext_file.match_key, &bin->dbg_guid, sizeof(bin->dbg_guid))
218 Возвращает (result)
```

<a id="sym-1579195"></a>

## syms_pe_sec_info_array_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 222 · function

```
SYMS_API SYMS_SecInfoArray syms_pe_sec_info_array_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 222–225

```
223 Объявляет — SYMS_SecInfoArray result = syms_pecoff_sec_info_from_coff_sec(arena, data, bin->section_array_off, bin->section_count);
224 Возвращает (result)
```

<a id="sym-1579196"></a>

## syms_pe_entry_point_voff_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 228 · function

```
SYMS_API SYMS_U64 syms_pe_entry_point_voff_from_bin(SYMS_PeBinAccel * bin)
```

AST · строки 228–231

```
229 Объявляет — SYMS_U64 result = bin->entry_point;
230 Возвращает (result)
```

<a id="sym-1579197"></a>

## syms_pe_imports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 234 · function

```
SYMS_API SYMS_ImportArray syms_pe_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 234–290

```
235 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
238 Объявляет — SYMS_PeImportDllArray imp_sources[2] = {0};
239 Записывает в imp_sources[0] значение syms_pe_regular_imports_from_bin(scratch.arena, data, bin)
240 Записывает в imp_sources[1] значение syms_pe_delayed_imports_from_bin(scratch.arena, data, bin)
243 Объявляет — SYMS_U64 total_import_count = 0;
244 Цикл — for (SYMS_U64 i = 0; i < SYMS_ARRAY_SIZE(imp_sources); i += 1)
245   Объявляет — SYMS_PeImportDllArray *imports = &imp_sources[i];
246   Объявляет — SYMS_PeImportDll *opl = imports->import_dlls + imports->count;
247   Цикл — for (SYMS_PeImportDll *n = imports->import_dlls; n < opl; n += 1)
248     Обновляет total_import_count операцией += с n->name_table.count
253 Объявляет — SYMS_ImportArray result = {0};
254 Записывает в result.imports значение syms_push_array_zero(arena, SYMS_Import, total_import_count)
255 Записывает в result.count значение total_import_count
258 Объявляет — SYMS_Import *imp = result.imports;
261 Цикл — for (SYMS_U64 i = 0; i < SYMS_ARRAY_SIZE(imp_sources); i += 1)
264   Объявляет — SYMS_PeImportDllArray *imports = &imp_sources[i];
265   Объявляет — SYMS_PeImportDll *opl = imports->import_dlls + imports->count;
266   Цикл — for (SYMS_PeImportDll *n = imports->import_dlls; n < opl; n += 1)
269     Объявляет — SYMS_U64 import_count = n->name_table.count;
270     Объявляет — SYMS_PeImportName *name_ptr = n->name_table.names;
271     Объявляет — SYMS_String8 library_name = syms_push_string_copy(arena, n->name);
272     Цикл — for (SYMS_U64 j = 0; j < import_count; j += 1, name_ptr += 1)
275       Записывает в imp->library_name значение library_name
276       Если (name_ptr->lookup == SYMS_PeImportLookup_NameHint)
277         Записывает в imp->name значение name_ptr->name
279       Иначе
280         Записывает в imp->ordinal значение name_ptr->ordinal
282       Обновляет imp операцией += с 1
288 Вызывает syms_release_scratch(scratch)
289 Возвращает (result)
```

<a id="sym-1579198"></a>

## syms_pe_exports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 293 · function

```
SYMS_API SYMS_ExportArray syms_pe_exports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 293–432

```
296 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
298 Объявляет — SYMS_U64Range dir_range = bin->data_dir_franges[SYMS_PeDataDirectoryIndex_EXPORT];
299 Объявляет — SYMS_U64Range data_range = syms_make_u64_range(0, data.size);
300 Объявляет — void *base = (void*)data.str;
302 Объявляет — SYMS_PeExportTable *header = (SYMS_PeExportTable*)(data.str + dir_range.min);
305 Объявляет — SYMS_U32Array export_table = {0};
307 Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, header->export_address_table_voff);
308 Записывает в export_table.u32 значение (SYMS_U32*)(data.str + foff)
309 Записывает в export_table.count значение header->export_address_table_count
313 Объявляет — SYMS_U32Array name_table = {0};
315 Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, header->name_pointer_table_voff);
316 Записывает в name_table.u32 значение (SYMS_U32*)(data.str + foff)
317 Записывает в name_table.count значение header->name_pointer_table_count
321 Объявляет — SYMS_U16Array ordinal_table = {0};
323 Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, header->ordinal_table_voff);
324 Записывает в ordinal_table.u16 значение (SYMS_U16*)(data.str + foff)
325 Записывает в ordinal_table.count значение header->name_pointer_table_count
331 Объявляет — SYMS_U64 ordinal_count = 0;
332 Цикл — for (SYMS_U64 voff_idx = 0; voff_idx < export_table.count; voff_idx += 1)
333   Если (export_table.u32[voff_idx] != 0)
334     Обновляет ordinal_count операцией += с 1
339 Объявляет — SYMS_U32 ordinal_base = header->ordinal_base;
342 Объявляет — SYMS_U64 max_ordinal = header->export_address_table_count;
343 Объявляет — SYMS_B8 *is_ordinal_used = syms_push_array_zero(scratch.arena, SYMS_B8, max_ordinal);
346 Объявляет — SYMS_ExportArray result = {0};
347 Записывает в result.exports значение syms_push_array_zero(arena, SYMS_Export, ordinal_count)
348 Записывает в result.count значение ordinal_count
351 Объявляет — SYMS_Export *exp = result.exports;
352 Объявляет — SYMS_Export *exp_opl = result.exports + result.count;
353 Объявляет — SYMS_U32 *name_ptr = name_table.u32;
354 Объявляет — SYMS_U32 *name_opl = name_table.u32 + name_table.count;
355 Объявляет — SYMS_U16 *ordinal_ptr = ordinal_table.u16;
356 Цикл — for (; name_ptr < name_opl; name_ptr += 1, ordinal_ptr += 1, exp += 1)
359   Объявляет — SYMS_String8 name = {0};
361   Объявляет — SYMS_U32 foff = syms_pe_bin_foff_from_voff(data, bin, *name_ptr);
362   Объявляет — SYMS_String8 raw_name = syms_based_range_read_string(base, data_range, foff);
363   Записывает в name значение syms_push_string_copy(arena, raw_name)
367   Объявляет — SYMS_U16 ordinal_nobase = *ordinal_ptr;
370   Записывает в is_ordinal_used[ordinal_nobase] значение syms_true
373   Объявляет — SYMS_U32 export_voff = 0;
374   Если (ordinal_nobase < export_table.count)
375     Записывает в export_voff значение export_table.u32[ordinal_nobase]
379   Объявляет — SYMS_U16 ordinal = ordinal_nobase + ordinal_base;
382   Записывает в exp->name значение name
383   Записывает в exp->address значение export_voff
384   Записывает в exp->ordinal значение ordinal
388 Цикл — for (SYMS_U64 ordinal_nobase = 0; ordinal_nobase < export_table.count; ordinal_nobase += 1)
389   Объявляет — SYMS_U32 voff = export_table.u32[ordinal_nobase];
390   Объявляет — SYMS_B32 is_voff_taken = (voff != 0);
391   Объявляет — SYMS_B32 is_ordinal_free = !is_ordinal_used[ordinal_nobase];
392   Если (is_voff_taken && is_ordinal_free)
393     Если (exp < exp_opl)
394       Записывает в exp->name значение syms_str8(0,0)
395       Записывает в exp->address значение voff
396       Записывает в exp->ordinal значение ordinal_nobase + ordinal_base
397       Обновляет exp операцией += с 1
403 Цикл — for (exp = result.exports; exp < exp_opl; exp += 1)
405   Объявляет — SYMS_U32 export_foff = syms_pe_bin_foff_from_voff(data, bin, exp->address);
406   Объявляет — SYMS_B32 is_forwarder = (dir_range.min <= export_foff && exp->address < dir_range.max);
408   Если (is_forwarder)
410     Объявляет — SYMS_String8 library_name = syms_str8_lit("<error-dll>");
411     Объявляет — SYMS_String8 import_name = syms_str8_lit("<error-import>");
413     Объявляет — SYMS_String8 forwarder = syms_based_range_read_string(base, data_range, export_foff);
414     Объявляет — SYMS_ArenaTemp temp = syms_arena_temp_begin(arena);
415     Объявляет — SYMS_String8List list = syms_string_split(temp.arena, forwarder, '.');
416     Если (list.node_count == 2)
417       Записывает в library_name значение list.first->string
418       Записывает в import_name значение list.last->string
420     Вызывает syms_arena_temp_end(temp)
424     Записывает в exp->address значение 0
425     Записывает в exp->forwarder_library_name значение syms_push_string_copy(arena, library_name)
426     Записывает в exp->forwarder_import_name значение syms_push_string_copy(arena, import_name)
430 Вызывает syms_release_scratch(scratch)
431 Возвращает (result)
```

<a id="sym-1579199"></a>

## syms_pe_binary_search_intel_pdata

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 440 · function

```
SYMS_API SYMS_U64 syms_pe_binary_search_intel_pdata(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

AST · строки 440–490

```
443 Вызывает SYMS_ASSERT(bin->arch == SYMS_Arch_X86 || bin->arch == SYMS_Arch_X64)
444 Объявляет — SYMS_U64Range range = bin->data_dir_franges[SYMS_PeDataDirectoryIndex_EXCEPTIONS];
445 Объявляет — SYMS_U64 pdata_off = range.min;
446 Объявляет — SYMS_U64 pdata_count = (range.max - range.min)/sizeof(SYMS_PeIntelPdata);
448 Объявляет — SYMS_U64 result = 0;
450 Если (pdata_count > 0)
451   Объявляет — SYMS_PeIntelPdata *pdata_array = (SYMS_PeIntelPdata*)(data.str + pdata_off);
452   Если (voff >= pdata_array[0].voff_first)
457     Объявляет — SYMS_U64 index = pdata_count;
458     Объявляет — SYMS_U64 min = 0;
459     Объявляет — SYMS_U64 opl = pdata_count;
460     Цикл — for (;;)
461       Объявляет — SYMS_U64 mid = (min + opl)/2;
462       Объявляет — SYMS_PeIntelPdata *pdata = pdata_array + mid;
463       Если (voff < pdata->voff_first)
464         Записывает в opl значение mid
466       Иначе
466         Если (pdata->voff_first < voff)
467           Записывает в min значение mid
469         Иначе
470           Записывает в index значение mid
471           Выходит из ближайшего цикла или switch — break;
473       Если (min + 1 >= opl)
474         Записывает в index значение min
475         Выходит из ближайшего цикла или switch — break;
481     Объявляет — SYMS_PeIntelPdata *pdata = pdata_array + index;
482     Если (pdata->voff_first <= voff && voff < pdata->voff_one_past_last)
483       Записывает в result значение pdata_off + index*sizeof(SYMS_PeIntelPdata)
489 Возвращает (result)
```

<a id="sym-1579200"></a>

## syms_pe_sec_number_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 495 · function

```
SYMS_API SYMS_U64 syms_pe_sec_number_from_voff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

AST · строки 495–507

```
496 Объявляет — SYMS_U64 sec_count = bin->section_count;
497 Объявляет — SYMS_CoffSectionHeader *sec_array = (SYMS_CoffSectionHeader*)((SYMS_U8*)data.str + bin->section_array_off);
498 Объявляет — SYMS_CoffSectionHeader *sec_ptr = sec_array;
499 Объявляет — SYMS_U64 result = 0;
500 Цикл — for (SYMS_U64 i = 1; i <= sec_count; i += 1, sec_ptr += 1)
501   Если (sec_ptr->virt_off <= voff && voff < sec_ptr->virt_off + sec_ptr->virt_size)
502     Записывает в result значение i
503     Выходит из ближайшего цикла или switch — break;
506 Возвращает (result)
```

<a id="sym-1579201"></a>

## syms_pe_ptr_from_sec_number

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 510 · function

```
SYMS_API void * syms_pe_ptr_from_sec_number(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 n)
```

AST · строки 510–521

```
511 Объявляет — void *result = 0;
512 Объявляет — SYMS_U64 sec_count = bin->section_count;
513 Если (1 <= n && n <= sec_count)
514   Объявляет — SYMS_CoffSectionHeader *sec_array = (SYMS_CoffSectionHeader*)((SYMS_U8*)data.str + bin->section_array_off);
515   Объявляет — SYMS_CoffSectionHeader *sec = sec_array + n - 1;
516   Если (sec->file_size > 0)
517     Записывает в result значение data.str + sec->file_off
520 Возвращает (result)
```

<a id="sym-1579202"></a>

## syms_pe_ptr_from_foff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 524 · function

```
SYMS_API void * syms_pe_ptr_from_foff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 foff)
```

AST · строки 524–530

```
525 Объявляет — void *result = 0;
526 Если (foff < data.size)
527   Записывает в result значение data.str + foff
529 Возвращает (result)
```

<a id="sym-1579203"></a>

## syms_pe_ptr_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 533 · function

```
SYMS_API void * syms_pe_ptr_from_voff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

AST · строки 533–553

```
535 Объявляет — SYMS_U64 sec_count = bin->section_count;
536 Объявляет — SYMS_CoffSectionHeader *sec_array = (SYMS_CoffSectionHeader*)((SYMS_U8*)data.str + bin->section_array_off);
537 Объявляет — SYMS_CoffSectionHeader *sec_ptr = sec_array;
538 Объявляет — SYMS_CoffSectionHeader *sec = 0;
539 Цикл — for (SYMS_U64 i = 1; i <= sec_count; i += 1, sec_ptr += 1)
540   Если (sec_ptr->virt_off <= voff && voff < sec_ptr->virt_off + sec_ptr->virt_size)
541     Записывает в sec значение sec_ptr
542     Выходит из ближайшего цикла или switch — break;
547 Объявляет — void *result = 0;
548 Если (sec != 0 & sec_ptr->file_size > 0)
549   Записывает в result значение data.str + voff - sec->virt_off + sec->file_off
552 Возвращает (result)
```

<a id="sym-1579204"></a>

## syms_pe_foff_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 556 · function

```
SYMS_API SYMS_U64 syms_pe_foff_from_voff(SYMS_CoffSectionHeader * sections,SYMS_U32 section_count,SYMS_U64 virt_off)
```

AST · строки 556–568

```
557 Объявляет — SYMS_U64 file_off = 0;
558 Цикл — for (SYMS_U32 sect_idx = 0; sect_idx < section_count; sect_idx += 1)
559   Объявляет — SYMS_CoffSectionHeader *sect = &sections[sect_idx];
560   Если (sect->virt_off <= virt_off && virt_off < sect->virt_off + sect->virt_size)
561     Если (!(sect->flags & SYMS_CoffSectionFlag_CNT_UNINITIALIZED_DATA))
562       Записывает в file_off значение sect->file_off + (virt_off - sect->virt_off)
564     Выходит из ближайшего цикла или switch — break;
567 Возвращает file_off
```

<a id="sym-1579205"></a>

## syms_pe_bin_foff_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 571 · function

```
SYMS_API SYMS_U64 syms_pe_bin_foff_from_voff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 virt_off)
```

AST · строки 571–573

```
572 Возвращает syms_pe_foff_from_voff((SYMS_CoffSectionHeader*)((SYMS_U8*)data.str + bin->section_array_off), bin->section_count, virt_off)
```

<a id="sym-1579206"></a>

## syms_u64_array_from_null_term_u64_string

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 578 · function

```
SYMS_API SYMS_U64Array syms_u64_array_from_null_term_u64_string(SYMS_Arena * arena,SYMS_U64 * src,SYMS_U64 * opl)
```

AST · строки 578–589

```
580 Объявляет — SYMS_U64 *ptr = src;
581 Цикл — for (; *ptr != 0 && ptr < opl; ptr += 1)
581   Операция — ;
584 Объявляет — SYMS_U64Array result = {0};
585 Записывает в result.count значение (SYMS_U64)(ptr - src)
586 Записывает в result.u64 значение syms_push_array(arena, SYMS_U64, result.count)
587 Вызывает syms_memmove(result.u64, src, result.count*sizeof(SYMS_U64))
588 Возвращает (result)
```

<a id="sym-1579207"></a>

## syms_u64_array_from_null_term_u32_string

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 592 · function

```
SYMS_API SYMS_U64Array syms_u64_array_from_null_term_u32_string(SYMS_Arena * arena,SYMS_U32 * src,SYMS_U32 * opl)
```

AST · строки 592–607

```
594 Объявляет — SYMS_U32 *ptr = src;
595 Цикл — for (; *ptr != 0 && ptr < opl; ptr += 1)
595   Операция — ;
598 Объявляет — SYMS_U64Array result = {0};
599 Записывает в result.count значение (SYMS_U64)(ptr - src)
600 Записывает в result.u64 значение syms_push_array(arena, SYMS_U64, result.count)
601 Объявляет — SYMS_U64 *o = result.u64;
602 Объявляет — SYMS_U32 *i = src;
603 Цикл — for (; i < ptr; o += 1, i += 1)
604   Записывает в *o значение *i
606 Возвращает (result)
```

<a id="sym-1579208"></a>

## syms_pe_u64_array_from_null_term_addr_string

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 610 · function

```
SYMS_API SYMS_U64Array syms_pe_u64_array_from_null_term_addr_string(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 foff)
```

AST · строки 610–624

```
612 Объявляет — SYMS_U64Array result = {0};
613 Если (bin->is_pe32)
614   Объявляет — SYMS_U32* src = (SYMS_U32*)(data.str + foff);
615   Объявляет — SYMS_U32* opl = (SYMS_U32*)(data.str + SYMS_AlignDownPow2(data.size, 4));
616   Записывает в result значение syms_u64_array_from_null_term_u32_string(arena, src, opl)
618 Иначе
619   Объявляет — SYMS_U64* src = (SYMS_U64*)(data.str + foff);
620   Объявляет — SYMS_U64* opl = (SYMS_U64*)(data.str + SYMS_AlignDownPow2(data.size, 8));
621   Записывает в result значение syms_u64_array_from_null_term_u64_string(arena, src, opl)
623 Возвращает (result)
```

<a id="sym-1579209"></a>

## syms_pe_import_name_from_name_entry

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 627 · function

```
SYMS_API SYMS_PeImportName syms_pe_import_name_from_name_entry(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 name_entry)
```

AST · строки 627–667

```
629 Объявляет — SYMS_PeImportName result = {0};
632 Объявляет — SYMS_B32 is_ordinal = syms_false;
633 Если (bin->is_pe32)
634   Записывает в is_ordinal значение !!(name_entry & (1 << 31))
636 Иначе
637   Записывает в is_ordinal значение !!(name_entry & ((SYMS_U64)1 << 63))
641 Если (is_ordinal)
642   Записывает в result.lookup значение SYMS_PeImportLookup_Ordinal
643   Записывает в result.ordinal значение (name_entry & SYMS_U16_MAX)
647 Иначе
649   Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, name_entry);
652   Объявляет — void *base = (void*)data.str;
653   Объявляет — SYMS_U64Range range = syms_make_u64_range(0, data.size);
656   Объявляет — SYMS_U16 hint = 0;
657   Вызывает syms_based_range_read_struct(base, range, foff, &hint)
658   Объявляет — SYMS_String8 name = syms_based_range_read_string(base, range, foff + sizeof(SYMS_U16));
661   Записывает в result.lookup значение SYMS_PeImportLookup_NameHint
662   Записывает в result.name значение syms_push_string_copy(arena, name)
663   Записывает в result.ordinal значение hint
666 Возвращает (result)
```

<a id="sym-1579210"></a>

## syms_pe_import_name_array_from_name_entries

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 670 · function

```
SYMS_API SYMS_PeImportNameArray syms_pe_import_name_array_from_name_entries(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64Array name_entries)
```

AST · строки 670–717

```
673 Объявляет — SYMS_PeImportNameArray result = {0};
674 Записывает в result.names значение syms_push_array_zero(arena, SYMS_PeImportName, name_entries.count)
675 Записывает в result.count значение name_entries.count
678 Объявляет — void *base = (void*)data.str;
679 Объявляет — SYMS_U64Range range = syms_make_u64_range(0, data.size);
682 Объявляет — SYMS_U64 ordinal_mask = ((SYMS_U64)1 << 63);
683 Если (bin->is_pe32)
684   Записывает в ordinal_mask значение (1 << 31)
688 Объявляет — SYMS_PeImportName *name_ptr = result.names;
689 Объявляет — SYMS_U64 *name_entry_ptr = name_entries.u64;
690 Цикл — for (SYMS_U64 i = 0; i < name_entries.count; i += 1, name_ptr += 1, name_entry_ptr += 1)
693   Объявляет — SYMS_U64 name_entry = *name_entry_ptr;
694   Объявляет — SYMS_B32 is_ordinal = !!(name_entry & ordinal_mask);
696   Если (is_ordinal)
697     Записывает в name_ptr->lookup значение SYMS_PeImportLookup_Ordinal
698     Записывает в name_ptr->ordinal значение (name_entry & SYMS_U16_MAX)
700   Иначе
702     Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, name_entry);
705     Объявляет — SYMS_U16 hint = 0;
706     Вызывает syms_based_range_read_struct(base, range, foff, &hint)
707     Объявляет — SYMS_String8 name = syms_based_range_read_string(base, range, foff + sizeof(SYMS_U16));
710     Записывает в name_ptr->lookup значение SYMS_PeImportLookup_NameHint
711     Записывает в name_ptr->name значение syms_push_string_copy(arena, name)
712     Записывает в name_ptr->ordinal значение hint
716 Возвращает (result)
```

<a id="sym-1579211"></a>

## syms_pe_regular_imports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 720 · function

```
SYMS_API SYMS_PeImportDllArray syms_pe_regular_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 720–777

```
722 Объявляет — void *base = (void *)data.str;
723 Объявляет — SYMS_U64Range dir_range = bin->data_dir_franges[SYMS_PeDataDirectoryIndex_IMPORT];
724 Объявляет — SYMS_U64Range data_range = syms_make_u64_range(0, data.size);
727 Объявляет — SYMS_PeImportEntry *import_entries = (SYMS_PeImportEntry*)(data.str + dir_range.min);
730 Объявляет — SYMS_U64 max_import_count = (dir_range.max - dir_range.min)/sizeof(SYMS_PeImportEntry);
731 Объявляет — SYMS_U64 import_count = max_import_count;
733 Объявляет — SYMS_PeImportEntry *ptr = import_entries;
734 Объявляет — SYMS_PeImportEntry *opl = import_entries + max_import_count;
735 Цикл — for (; ptr < opl; ptr += 1)
736   Если (syms_memisnull_struct(ptr))
737     Выходит из ближайшего цикла или switch — break;
740 Записывает в import_count значение (SYMS_U64)(ptr - import_entries)
744 Объявляет — SYMS_PeImportDllArray result = {0};
745 Записывает в result.import_dlls значение syms_push_array_zero(arena, SYMS_PeImportDll, import_count)
746 Записывает в result.count значение import_count
749 Объявляет — SYMS_PeImportDll *dll = result.import_dlls;
750 Объявляет — SYMS_PeImportEntry *import_entry = import_entries;
751 Объявляет — SYMS_PeImportEntry *opl = import_entries + import_count;
752 Цикл — for (; import_entry < opl; import_entry += 1, dll += 1)
756   Объявляет — SYMS_String8 name = {0};
758   Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, import_entry->name_voff);
759   Объявляет — SYMS_String8 name_raw = syms_based_range_read_string(base, data_range, foff);
760   Записывает в name значение syms_push_string_copy(arena, name_raw)
764   Объявляет — SYMS_PeImportNameArray name_table = {0};
766   Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, import_entry->lookup_table_voff);
767   Объявляет — SYMS_U64Array entries = syms_pe_u64_array_from_null_term_addr_string(arena, data, bin, foff);
768   Записывает в name_table значение syms_pe_import_name_array_from_name_entries(arena, data, bin, entries)
772   Записывает в dll->name значение name
773   Записывает в dll->name_table значение name_table
776 Возвращает (result)
```

<a id="sym-1579212"></a>

## syms_pe_delayed_imports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 780 · function

```
SYMS_API SYMS_PeImportDllArray syms_pe_delayed_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 780–849

```
781 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
784 Объявляет — void *base = (void *)data.str;
785 Объявляет — SYMS_U64Range data_range = syms_make_u64_range(0, data.size);
786 Объявляет — SYMS_U64Range dir_range = bin->data_dir_franges[SYMS_PeDataDirectoryIndex_DELAY_IMPORT];
789 Объявляет — SYMS_PeDelayedImportEntry *import_entries = (SYMS_PeDelayedImportEntry*)(data.str + dir_range.min);
792 Объявляет — SYMS_U64 max_import_count = (dir_range.max - dir_range.min)/sizeof(SYMS_PeDelayedImportEntry);
793 Объявляет — SYMS_U64 import_count = max_import_count;
795 Объявляет — SYMS_PeDelayedImportEntry *ptr = import_entries;
796 Объявляет — SYMS_PeDelayedImportEntry *opl = import_entries + max_import_count;
797 Цикл — for (; ptr < opl; ptr += 1)
798   Если (syms_memisnull_struct(ptr))
799     Выходит из ближайшего цикла или switch — break;
802 Записывает в import_count значение (SYMS_U64)(ptr - import_entries)
806 Объявляет — SYMS_PeImportDllArray result = {0};
807 Записывает в result.import_dlls значение syms_push_array_zero(arena, SYMS_PeImportDll, import_count)
808 Записывает в result.count значение import_count
811 Объявляет — SYMS_PeImportDll *dll = result.import_dlls;
812 Объявляет — SYMS_PeDelayedImportEntry *import_ptr = import_entries;
813 Объявляет — SYMS_PeDelayedImportEntry *opl = import_entries + import_count;
814 Цикл — for (SYMS_U64 i = 0; i < import_count; i += 1, import_ptr += 1, dll += 1)
818   Объявляет — SYMS_String8 name = {0};
820   Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, import_ptr->name_voff);
821   Объявляет — SYMS_String8 raw_name = syms_based_range_read_string(base, data_range, foff);
822   Записывает в name значение syms_push_string_copy(arena, raw_name)
826   Объявляет — SYMS_PeImportNameArray name_table = {0};
828   Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, import_ptr->name_table_voff);
829   Объявляет — SYMS_U64Array entries = syms_pe_u64_array_from_null_term_addr_string(scratch.arena, data, bin, foff);
830   Записывает в name_table значение syms_pe_import_name_array_from_name_entries(arena, data, bin, entries)
834   Объявляет — SYMS_U64Array bound_table = {0};
836   Объявляет — SYMS_U64 foff = syms_pe_bin_foff_from_voff(data, bin, import_ptr->bound_table_voff);
837   Записывает в bound_table значение syms_pe_u64_array_from_null_term_addr_string(arena, data, bin, foff)
841   Записывает в dll->name значение name
842   Записывает в dll->name_table значение name_table
843   Записывает в dll->bound_table значение bound_table
846 Вызывает syms_release_scratch(scratch)
848 Возвращает (result)
```

<a id="sym-1579213"></a>

## syms_pe_binary_name_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.c, строка 852 · function

```
SYMS_API SYMS_String8 syms_pe_binary_name_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

AST · строки 852–862

```
854 Объявляет — SYMS_U64Range dir_range = bin->data_dir_franges[SYMS_PeDataDirectoryIndex_EXPORT];
855 Объявляет — SYMS_U64Range data_range = syms_make_u64_range(0, data.size);
856 Объявляет — void *base = (void*)data.str;
857 Объявляет — SYMS_PeExportTable *header = (SYMS_PeExportTable*)(data.str + dir_range.min);
858 Объявляет — SYMS_U32 binary_name_foff = syms_pe_bin_foff_from_voff(data, bin, header->name_voff);
859 Объявляет — SYMS_String8 binary_name = syms_based_range_read_string(base, data_range, binary_name_foff);
860 Объявляет — SYMS_String8 result = syms_push_string_copy(arena, binary_name);
861 Возвращает (result)
```

<a id="sym-1579214"></a>

## syms_pe_file_accel_from_data

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 75 · prototype

```
SYMS_API SYMS_PeFileAccel * syms_pe_file_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

Комментарий исходника

```
accelerators
```

<a id="sym-1579215"></a>

## syms_pe_bin_accel_from_file

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 76 · prototype

```
SYMS_API SYMS_PeBinAccel * syms_pe_bin_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeFileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579216"></a>

## syms_pe_arch_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 79 · prototype

```
SYMS_API SYMS_Arch syms_pe_arch_from_bin(SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579217"></a>

## syms_pe_ext_file_list_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 80 · prototype

```
SYMS_API SYMS_ExtFileList syms_pe_ext_file_list_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579218"></a>

## syms_pe_sec_info_array_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 82 · prototype

```
SYMS_API SYMS_SecInfoArray syms_pe_sec_info_array_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579219"></a>

## syms_pe_entry_point_voff_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 84 · prototype

```
SYMS_API SYMS_U64 syms_pe_entry_point_voff_from_bin(SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579220"></a>

## syms_pe_imports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 85 · prototype

```
SYMS_API SYMS_ImportArray syms_pe_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579221"></a>

## syms_pe_exports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 86 · prototype

```
SYMS_API SYMS_ExportArray syms_pe_exports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579222"></a>

## syms_pe_binary_search_intel_pdata

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 92 · prototype

```
SYMS_API SYMS_U64 syms_pe_binary_search_intel_pdata(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

Комментарий исходника

```
pdata
```

<a id="sym-1579223"></a>

## syms_pe_sec_number_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 94 · prototype

```
SYMS_API SYMS_U64 syms_pe_sec_number_from_voff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

Комментарий исходника

```
sections
```

<a id="sym-1579224"></a>

## syms_pe_ptr_from_sec_number

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 96 · prototype

```
SYMS_API void * syms_pe_ptr_from_sec_number(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579225"></a>

## syms_pe_ptr_from_foff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 97 · prototype

```
SYMS_API void * syms_pe_ptr_from_foff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 foff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579226"></a>

## syms_pe_ptr_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 98 · prototype

```
SYMS_API void * syms_pe_ptr_from_voff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579227"></a>

## syms_pe_foff_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 100 · prototype

```
SYMS_API SYMS_U64 syms_pe_foff_from_voff(SYMS_CoffSectionHeader * sections,SYMS_U32 section_count,SYMS_U64 voff)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1580.md#sym-1579205)

<a id="sym-1579228"></a>

## syms_pe_bin_foff_from_voff

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 101 · prototype

```
SYMS_API SYMS_U64 syms_pe_bin_foff_from_voff(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 voff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579229"></a>

## syms_u64_array_from_null_term_u64_string

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 104 · prototype

```
SYMS_API SYMS_U64Array syms_u64_array_from_null_term_u64_string(SYMS_Arena * arena,SYMS_U64 * src,SYMS_U64 * opl)
```

Комментарий исходника

```
imports & exports
```

<a id="sym-1579230"></a>

## syms_u64_array_from_null_term_u32_string

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 105 · prototype

```
SYMS_API SYMS_U64Array syms_u64_array_from_null_term_u32_string(SYMS_Arena * arena,SYMS_U32 * src,SYMS_U32 * opl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579231"></a>

## syms_pe_u64_array_from_null_term_addr_string

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 106 · prototype

```
SYMS_API SYMS_U64Array syms_pe_u64_array_from_null_term_addr_string(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 foff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579232"></a>

## syms_pe_import_name_from_name_entry

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 109 · prototype

```
SYMS_API SYMS_PeImportName syms_pe_import_name_from_name_entry(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 name_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579233"></a>

## syms_pe_import_name_array_from_name_entries

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 111 · prototype

```
SYMS_API SYMS_PeImportNameArray syms_pe_import_name_array_from_name_entries(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64Array name_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579234"></a>

## syms_pe_regular_imports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 116 · prototype

```
SYMS_API SYMS_PeImportDllArray syms_pe_regular_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579235"></a>

## syms_pe_delayed_imports_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 118 · prototype

```
SYMS_API SYMS_PeImportDllArray syms_pe_delayed_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579236"></a>

## syms_pe_binary_name_from_bin

Source/Runtime/SymsLib/syms/core/pe/syms_pe_parser.h, строка 121 · prototype

```
SYMS_API SYMS_String8 syms_pe_binary_name_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_PeBinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579237"></a>

## syms_pecoff_sec_hdr_from_n

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.c, строка 7 · function

```
SYMS_API SYMS_CoffSectionHeader * syms_pecoff_sec_hdr_from_n(SYMS_String8 data,SYMS_U64 sec_hrds_off,SYMS_U64 n)
```

AST · строки 7–13

```
8 Объявляет — SYMS_CoffSectionHeader *result = &syms_pecoff_sec_hdr_nil;
9 Если (1 <= n && sec_hrds_off + n*sizeof(SYMS_CoffSectionHeader) <= data.size)
10   Записывает в result значение (SYMS_CoffSectionHeader*)(data.str + sec_hrds_off + (n - 1)*sizeof(SYMS_CoffSectionHeader))
12 Возвращает (result)
```

<a id="sym-1579238"></a>

## syms_pecoff_name_range_from_hdr_off

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.c, строка 16 · function

```
SYMS_API SYMS_U64Range syms_pecoff_name_range_from_hdr_off(SYMS_String8 data,SYMS_U64 sec_hdr_off)
```

AST · строки 16–51

```
17 Объявляет — SYMS_U64Range result = {0};
20 Если (sec_hdr_off + 8 <= data.size)
21   Объявляет — SYMS_U8 *name_data = (data.str + sec_hdr_off);
24   Объявляет — SYMS_U8 *name_ptr = name_data;
25   Объявляет — SYMS_U8 *name_opl = name_data + 8;
26   Цикл — for (;name_ptr < name_opl && *name_ptr != 0; name_ptr += 1)
26     Операция — ;
29   Объявляет — SYMS_U8 *name_min = name_data;
30   Объявляет — SYMS_U8 *name_max = name_ptr;
31   Если (name_data[0] == '/')
33     Объявляет — SYMS_String8 ascii_off = syms_str8_range(name_data + 1, name_ptr);
34     Объявляет — SYMS_U64 off = syms_u64_from_string(ascii_off, 10);
37     Объявляет — SYMS_U8 *data_opl = data.str + data.size;
38     Если (off < data.size)
39       Записывает в name_min значение data.str + off
40       Записывает в name_max значение name_min
41       Цикл — for (;name_max < data_opl && *name_max != 0; name_max += 1)
41         Операция — ;
46   Записывает в result.min значение (SYMS_U64)(name_min - data.str)
47   Записывает в result.max значение (SYMS_U64)(name_max - data.str)
50 Возвращает (result)
```

<a id="sym-1579239"></a>

## syms_pecoff_name_from_hdr_off

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.c, строка 54 · function

```
SYMS_API SYMS_String8 syms_pecoff_name_from_hdr_off(SYMS_Arena * arena,SYMS_String8 data,SYMS_U64 sec_hdr_off)
```

AST · строки 54–64

```
56 Объявляет — SYMS_U64Range range = syms_pecoff_name_range_from_hdr_off(data, sec_hdr_off);
58 Объявляет — SYMS_U64 size = range.max - range.min;
59 Объявляет — SYMS_String8 result = {0};
60 Записывает в result.str значение syms_push_array(arena, SYMS_U8, size)
61 Записывает в result.size значение size
62 Вызывает syms_memmove(result.str, data.str + range.min, size)
63 Возвращает (result)
```

<a id="sym-1579240"></a>

## syms_pecoff_voff_array_from_coff_hdr_array

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.c, строка 67 · function

```
SYMS_API SYMS_U64Array syms_pecoff_voff_array_from_coff_hdr_array(SYMS_Arena * arena,SYMS_CoffSectionHeader * sec_hdrs,SYMS_U64 sec_count)
```

AST · строки 67–82

```
70 Объявляет — SYMS_U64Array result = {0};
71 Записывает в result.u64 значение syms_push_array(arena, SYMS_U64, sec_count)
72 Записывает в result.count значение sec_count
75 Объявляет — SYMS_CoffSectionHeader *src = sec_hdrs;
76 Объявляет — SYMS_U64 *dst = result.u64;
77 Цикл — for (SYMS_U64 i = 0; i < sec_count; i += 1, src += 1, dst += 1)
78   Записывает в *dst значение src->virt_off
81 Возвращает (result)
```

<a id="sym-1579241"></a>

## syms_pecoff_sec_info_from_coff_sec

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.c, строка 86 · function

```
SYMS_API SYMS_SecInfoArray syms_pecoff_sec_info_from_coff_sec(SYMS_Arena * arena,SYMS_String8 data,SYMS_U64 sec_hdrs_off,SYMS_U64 sec_count)
```

AST · строки 86–111

```
88 Объявляет — SYMS_SecInfoArray result = {0};
91 Если (sec_hdrs_off + sec_count*sizeof(SYMS_CoffSectionHeader) <= data.size)
94   Записывает в result.sec_info значение syms_push_array(arena, SYMS_SecInfo, sec_count)
95   Записывает в result.count значение sec_count
98   Объявляет — SYMS_CoffSectionHeader *hdr = (SYMS_CoffSectionHeader*)(data.str + sec_hdrs_off);
99   Объявляет — SYMS_CoffSectionHeader *hdr_opl = hdr + sec_count;
100   Объявляет — SYMS_SecInfo *ptr = result.sec_info;
101   Объявляет — SYMS_U64 off = sec_hdrs_off;
102   Цикл — for (; hdr < hdr_opl; hdr += 1, ptr += 1, off += sizeof(SYMS_CoffSectionHeader))
104     Записывает в ptr->name значение syms_pecoff_name_from_hdr_off(arena, data, off)
105     Записывает в ptr->vrange значение syms_make_u64_range(hdr->virt_off, hdr->virt_off + hdr->virt_size)
106     Записывает в ptr->frange значение syms_make_u64_range(hdr->file_off, hdr->file_off + hdr->file_size)
110 Возвращает (result)
```

<a id="sym-1579242"></a>

## syms_pecoff_sec_hdr_from_n

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.h, строка 12 · prototype

```
SYMS_API SYMS_CoffSectionHeader * syms_pecoff_sec_hdr_from_n(SYMS_String8 data,SYMS_U64 sec_hrds_off,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579243"></a>

## syms_pecoff_name_range_from_hdr_off

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.h, строка 15 · prototype

```
SYMS_API SYMS_U64Range syms_pecoff_name_range_from_hdr_off(SYMS_String8 data,SYMS_U64 sec_hdr_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579244"></a>

## syms_pecoff_name_from_hdr_off

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.h, строка 16 · prototype

```
SYMS_API SYMS_String8 syms_pecoff_name_from_hdr_off(SYMS_Arena * arena,SYMS_String8 data,SYMS_U64 sec_hdr_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579245"></a>

## syms_pecoff_voff_accelerator_from_coff_hdr_array

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.h, строка 19 · prototype

```
SYMS_API SYMS_U64Array syms_pecoff_voff_accelerator_from_coff_hdr_array(SYMS_Arena * arena,SYMS_CoffSectionHeader * sec_hdrs,SYMS_U64 sec_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579246"></a>

## syms_pecoff_sec_info_from_coff_sec

Source/Runtime/SymsLib/syms/core/pe/syms_pecoff_helpers.h, строка 23 · prototype

```
SYMS_API SYMS_SecInfoArray syms_pecoff_sec_info_from_coff_sec(SYMS_Arena * arena,SYMS_String8 data,SYMS_U64 sec_hdrs_off,SYMS_U64 sec_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579247"></a>

## syms_dw_regs__set_dw_regs_from_full_regs

Source/Runtime/SymsLib/syms/core/regs/syms_dwarf_regs_helper.c, строка 10 · function

```
SYMS_API void syms_dw_regs__set_dw_regs_from_full_regs(SYMS_DwRegsX64 * dst,SYMS_RegX64 * src)
```

AST · строки 10–28

```
11 Записывает в dst->rax значение src->rax.u64
12 Записывает в dst->rdx значение src->rdx.u64
13 Записывает в dst->rcx значение src->rcx.u64
14 Записывает в dst->rbx значение src->rbx.u64
15 Записывает в dst->rsi значение src->rsi.u64
16 Записывает в dst->rdi значение src->rdi.u64
17 Записывает в dst->rsp значение src->rsp.u64
18 Записывает в dst->rbp значение src->rbp.u64
19 Записывает в dst->r8 значение src->r8.u64
20 Записывает в dst->r9 значение src->r9.u64
21 Записывает в dst->r10 значение src->r10.u64
22 Записывает в dst->r11 значение src->r11.u64
23 Записывает в dst->r12 значение src->r12.u64
24 Записывает в dst->r13 значение src->r13.u64
25 Записывает в dst->r14 значение src->r14.u64
26 Записывает в dst->r15 значение src->r15.u64
27 Записывает в dst->rip значение src->rip.u64
```

<a id="sym-1579248"></a>

## syms_dw_regs__set_full_regs_from_dw_regs

Source/Runtime/SymsLib/syms/core/regs/syms_dwarf_regs_helper.c, строка 31 · function

```
SYMS_API void syms_dw_regs__set_full_regs_from_dw_regs(SYMS_RegX64 * dst,SYMS_DwRegsX64 * src)
```

AST · строки 31–49

```
32 Записывает в dst->rax.u64 значение src->rax
33 Записывает в dst->rdx.u64 значение src->rdx
34 Записывает в dst->rcx.u64 значение src->rcx
35 Записывает в dst->rbx.u64 значение src->rbx
36 Записывает в dst->rsi.u64 значение src->rsi
37 Записывает в dst->rdi.u64 значение src->rdi
38 Записывает в dst->rsp.u64 значение src->rsp
39 Записывает в dst->rbp.u64 значение src->rbp
40 Записывает в dst->r8.u64 значение src->r8
41 Записывает в dst->r9.u64 значение src->r9
42 Записывает в dst->r10.u64 значение src->r10
43 Записывает в dst->r11.u64 значение src->r11
44 Записывает в dst->r12.u64 значение src->r12
45 Записывает в dst->r13.u64 значение src->r13
46 Записывает в dst->r14.u64 значение src->r14
47 Записывает в dst->r15.u64 значение src->r15
48 Записывает в dst->rip.u64 значение src->rip
```

<a id="sym-1579249"></a>

## syms_dw_regs__set_unwind_regs_from_full_regs

Source/Runtime/SymsLib/syms/core/regs/syms_dwarf_regs_helper.h, строка 10 · prototype

```
SYMS_API void syms_dw_regs__set_unwind_regs_from_full_regs(SYMS_DwRegsX64 * dst,SYMS_RegX64 * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579250"></a>

## syms_dw_regs__set_full_regs_from_unwind_regs

Source/Runtime/SymsLib/syms/core/regs/syms_dwarf_regs_helper.h, строка 11 · prototype

```
SYMS_API void syms_dw_regs__set_full_regs_from_unwind_regs(SYMS_RegX64 * dst,SYMS_DwRegsX64 * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579251"></a>

## syms_reg_count_from_arch

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.c, строка 7 · function

```
SYMS_API SYMS_U64 syms_reg_count_from_arch(SYMS_Arch arch)
```

AST · строки 7–22

```
9 Объявляет — SYMS_U64 result = 0;
10 Выбор ветви — switch(arch)
12   Ветка default
12     Выходит из ближайшего цикла или switch — break;
13   Ветка SYMS_Arch_X64
13     Записывает в result значение SYMS_RegX64Code_COUNT
13     Выходит из ближайшего цикла или switch — break;
14   Ветка SYMS_Arch_X86
14     Записывает в result значение SYMS_RegX86Code_COUNT
14     Выходит из ближайшего цикла или switch — break;
15   Ветка SYMS_Arch_ARM
15     Записывает в result значение 0
15     Выходит из ближайшего цикла или switch — break;
16   Ветка SYMS_Arch_ARM32
16     Записывает в result значение 0
16     Выходит из ближайшего цикла или switch — break;
17   Ветка SYMS_Arch_PPC64
17     Записывает в result значение 0
17     Выходит из ближайшего цикла или switch — break;
18   Ветка SYMS_Arch_PPC
18     Записывает в result значение 0
18     Выходит из ближайшего цикла или switch — break;
19   Ветка SYMS_Arch_IA64
19     Записывает в result значение 0
19     Выходит из ближайшего цикла или switch — break;
21 Возвращает result
```

<a id="sym-1579252"></a>

## syms_reg_name_table_from_arch

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.c, строка 25 · function

```
SYMS_API SYMS_String8 * syms_reg_name_table_from_arch(SYMS_Arch arch)
```

AST · строки 25–40

```
27 Объявляет — SYMS_String8 *result = 0;
28 Выбор ветви — switch(arch)
30   Ветка default
30     Выходит из ближайшего цикла или switch — break;
31   Ветка SYMS_Arch_X64
31     Записывает в result значение syms_reg_names_X64
31     Выходит из ближайшего цикла или switch — break;
32   Ветка SYMS_Arch_X86
32     Записывает в result значение syms_reg_names_X86
32     Выходит из ближайшего цикла или switch — break;
33   Ветка SYMS_Arch_ARM
33     Записывает в result значение 0
33     Выходит из ближайшего цикла или switch — break;
34   Ветка SYMS_Arch_ARM32
34     Записывает в result значение 0
34     Выходит из ближайшего цикла или switch — break;
35   Ветка SYMS_Arch_PPC64
35     Записывает в result значение 0
35     Выходит из ближайшего цикла или switch — break;
36   Ветка SYMS_Arch_PPC
36     Записывает в result значение 0
36     Выходит из ближайшего цикла или switch — break;
37   Ветка SYMS_Arch_IA64
37     Записывает в result значение 0
37     Выходит из ближайшего цикла или switch — break;
39 Возвращает result
```

<a id="sym-1579253"></a>

## syms_reg_section_table_from_arch

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.c, строка 43 · function

```
SYMS_API SYMS_RegSection * syms_reg_section_table_from_arch(SYMS_Arch arch)
```

AST · строки 43–58

```
45 Объявляет — SYMS_RegSection *result = 0;
46 Выбор ветви — switch(arch)
48   Ветка default
48     Выходит из ближайшего цикла или switch — break;
49   Ветка SYMS_Arch_X64
49     Записывает в result значение syms_reg_section_X64
49     Выходит из ближайшего цикла или switch — break;
50   Ветка SYMS_Arch_X86
50     Записывает в result значение syms_reg_section_X86
50     Выходит из ближайшего цикла или switch — break;
51   Ветка SYMS_Arch_ARM
51     Записывает в result значение 0
51     Выходит из ближайшего цикла или switch — break;
52   Ветка SYMS_Arch_ARM32
52     Записывает в result значение 0
52     Выходит из ближайшего цикла или switch — break;
53   Ветка SYMS_Arch_PPC64
53     Записывает в result значение 0
53     Выходит из ближайшего цикла или switch — break;
54   Ветка SYMS_Arch_PPC
54     Записывает в result значение 0
54     Выходит из ближайшего цикла или switch — break;
55   Ветка SYMS_Arch_IA64
55     Записывает в result значение 0
55     Выходит из ближайшего цикла или switch — break;
57 Возвращает result
```

<a id="sym-1579254"></a>

## syms_reg_section_from_reg_id

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.c, строка 61 · function

```
SYMS_API SYMS_RegSection syms_reg_section_from_reg_id(SYMS_Arch arch,SYMS_RegID reg_id)
```

AST · строки 61–69

```
62 Объявляет — SYMS_RegSection result = {0};
63 Объявляет — SYMS_U64 count = syms_reg_count_from_arch(arch);
64 Объявляет — SYMS_RegSection *table = syms_reg_section_table_from_arch(arch);
65 Если (reg_id < count)
66   Записывает в result значение table[reg_id]
68 Возвращает (result)
```

<a id="sym-1579255"></a>

## syms_reg_count_from_arch

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.h, строка 7 · prototype

```
SYMS_API SYMS_U64 syms_reg_count_from_arch(SYMS_Arch arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579256"></a>

## syms_reg_name_table_from_arch

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.h, строка 8 · prototype

```
SYMS_API SYMS_String8 * syms_reg_name_table_from_arch(SYMS_Arch arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579257"></a>

## syms_reg_section_table_from_arch

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.h, строка 9 · prototype

```
SYMS_API SYMS_RegSection * syms_reg_section_table_from_arch(SYMS_Arch arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579258"></a>

## syms_reg_section_from_reg_id

Source/Runtime/SymsLib/syms/core/regs/syms_regs_helpers.h, строка 11 · prototype

```
SYMS_API SYMS_RegSection syms_reg_section_from_reg_id(SYMS_Arch arch,SYMS_RegID reg_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579259"></a>

## syms_x64_regs__set_full_regs_from_xsave_legacy

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.c, строка 10 · function

```
SYMS_API void syms_x64_regs__set_full_regs_from_xsave_legacy(SYMS_RegX64 * dst,SYMS_XSaveLegacy * src)
```

AST · строки 10–40

```
11 Записывает в dst->fcw.u16 значение src->fcw
12 Записывает в dst->fsw.u16 значение src->fsw
14 Записывает в dst->ftw.u16 значение src->ftw
15 Записывает в dst->fop.u16 значение src->fop
17 Записывает в dst->fip.u32 значение src->b64.fip
19 Записывает в dst->fcs.u16 значение 0
20 Записывает в dst->fdp.u32 значение src->b64.fdp
21 Записывает в dst->fds.u16 значение 0
22 Записывает в dst->mxcsr.u32 значение src->mxcsr
23 Записывает в dst->mxcsr_mask.u32 значение src->mxcsr_mask
26 Объявляет — SYMS_U8 *float_s = src->st_space;
27 Объявляет — SYMS_Reg80 *float_d = &dst->st0;
28 Цикл — for (SYMS_U32 n = 0; n < 8; n += 1, float_s += 16, float_d += 1)
29   Вызывает syms_memmove(float_d, float_s, sizeof(*float_d))
34 Объявляет — SYMS_U8 *xmm_s = src->xmm_space;
35 Объявляет — SYMS_Reg256 *xmm_d = &dst->ymm0;
36 Цикл — for (SYMS_U32 n = 0; n < 16; n += 1, xmm_s += 16, xmm_d += 1)
37   Вызывает syms_memmove(xmm_d, xmm_s, 16)
```

<a id="sym-1579260"></a>

## syms_x64_regs__set_xsave_legacy_from_full_regs

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.c, строка 43 · function

```
SYMS_API void syms_x64_regs__set_xsave_legacy_from_full_regs(SYMS_XSaveLegacy * dst,SYMS_RegX64 * src)
```

AST · строки 43–69

```
44 Записывает в dst->fcw значение src->fcw.u16
45 Записывает в dst->fsw значение src->fsw.u16
46 Записывает в dst->ftw значение src->ftw.u16
47 Записывает в dst->fop значение src->fop.u16
49 Записывает в dst->b64.fip значение src->fip.u32
50 Записывает в dst->b64.fdp значение src->fdp.u32
51 Записывает в dst->mxcsr значение src->mxcsr.u32
52 Записывает в dst->mxcsr_mask значение src->mxcsr_mask.u32
55 Объявляет — SYMS_U8 *float_d = dst->st_space;
56 Объявляет — SYMS_Reg80 *float_s = &src->st0;
57 Цикл — for (SYMS_U32 n = 0; n < 8; n += 1, float_s += 1, float_d += 16)
58   Вызывает syms_memmove(float_d, float_s, sizeof(*float_s))
63 Объявляет — SYMS_U8 *xmm_d = dst->xmm_space;
64 Объявляет — SYMS_Reg256 *xmm_s = &src->ymm0;
65 Цикл — for (SYMS_U32 n = 0; n < 16; n += 1, xmm_s += 1, xmm_d += 16)
66   Вызывает syms_memmove(xmm_d, xmm_s, 16)
```

<a id="sym-1579261"></a>

## syms_x64_regs__set_full_regs_from_xsave_avx_extension

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.c, строка 72 · function

```
SYMS_API void syms_x64_regs__set_full_regs_from_xsave_avx_extension(SYMS_RegX64 * dst,void * src)
```

AST · строки 72–78

```
73 Объявляет — SYMS_U8 *ymm_s = (SYMS_U8*)src;
74 Объявляет — SYMS_Reg256 *ymm_d = &dst->ymm0;
75 Цикл — for (U32 n = 0; n < 16; n += 1, ymm_s += 16, ymm_d += 1)
76   Вызывает MemoryCopy(((SYMS_U8*)ymm_d) + 16, ymm_s, 16)
```

<a id="sym-1579262"></a>

## syms_x64_regs__set_xsave_avx_extension_from_full_regs

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.c, строка 81 · function

```
SYMS_API void syms_x64_regs__set_xsave_avx_extension_from_full_regs(void * dst,SYMS_RegX64 * src)
```

AST · строки 81–87

```
82 Объявляет — SYMS_U8 *ymm_d = (SYMS_U8*)dst;
83 Объявляет — SYMS_Reg256 *ymm_s = &src->ymm0;
84 Цикл — for (SYMS_U32 n = 0; n < 16; n += 1, ymm_s += 1, ymm_d += 16)
85   Вызывает syms_memmove(ymm_d, ((SYMS_U8*)ymm_s) + 16, 16)
```

<a id="sym-1579263"></a>

## syms_x64_regs__set_full_regs_from_xsave_legacy

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.h, строка 72 · prototype

```
SYMS_API void syms_x64_regs__set_full_regs_from_xsave_legacy(SYMS_RegX64 * dst,SYMS_XSaveLegacy * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579264"></a>

## syms_x64_regs__set_xsave_legacy_from_full_regs

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.h, строка 73 · prototype

```
SYMS_API void syms_x64_regs__set_xsave_legacy_from_full_regs(SYMS_XSaveLegacy * dst,SYMS_RegX64 * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579265"></a>

## syms_x64_regs__set_full_regs_from_xsave_avx_extension

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.h, строка 74 · prototype

```
SYMS_API void syms_x64_regs__set_full_regs_from_xsave_avx_extension(SYMS_RegX64 * dst,void * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579266"></a>

## syms_x64_regs__set_xsave_avx_extension_from_full_regs

Source/Runtime/SymsLib/syms/core/regs/syms_regs_x64.h, строка 75 · prototype

```
SYMS_API void syms_x64_regs__set_xsave_avx_extension_from_full_regs(void * dst,SYMS_RegX64 * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579267"></a>

## syms_ext_match_key_match

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 16 · function

```
SYMS_API SYMS_B32 syms_ext_match_key_match(SYMS_ExtMatchKey * a,SYMS_ExtMatchKey * b)
```

AST · строки 16–19

```
17 Объявляет — SYMS_B32 result = (syms_memcmp(a, b, sizeof(*a)) == 0);
18 Возвращает (result)
```

<a id="sym-1579268"></a>

## syms_make_usid

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 22 · function

```
SYMS_API SYMS_USID syms_make_usid(SYMS_UnitID uid,SYMS_SymbolID sid)
```

AST · строки 22–25

```
23 Объявляет — SYMS_USID result = {uid, sid};
24 Возвращает (result)
```

<a id="sym-1579269"></a>

## syms_push_sid_to_list

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 28 · function

```
SYMS_API void syms_push_sid_to_list(SYMS_Arena * arena,SYMS_SymbolIDList * list,SYMS_SymbolID id)
```

AST · строки 28–33

```
29 Объявляет — SYMS_SymbolIDNode *node = syms_push_array(arena, SYMS_SymbolIDNode, 1);
30 Записывает в node->id значение id
31 Вызывает SYMS_QueuePush(list->first, list->last, node)
32 Обновляет list->count операцией += с 1
```

<a id="sym-1579270"></a>

## syms_type_kind_fwd_from_main

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 36 · function

```
SYMS_API SYMS_TypeKind syms_type_kind_fwd_from_main(SYMS_TypeKind kind)
```

AST · строки 36–45

```
37 Объявляет — SYMS_TypeKind result = SYMS_TypeKind_Null;
38 Выбор ветви — switch (kind)
39   Ветка SYMS_TypeKind_Struct
39     Записывает в result значение SYMS_TypeKind_ForwardStruct
39     Выходит из ближайшего цикла или switch — break;
40   Ветка SYMS_TypeKind_Class
40     Записывает в result значение SYMS_TypeKind_ForwardClass
40     Выходит из ближайшего цикла или switch — break;
41   Ветка SYMS_TypeKind_Union
41     Записывает в result значение SYMS_TypeKind_ForwardUnion
41     Выходит из ближайшего цикла или switch — break;
42   Ветка SYMS_TypeKind_Enum
42     Записывает в result значение SYMS_TypeKind_ForwardEnum
42     Выходит из ближайшего цикла или switch — break;
44 Возвращает (result)
```

<a id="sym-1579271"></a>

## syms_type_kind_main_from_fwd

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 48 · function

```
SYMS_API SYMS_TypeKind syms_type_kind_main_from_fwd(SYMS_TypeKind kind)
```

AST · строки 48–57

```
49 Объявляет — SYMS_TypeKind result = SYMS_TypeKind_Null;
50 Выбор ветви — switch (kind)
51   Ветка SYMS_TypeKind_ForwardStruct
51     Записывает в result значение SYMS_TypeKind_Struct
51     Выходит из ближайшего цикла или switch — break;
52   Ветка SYMS_TypeKind_ForwardClass
52     Записывает в result значение SYMS_TypeKind_Class
52     Выходит из ближайшего цикла или switch — break;
53   Ветка SYMS_TypeKind_ForwardUnion
53     Записывает в result значение SYMS_TypeKind_Union
53     Выходит из ближайшего цикла или switch — break;
54   Ветка SYMS_TypeKind_ForwardEnum
54     Записывает в result значение SYMS_TypeKind_Enum
54     Выходит из ближайшего цикла или switch — break;
56 Возвращает (result)
```

<a id="sym-1579272"></a>

## syms_type_kind_is_basic

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 60 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_basic(SYMS_TypeKind kind)
```

AST · строки 60–63

```
61 Объявляет — SYMS_B32 result = (SYMS_TypeKind_Int8 <= kind && kind <= SYMS_TypeKind_Void);
62 Возвращает (result)
```

<a id="sym-1579273"></a>

## syms_type_kind_is_basic_or_enum

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 66 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_basic_or_enum(SYMS_TypeKind kind)
```

AST · строки 66–70

```
67 Объявляет — SYMS_B32 result = ((SYMS_TypeKind_Int8 <= kind && kind <= SYMS_TypeKind_Void) || kind == SYMS_TypeKind_Enum || kind == SYMS_TypeKind_ForwardEnum);
69 Возвращает (result)
```

<a id="sym-1579274"></a>

## syms_type_kind_is_integer

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 73 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_integer(SYMS_TypeKind kind)
```

AST · строки 73–76

```
74 Объявляет — SYMS_B32 result = (SYMS_TypeKind_Int8 <= kind && kind <= SYMS_TypeKind_Bool);
75 Возвращает (result)
```

<a id="sym-1579275"></a>

## syms_type_kind_is_signed

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 79 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_signed(SYMS_TypeKind kind)
```

AST · строки 79–82

```
80 Объявляет — SYMS_B32 result = (SYMS_TypeKind_Int8 <= kind && kind <= SYMS_TypeKind_Int128);
81 Возвращает (result)
```

<a id="sym-1579276"></a>

## syms_type_kind_is_complex

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 85 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_complex(SYMS_TypeKind kind)
```

AST · строки 85–88

```
86 Объявляет — SYMS_B32 result = (SYMS_TypeKind_Complex32 <= kind && kind <= SYMS_TypeKind_Complex128);
87 Возвращает (result)
```

<a id="sym-1579277"></a>

## syms_type_kind_is_user_defined

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 91 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_user_defined(SYMS_TypeKind kind)
```

AST · строки 91–94

```
92 Объявляет — SYMS_B32 result = (SYMS_TypeKind_Struct <= kind && kind <= SYMS_TypeKind_ForwardEnum);
93 Возвращает (result)
```

<a id="sym-1579278"></a>

## syms_type_kind_is_record

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 97 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_record(SYMS_TypeKind kind)
```

AST · строки 97–100

```
98 Объявляет — SYMS_B32 result = (SYMS_TypeKind_Struct <= kind && kind <= SYMS_TypeKind_Union);
99 Возвращает (result)
```

<a id="sym-1579279"></a>

## syms_type_kind_is_enum

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 103 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_enum(SYMS_TypeKind kind)
```

AST · строки 103–106

```
104 Объявляет — SYMS_B32 result = (kind == SYMS_TypeKind_Enum);
105 Возвращает (result)
```

<a id="sym-1579280"></a>

## syms_type_kind_is_forward

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 109 · function

```
SYMS_API SYMS_B32 syms_type_kind_is_forward(SYMS_TypeKind kind)
```

AST · строки 109–112

```
110 Объявляет — SYMS_B32 result = (SYMS_TypeKind_ForwardStruct <= kind && kind <= SYMS_TypeKind_ForwardEnum);
111 Возвращает (result)
```

<a id="sym-1579281"></a>

## syms_sid_array_from_list

Source/Runtime/SymsLib/syms/core/syms_debug_info.c, строка 115 · function

```
SYMS_API SYMS_SymbolIDArray syms_sid_array_from_list(SYMS_Arena * arena,SYMS_SymbolIDList * list)
```

AST · строки 115–131

```
116 Объявляет — SYMS_SymbolIDArray result = {0};
117 Записывает в result.count значение list->count
118 Записывает в result.ids значение syms_push_array(arena, SYMS_SymbolID, result.count)
119 Объявляет — SYMS_SymbolID *id_ptr = result.ids;
120 Объявляет — SYMS_SymbolID *id_opl = result.ids + result.count;
121 Цикл — for (SYMS_SymbolIDNode *node = list->first; node != 0 && id_ptr < id_opl; node = node->next, id_ptr += 1)
124   Записывает в *id_ptr значение node->id
126 Если (id_ptr < id_opl)
127   Вызывает syms_arena_put_back(arena, (id_opl - id_ptr)*sizeof(*id_ptr))
128   Записывает в result.count значение (id_ptr - result.ids)
130 Возвращает (result)
```

<a id="sym-1579282"></a>

## syms_ext_match_key_match

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 405 · prototype

```
SYMS_C_LINKAGE_BEGIN SYMS_API SYMS_B32 syms_ext_match_key_match(SYMS_ExtMatchKey * a,SYMS_ExtMatchKey * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579283"></a>

## syms_make_usid

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 407 · prototype

```
SYMS_API SYMS_USID syms_make_usid(SYMS_UnitID uid,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579284"></a>

## syms_type_kind_fwd_from_main

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 409 · prototype

```
SYMS_API SYMS_TypeKind syms_type_kind_fwd_from_main(SYMS_TypeKind type_kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579285"></a>

## syms_type_kind_main_from_fwd

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 410 · prototype

```
SYMS_API SYMS_TypeKind syms_type_kind_main_from_fwd(SYMS_TypeKind type_kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579286"></a>

## syms_type_kind_is_basic

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 411 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_basic(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579287"></a>

## syms_type_kind_is_basic_or_enum

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 412 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_basic_or_enum(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579288"></a>

## syms_type_kind_is_integer

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 413 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_integer(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579289"></a>

## syms_type_kind_is_signed

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 414 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_signed(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579290"></a>

## syms_type_kind_is_complex

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 415 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_complex(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579291"></a>

## syms_type_kind_is_user_defined

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 416 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_user_defined(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579292"></a>

## syms_type_kind_is_record

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 417 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_record(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579293"></a>

## syms_type_kind_is_enum

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 418 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_enum(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579294"></a>

## syms_type_kind_is_forward

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 419 · prototype

```
SYMS_API SYMS_B32 syms_type_kind_is_forward(SYMS_TypeKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579295"></a>

## syms_sid_array_from_list

Source/Runtime/SymsLib/syms/core/syms_debug_info.h, строка 421 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_sid_array_from_list(SYMS_Arena * arena,SYMS_SymbolIDList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579296"></a>

## syms_eval_op_params

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 18 · function

```
SYMS_API SYMS_EvalOpParams syms_eval_op_params(SYMS_U64 p)
```

AST · строки 18–22

```
19 Объявляет — SYMS_EvalOpParams result = {0};
20 Записывает в result.u64[0] значение p
21 Возвращает (result)
```

<a id="sym-1579297"></a>

## syms_eval_op_params_2u8

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 25 · function

```
SYMS_API SYMS_EvalOpParams syms_eval_op_params_2u8(SYMS_U8 p1,SYMS_U8 p2)
```

AST · строки 25–30

```
26 Объявляет — SYMS_EvalOpParams result = {0};
27 Записывает в result.u8[0] значение p1
28 Записывает в result.u8[1] значение p2
29 Возвращает (result)
```

<a id="sym-1579298"></a>

## syms_eval_op_params_2u16

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 33 · function

```
SYMS_API SYMS_EvalOpParams syms_eval_op_params_2u16(SYMS_U16 p1,SYMS_U16 p2)
```

AST · строки 33–38

```
34 Объявляет — SYMS_EvalOpParams result = {0};
35 Записывает в result.u16[0] значение p1
36 Записывает в result.u16[1] значение p2
37 Возвращает (result)
```

<a id="sym-1579299"></a>

## syms_eval_op_push

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 41 · function

```
SYMS_API void syms_eval_op_push(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_EvalOp op,SYMS_EvalOpParams params)
```

AST · строки 41–58

```
42 Вызывает SYMS_ASSERT(op < SYMS_EvalOp_COUNT)
45 Объявляет — SYMS_EvalOpNode *loose_op = syms_push_array(arena, SYMS_EvalOpNode, 1);
46 Записывает в loose_op->op значение op
47 Записывает в loose_op->params значение params
51 Объявляет — SYMS_U8 ctrlbits = syms_eval_opcode_ctrlbits[op];
52 Объявляет — SYMS_U64 extra_byte_count = (ctrlbits >> SYMS_EvalOpCtrlBits_DecodeShft)&SYMS_EvalOpCtrlBits_DecodeMask;
55 Вызывает SYMS_QueuePush(list->first, list->last, loose_op)
56 Объявляет — SYMS_U64 encoded_byte_count = 1 + extra_byte_count;
57 Обновляет list->byte_count операцией += с encoded_byte_count
```

<a id="sym-1579300"></a>

## syms_eval_op_push_bytecode

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 61 · function

```
SYMS_API void syms_eval_op_push_bytecode(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_String8 bytecode)
```

AST · строки 61–70

```
63 Объявляет — SYMS_EvalOpNode *loose_op = syms_push_array(arena, SYMS_EvalOpNode, 1);
64 Записывает в loose_op->op значение SYMS_EvalIRExtKind_Bytecode
65 Записывает в loose_op->params.data значение bytecode
68 Вызывает SYMS_QueuePush(list->first, list->last, loose_op)
69 Обновляет list->byte_count операцией += с bytecode.size
```

<a id="sym-1579301"></a>

## syms_eval_op_list_concat_in_place

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 73 · function

```
SYMS_API void syms_eval_op_list_concat_in_place(SYMS_EvalOpList * left_dst,SYMS_EvalOpList * right_destroyed)
```

AST · строки 73–86

```
74 Обновляет left_dst->byte_count операцией += с right_destroyed->byte_count
75 Если (left_dst->last != 0)
76   Если (right_destroyed->last != 0)
77     Записывает в left_dst->last->next значение right_destroyed->first
78     Записывает в left_dst->last значение right_destroyed->last
81 Иначе
82   Записывает в left_dst->first значение right_destroyed->first
83   Записывает в left_dst->last значение right_destroyed->last
85 Вызывает syms_memzero_struct(right_destroyed)
```

<a id="sym-1579302"></a>

## syms_eval_op_encode_u

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 89 · function

```
SYMS_API void syms_eval_op_encode_u(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_U64 u)
```

AST · строки 89–101

```
90 Объявляет — SYMS_EvalOp op = SYMS_EvalOp_ConstU64;
91 Если (u <= SYMS_U8_MAX)
92   Записывает в op значение SYMS_EvalOp_ConstU8
94 Иначе
94   Если (u <= SYMS_U16_MAX)
95     Записывает в op значение SYMS_EvalOp_ConstU16
97   Иначе
97     Если (u <= SYMS_U32_MAX)
98       Записывает в op значение SYMS_EvalOp_ConstU32
100 Вызывает syms_eval_op_push(arena, list, op, syms_eval_op_params(u))
```

<a id="sym-1579303"></a>

## syms_eval_op_encode_s

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 104 · function

```
SYMS_API void syms_eval_op_encode_s(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_S64 s)
```

AST · строки 104–123

```
105 Объявляет — SYMS_U64 size = 64;
106 Объявляет — SYMS_EvalOp op = SYMS_EvalOp_ConstU64;
107 Если (SYMS_S8_MIN <= s && s <= SYMS_S8_MAX)
108   Записывает в op значение SYMS_EvalOp_ConstU8
109   Записывает в size значение 8
111 Иначе
111   Если (SYMS_S16_MIN <= s && s <= SYMS_S16_MAX)
112     Записывает в op значение SYMS_EvalOp_ConstU16
113     Записывает в size значение 16
115   Иначе
115     Если (SYMS_S32_MIN <= s && s <= SYMS_S32_MAX)
116       Записывает в op значение SYMS_EvalOp_ConstU32
117       Записывает в size значение 32
119 Вызывает syms_eval_op_push(arena, list, op, syms_eval_op_params((SYMS_U64)s))
120 Если (size < 64)
121   Вызывает syms_eval_op_push(arena, list, SYMS_EvalOp_TruncSigned, syms_eval_op_params(size))
```

<a id="sym-1579304"></a>

## syms_eval_op_encode_reg_section

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 126 · function

```
SYMS_API void syms_eval_op_encode_reg_section(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_RegSection sec)
```

AST · строки 126–129

```
127 Объявляет — SYMS_U64 u64 = sec.off | sec.size << 16;
128 Вызывает syms_eval_op_encode_u(arena, list, u64)
```

<a id="sym-1579305"></a>

## syms_eval_op_encode_reg

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 132 · function

```
SYMS_API void syms_eval_op_encode_reg(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_Arch arch,SYMS_RegID reg_id)
```

AST · строки 132–135

```
133 Объявляет — SYMS_RegSection sec = syms_reg_section_from_reg_id(arch, reg_id);
134 Вызывает syms_eval_op_encode_reg_section(arena, list, sec)
```

<a id="sym-1579306"></a>

## syms_eval_opcode_type_compatible

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 140 · function

```
SYMS_API SYMS_B32 syms_eval_opcode_type_compatible(SYMS_EvalOp op,SYMS_EvalTypeGroup group)
```

AST · строки 140–162

```
141 Объявляет — SYMS_B32 result = syms_false;
142 Выбор ветви — switch (op)
143   Ветка SYMS_EvalOp_Neg
143   Ветка SYMS_EvalOp_Add
143   Ветка SYMS_EvalOp_Sub
144   Ветка SYMS_EvalOp_Mul
144   Ветка SYMS_EvalOp_Div
145   Ветка SYMS_EvalOp_EqEq
145   Ветка SYMS_EvalOp_NtEq
146   Ветка SYMS_EvalOp_LsEq
146   Ветка SYMS_EvalOp_GrEq
146   Ветка SYMS_EvalOp_Less
146   Ветка SYMS_EvalOp_Grtr
148     Если (group != SYMS_EvalTypeGroup_Other)
149       Записывает в result значение syms_true
151     Выходит из ближайшего цикла или switch — break;
152   Ветка SYMS_EvalOp_Mod
152   Ветка SYMS_EvalOp_LShift
152   Ветка SYMS_EvalOp_RShift
153   Ветка SYMS_EvalOp_BitNot
153   Ветка SYMS_EvalOp_BitAnd
153   Ветка SYMS_EvalOp_BitXor
153   Ветка SYMS_EvalOp_BitOr
154   Ветка SYMS_EvalOp_LogNot
154   Ветка SYMS_EvalOp_LogAnd
154   Ветка SYMS_EvalOp_LogOr
156     Если (group == SYMS_EvalTypeGroup_S || group == SYMS_EvalTypeGroup_U)
157       Записывает в result значение syms_true
159     Выходит из ближайшего цикла или switch — break;
161 Возвращает (result)
```

<a id="sym-1579307"></a>

## syms_eval_bytecode_from_op_list

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 167 · function

```
SYMS_API SYMS_String8 syms_eval_bytecode_from_op_list(SYMS_Arena * arena,SYMS_EvalOpList * list)
```

AST · строки 167–216

```
169 Объявляет — SYMS_String8 result = {0};
170 Записывает в result.size значение list->byte_count
171 Записывает в result.str значение syms_push_array(arena, SYMS_U8, result.size)
174 Объявляет — SYMS_U8 *ptr = result.str;
175 Объявляет — SYMS_U8 *opl = result.str + result.size;
176 Цикл — for (SYMS_EvalOpNode *node = list->first; node != 0; node = node->next)
179   Объявляет — SYMS_U32 op = node->op;
181   Выбор ветви — switch (op)
182     Ветка default
185       Объявляет — SYMS_U8 ctrlbits = syms_eval_opcode_ctrlbits[op];
186       Объявляет — SYMS_U64 extra_byte_count = (ctrlbits >> SYMS_EvalOpCtrlBits_DecodeShft)&SYMS_EvalOpCtrlBits_DecodeMask;
188       Объявляет — SYMS_U8 *next_ptr = ptr + 1 + extra_byte_count;
189       Вызывает SYMS_ASSERT(next_ptr <= opl)
192       Записывает в ptr[0] значение op
193       Вызывает syms_memmove(ptr + 1, &node->params, extra_byte_count)
196       Записывает в ptr значение next_ptr
197       Выходит из ближайшего цикла или switch — break;
199     Ветка SYMS_EvalIRExtKind_Bytecode
202       Объявляет — SYMS_U64 size = node->params.data.size;
203       Объявляет — SYMS_U8 *next_ptr = ptr + size;
204       Вызывает SYMS_ASSERT(next_ptr <= opl)
207       Вызывает syms_memmove(ptr, node->params.data.str, size)
210       Записывает в ptr значение next_ptr
211       Выходит из ближайшего цикла или switch — break;
215 Возвращает (result)
```

<a id="sym-1579308"></a>

## syms_eval_ir_tree_const_u

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 221 · function

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_const_u(SYMS_Arena * arena,SYMS_U64 v)
```

AST · строки 221–239

```
223 Объявляет — SYMS_EvalOp op = SYMS_EvalOp_ConstU64;
224 Если (v < 0x100)
225   Записывает в op значение SYMS_EvalOp_ConstU8
227 Иначе
227   Если (v < 0x10000)
228     Записывает в op значение SYMS_EvalOp_ConstU16
230   Иначе
230     Если (v < 0x100000000)
231       Записывает в op значение SYMS_EvalOp_ConstU32
235 Объявляет — SYMS_EvalIRTree *result = syms_push_array_zero(arena, SYMS_EvalIRTree, 1);
236 Записывает в result->op значение op
237 Записывает в result->params значение syms_eval_op_params(v)
238 Возвращает (result)
```

<a id="sym-1579309"></a>

## syms_eval_ir_tree_unary_op

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 242 · function

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_unary_op(SYMS_Arena * arena,SYMS_EvalOp op,SYMS_EvalTypeGroup group,SYMS_EvalIRTree * c)
```

AST · строки 242–248

```
243 Объявляет — SYMS_EvalIRTree *result = syms_push_array_zero(arena, SYMS_EvalIRTree, 1);
244 Записывает в result->op значение op
245 Записывает в result->params значение syms_eval_op_params(group)
246 Записывает в result->children[0] значение c
247 Возвращает (result)
```

<a id="sym-1579310"></a>

## syms_eval_ir_tree_binary_op

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 251 · function

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_binary_op(SYMS_Arena * arena,SYMS_EvalOp op,SYMS_EvalTypeGroup group,SYMS_EvalIRTree * l,SYMS_EvalIRTree * r)
```

AST · строки 251–259

```
253 Объявляет — SYMS_EvalIRTree *result = syms_push_array_zero(arena, SYMS_EvalIRTree, 1);
254 Записывает в result->op значение op
255 Записывает в result->params значение syms_eval_op_params(group)
256 Записывает в result->children[0] значение l
257 Записывает в result->children[1] значение r
258 Возвращает (result)
```

<a id="sym-1579311"></a>

## syms_eval_ir_tree_binary_op_u

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 262 · function

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_binary_op_u(SYMS_Arena * arena,SYMS_EvalOp op,SYMS_EvalIRTree * l,SYMS_EvalIRTree * r)
```

AST · строки 262–265

```
263 Объявляет — SYMS_EvalIRTree *result = syms_eval_ir_tree_binary_op(arena, op, SYMS_EvalTypeGroup_U, l, r);
264 Возвращает (result)
```

<a id="sym-1579312"></a>

## syms_eval_ir_tree_conditional

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 268 · function

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_conditional(SYMS_Arena * arena,SYMS_EvalIRTree * c,SYMS_EvalIRTree * l,SYMS_EvalIRTree * r)
```

AST · строки 268–275

```
269 Объявляет — SYMS_EvalIRTree *result = syms_push_array_zero(arena, SYMS_EvalIRTree, 1);
270 Записывает в result->op значение SYMS_EvalOp_Cond
271 Записывает в result->children[0] значение c
272 Записывает в result->children[1] значение l
273 Записывает в result->children[2] значение r
274 Возвращает (result)
```

<a id="sym-1579313"></a>

## syms_eval_ir_tree_bytecode_no_copy

Source/Runtime/SymsLib/syms/core/syms_eval.c, строка 278 · function

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_bytecode_no_copy(SYMS_Arena * arena,SYMS_String8 bytecode)
```

AST · строки 278–283

```
279 Объявляет — SYMS_EvalIRTree *result = syms_push_array_zero(arena, SYMS_EvalIRTree, 1);
280 Записывает в result->op значение SYMS_EvalIRExtKind_Bytecode
281 Записывает в result->params.data значение bytecode
282 Возвращает (result)
```

<a id="sym-1579314"></a>

## syms_eval_op_params

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 78 · prototype

```
SYMS_API SYMS_EvalOpParams syms_eval_op_params(SYMS_U64 p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579315"></a>

## syms_eval_op_params_2u8

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 79 · prototype

```
SYMS_API SYMS_EvalOpParams syms_eval_op_params_2u8(SYMS_U8 p1,SYMS_U8 p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579316"></a>

## syms_eval_op_params_2u16

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 80 · prototype

```
SYMS_API SYMS_EvalOpParams syms_eval_op_params_2u16(SYMS_U16 p1,SYMS_U16 p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579317"></a>

## syms_eval_op_push

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 82 · prototype

```
SYMS_API void syms_eval_op_push(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_EvalOp op,SYMS_EvalOpParams params)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1730](symbols-1580.md#sym-1579076) · [строка 2060](symbols-1580.md#sym-1579078) · [строка 100](symbols-1580.md#sym-1579302) · [строка 119](symbols-1580.md#sym-1579303)

<a id="sym-1579318"></a>

## syms_eval_op_push_bytecode

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 84 · prototype

```
SYMS_API void syms_eval_op_push_bytecode(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_String8 bytecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579319"></a>

## syms_eval_op_list_concat_in_place

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 85 · prototype

```
SYMS_API void syms_eval_op_list_concat_in_place(SYMS_EvalOpList * left_dst,SYMS_EvalOpList * right_destroyed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579320"></a>

## syms_eval_op_encode_u

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 87 · prototype

```
SYMS_API void syms_eval_op_encode_u(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_U64 u)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1789](symbols-1580.md#sym-1579076) · [строка 2062](symbols-1580.md#sym-1579078) · [строка 128](symbols-1580.md#sym-1579304)

<a id="sym-1579321"></a>

## syms_eval_op_encode_s

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 88 · prototype

```
SYMS_API void syms_eval_op_encode_s(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_S64 s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579322"></a>

## syms_eval_op_encode_reg_section

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 90 · prototype

```
SYMS_API void syms_eval_op_encode_reg_section(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_RegSection sec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2041](symbols-1580.md#sym-1579078) · [строка 134](symbols-1580.md#sym-1579305)

<a id="sym-1579323"></a>

## syms_eval_op_encode_reg

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 91 · prototype

```
SYMS_API void syms_eval_op_encode_reg(SYMS_Arena * arena,SYMS_EvalOpList * list,SYMS_Arch arch,SYMS_RegID reg_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579324"></a>

## syms_eval_opcode_type_compatible

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 96 · prototype

```
SYMS_API SYMS_B32 syms_eval_opcode_type_compatible(SYMS_EvalOp op,SYMS_EvalTypeGroup group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579325"></a>

## syms_eval_bytecode_from_op_list

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 100 · prototype

```
SYMS_API SYMS_String8 syms_eval_bytecode_from_op_list(SYMS_Arena * arena,SYMS_EvalOpList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579326"></a>

## syms_eval_ir_tree_const_u

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 104 · prototype

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_const_u(SYMS_Arena * arena,SYMS_U64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579327"></a>

## syms_eval_ir_tree_unary_op

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 105 · prototype

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_unary_op(SYMS_Arena * arena,SYMS_EvalOp op,SYMS_EvalTypeGroup group,SYMS_EvalIRTree * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579328"></a>

## syms_eval_ir_tree_binary_op

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 107 · prototype

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_binary_op(SYMS_Arena * arena,SYMS_EvalOp op,SYMS_EvalTypeGroup group,SYMS_EvalIRTree * l,SYMS_EvalIRTree * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579329"></a>

## syms_eval_ir_tree_binary_op_u

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 110 · prototype

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_binary_op_u(SYMS_Arena * arena,SYMS_EvalOp op,SYMS_EvalIRTree * l,SYMS_EvalIRTree * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579330"></a>

## syms_eval_ir_tree_conditional

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 112 · prototype

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_conditional(SYMS_Arena * arena,SYMS_EvalIRTree * c,SYMS_EvalIRTree * l,SYMS_EvalIRTree * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579331"></a>

## syms_eval_ir_tree_bytecode_no_copy

Source/Runtime/SymsLib/syms/core/syms_eval.h, строка 114 · prototype

```
SYMS_API SYMS_EvalIRTree * syms_eval_ir_tree_bytecode_no_copy(SYMS_Arena * arena,SYMS_String8 bytecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579332"></a>

## syms_file_accel_from_data

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 10 · function

```
SYMS_API SYMS_FileAccel * syms_file_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

AST · строки 10–29

```
11 Объявляет — SYMS_FileAccel *result = (SYMS_FileAccel*)&syms_format_nil;
14 Если (result->format == SYMS_FileFormat_Null)
15   Записывает в result значение (SYMS_FileAccel*)syms_pe_file_accel_from_data(arena, data)
17 Если (result->format == SYMS_FileFormat_Null)
18   Записывает в result значение (SYMS_FileAccel*)syms_pdb_file_accel_from_data(arena, data)
20 Если (result->format == SYMS_FileFormat_Null)
21   Записывает в result значение (SYMS_FileAccel*)syms_elf_file_accel_from_data(arena, data)
23 Если (result->format == SYMS_FileFormat_Null)
24   Записывает в result значение (SYMS_FileAccel*)syms_mach_file_accel_from_data(arena, data)
27 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
28 Возвращает (result)
```

<a id="sym-1579333"></a>

## syms_file_format_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 32 · function

```
SYMS_API SYMS_FileFormat syms_file_format_from_file(SYMS_FileAccel * accel)
```

AST · строки 32–35

```
33 Объявляет — SYMS_FileFormat result = accel->format;
34 Возвращает (result)
```

<a id="sym-1579334"></a>

## syms_file_is_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 41 · function

```
SYMS_API SYMS_B32 syms_file_is_bin(SYMS_FileAccel * file)
```

AST · строки 41–57

```
42 Объявляет — SYMS_B32 result = syms_false;
43 Выбор ветви — switch (file->format)
44   Ветка SYMS_FileFormat_PE
45   Ветка SYMS_FileFormat_ELF
47     Записывает в result значение syms_true
48     Выходит из ближайшего цикла или switch — break;
50   Ветка SYMS_FileFormat_MACH
52     Записывает в result значение syms_mach_file_is_bin(&file->mach_accel)
53     Выходит из ближайшего цикла или switch — break;
55 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
56 Возвращает (result)
```

<a id="sym-1579335"></a>

## syms_bin_accel_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 60 · function

```
SYMS_API SYMS_BinAccel * syms_bin_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_FileAccel * file)
```

AST · строки 60–82

```
61 Вызывает SYMS_ProfBegin("syms_bin_accel_from_file")
62 Объявляет — SYMS_BinAccel *result = (SYMS_BinAccel*)&syms_format_nil;
63 Выбор ветви — switch (file->format)
64   Ветка SYMS_FileFormat_PE
66     Записывает в result значение (SYMS_BinAccel*)syms_pe_bin_accel_from_file(arena, data, &file->pe_accel)
67     Выходит из ближайшего цикла или switch — break;
69   Ветка SYMS_FileFormat_ELF
71     Записывает в result значение (SYMS_BinAccel*)syms_elf_bin_accel_from_file(arena, data, &file->elf_accel)
72     Выходит из ближайшего цикла или switch — break;
74   Ветка SYMS_FileFormat_MACH
76     Записывает в result значение (SYMS_BinAccel*)syms_mach_bin_accel_from_file(arena, data, &file->mach_accel)
77     Выходит из ближайшего цикла или switch — break;
79 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
80 Вызывает SYMS_ProfEnd()
81 Возвращает (result)
```

<a id="sym-1579336"></a>

## syms_arch_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 86 · function

```
SYMS_API SYMS_Arch syms_arch_from_bin(SYMS_BinAccel * bin)
```

AST · строки 86–108

```
87 Вызывает SYMS_ProfBegin("syms_arch_from_bin")
88 Объявляет — SYMS_Arch result = SYMS_Arch_Null;
89 Выбор ветви — switch (bin->format)
90   Ветка SYMS_FileFormat_PE
92     Записывает в result значение syms_pe_arch_from_bin(&bin->pe_accel)
93     Выходит из ближайшего цикла или switch — break;
95   Ветка SYMS_FileFormat_ELF
97     Записывает в result значение syms_elf_arch_from_bin(&bin->elf_accel)
98     Выходит из ближайшего цикла или switch — break;
100   Ветка SYMS_FileFormat_MACH
102     Записывает в result значение syms_mach_arch_from_bin(&bin->mach_accel)
103     Выходит из ближайшего цикла или switch — break;
105 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
106 Вызывает SYMS_ProfEnd()
107 Возвращает (result)
```

<a id="sym-1579337"></a>

## syms_ext_file_list_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 112 · function

```
SYMS_API SYMS_ExtFileList syms_ext_file_list_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * accel)
```

AST · строки 112–129

```
113 Вызывает SYMS_ProfBegin("syms_ext_file_list_from_bin")
114 Объявляет — SYMS_ExtFileList result = {0};
115 Выбор ветви — switch (accel->format)
116   Ветка SYMS_FileFormat_PE
118     Записывает в result значение syms_pe_ext_file_list_from_bin(arena, data, &accel->pe_accel)
119     Выходит из ближайшего цикла или switch — break;
121   Ветка SYMS_FileFormat_ELF
123     Записывает в result значение syms_elf_ext_file_list_from_bin(arena, data, &accel->elf_accel)
124     Выходит из ближайшего цикла или switch — break;
126 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
127 Вызывает SYMS_ProfEnd()
128 Возвращает (result)
```

<a id="sym-1579338"></a>

## syms_sec_info_array_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 133 · function

```
SYMS_API SYMS_SecInfoArray syms_sec_info_array_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

AST · строки 133–155

```
134 Вызывает SYMS_ProfBegin("syms_sec_info_array_from_bin")
135 Объявляет — SYMS_SecInfoArray result = {0};
136 Выбор ветви — switch (bin->format)
137   Ветка SYMS_FileFormat_PE
139     Записывает в result значение syms_pe_sec_info_array_from_bin(arena, data, &bin->pe_accel)
140     Выходит из ближайшего цикла или switch — break;
142   Ветка SYMS_FileFormat_ELF
144     Записывает в result значение syms_elf_sec_info_array_from_bin(arena, data, &bin->elf_accel)
145     Выходит из ближайшего цикла или switch — break;
147   Ветка SYMS_FileFormat_MACH
149     Записывает в result значение syms_mach_sec_info_array_from_bin(arena, data, &bin->mach_accel)
150     Выходит из ближайшего цикла или switch — break;
152 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
153 Вызывает SYMS_ProfEnd()
154 Возвращает (result)
```

<a id="sym-1579339"></a>

## syms_default_vbase_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 160 · function

```
SYMS_API SYMS_U64 syms_default_vbase_from_bin(SYMS_BinAccel * bin)
```

AST · строки 160–182

```
161 Вызывает SYMS_ProfBegin("syms_default_vbase_from_bin")
162 Объявляет — SYMS_U64 result = 0;
163 Выбор ветви — switch (bin->format)
164   Ветка SYMS_FileFormat_PE
167     Выходит из ближайшего цикла или switch — break;
169   Ветка SYMS_FileFormat_ELF
171     Записывает в result значение syms_elf_default_vbase_from_bin(&bin->elf_accel)
172     Выходит из ближайшего цикла или switch — break;
174   Ветка SYMS_FileFormat_MACH
177     Выходит из ближайшего цикла или switch — break;
179 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
180 Вызывает SYMS_ProfEnd()
181 Возвращает (result)
```

<a id="sym-1579340"></a>

## syms_entry_point_voff_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 186 · function

```
SYMS_API SYMS_U64 syms_entry_point_voff_from_bin(SYMS_BinAccel * bin)
```

AST · строки 186–208

```
187 Вызывает SYMS_ProfBegin("syms_entry_point_voff_from_bin")
188 Объявляет — SYMS_U64 result = 0;
189 Выбор ветви — switch (bin->format)
190   Ветка SYMS_FileFormat_PE
192     Записывает в result значение syms_pe_entry_point_voff_from_bin(&bin->pe_accel)
193     Выходит из ближайшего цикла или switch — break;
195   Ветка SYMS_FileFormat_ELF
197     Записывает в result значение syms_elf_entry_point_voff_from_bin(&bin->elf_accel)
198     Выходит из ближайшего цикла или switch — break;
200   Ветка SYMS_FileFormat_MACH
203     Выходит из ближайшего цикла или switch — break;
205 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
206 Вызывает SYMS_ProfEnd()
207 Возвращает (result)
```

<a id="sym-1579341"></a>

## syms_imports_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 212 · function

```
SYMS_API SYMS_ImportArray syms_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

AST · строки 212–234

```
213 Вызывает SYMS_ProfBegin("syms_imports_from_bin")
214 Объявляет — SYMS_ImportArray result = {0};
215 Выбор ветви — switch (bin->format)
216   Ветка SYMS_FileFormat_PE
218     Записывает в result значение syms_pe_imports_from_bin(arena, data, &bin->pe_accel)
219     Выходит из ближайшего цикла или switch — break;
221   Ветка SYMS_FileFormat_ELF
223     Записывает в result значение syms_elf_imports_from_bin(arena, data, &bin->elf_accel)
224     Выходит из ближайшего цикла или switch — break;
226   Ветка SYMS_FileFormat_MACH
228     Записывает в result значение syms_mach_imports_from_bin(arena, data, &bin->mach_accel)
229     Выходит из ближайшего цикла или switch — break;
231 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
232 Вызывает SYMS_ProfEnd()
233 Возвращает (result)
```

<a id="sym-1579342"></a>

## syms_exports_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 237 · function

```
SYMS_API SYMS_ExportArray syms_exports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

AST · строки 237–259

```
238 Вызывает SYMS_ProfBegin("syms_exports_from_bin")
239 Объявляет — SYMS_ExportArray result = {0};
240 Выбор ветви — switch (bin->format)
241   Ветка SYMS_FileFormat_PE
243     Записывает в result значение syms_pe_exports_from_bin(arena, data, &bin->pe_accel)
244     Выходит из ближайшего цикла или switch — break;
246   Ветка SYMS_FileFormat_ELF
248     Записывает в result значение syms_elf_exports_from_bin(arena, data, &bin->elf_accel)
249     Выходит из ближайшего цикла или switch — break;
251   Ветка SYMS_FileFormat_MACH
253     Записывает в result значение syms_mach_exports_from_bin(arena, data, &bin->mach_accel)
254     Выходит из ближайшего цикла или switch — break;
256 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
257 Вызывает SYMS_ProfEnd()
258 Возвращает (result)
```

<a id="sym-1579343"></a>

## syms_file_is_bin_list

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 266 · function

```
SYMS_API SYMS_B32 syms_file_is_bin_list(SYMS_FileAccel * file)
```

AST · строки 266–275

```
267 Объявляет — SYMS_B32 result = syms_false;
268 Выбор ветви — switch (file->format)
269   Ветка SYMS_FileFormat_MACH
271     Записывает в result значение syms_mach_file_is_bin_list((SYMS_MachFileAccel*)file)
272     Выходит из ближайшего цикла или switch — break;
274 Возвращает (result)
```

<a id="sym-1579344"></a>

## syms_bin_list_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 278 · function

```
SYMS_API SYMS_BinListAccel * syms_bin_list_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_FileAccel * file)
```

AST · строки 278–290

```
279 Вызывает SYMS_ProfBegin("syms_bin_list_from_file")
280 Объявляет — SYMS_BinListAccel *result = (SYMS_BinListAccel*)&syms_format_nil;
281 Выбор ветви — switch (file->format)
282   Ветка SYMS_FileFormat_MACH
284     Записывает в result значение (SYMS_BinListAccel*)syms_mach_bin_list_accel_from_file(arena, data, (SYMS_MachFileAccel*)file)
285     Выходит из ближайшего цикла или switch — break;
287 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
288 Вызывает SYMS_ProfEnd()
289 Возвращает (result)
```

<a id="sym-1579345"></a>

## syms_bin_info_array_from_bin_list

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 293 · function

```
SYMS_API SYMS_BinInfoArray syms_bin_info_array_from_bin_list(SYMS_Arena * arena,SYMS_BinListAccel * list)
```

AST · строки 293–305

```
294 Вызывает SYMS_ProfBegin("syms_bin_info_array_from_bin_list")
295 Объявляет — SYMS_BinInfoArray result;
295 Вызывает syms_memzero_struct(&result)
296 Выбор ветви — switch (list->format)
297   Ветка SYMS_FileFormat_MACH
299     Записывает в result значение syms_mach_bin_info_array_from_bin_list(arena, (SYMS_MachBinListAccel*)list)
300     Выходит из ближайшего цикла или switch — break;
302 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
303 Вызывает SYMS_ProfEnd()
304 Возвращает (result)
```

<a id="sym-1579346"></a>

## syms_bin_accel_from_bin_list_number

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 308 · function

```
SYMS_API SYMS_BinAccel * syms_bin_accel_from_bin_list_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinListAccel * list,SYMS_U64 n)
```

AST · строки 308–320

```
309 Вызывает SYMS_ProfBegin("syms_bin_accel_from_bin_list_number")
310 Объявляет — SYMS_BinAccel *result = (SYMS_BinAccel*)&syms_format_nil;
311 Выбор ветви — switch (list->format)
312   Ветка SYMS_FileFormat_MACH
314     Записывает в result значение (SYMS_BinAccel*)syms_mach_bin_accel_from_bin_list_number(arena, data, &list->mach_accel, n)
315     Выходит из ближайшего цикла или switch — break;
317 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
318 Вызывает SYMS_ProfEnd()
319 Возвращает (result)
```

<a id="sym-1579347"></a>

## syms_file_is_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 326 · function

```
SYMS_API SYMS_B32 syms_file_is_dbg(SYMS_FileAccel * accel)
```

AST · строки 326–338

```
327 Вызывает SYMS_ProfBegin("syms_file_is_dbg")
328 Объявляет — SYMS_B32 result = syms_false;
329 Выбор ветви — switch(accel->format)
330   Ветка SYMS_FileFormat_PDB
332     Записывает в result значение syms_true
333     Выходит из ближайшего цикла или switch — break;
335 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
336 Вызывает SYMS_ProfEnd()
337 Возвращает (result)
```

<a id="sym-1579348"></a>

## syms_dbg_accel_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 341 · function

```
SYMS_API SYMS_DbgAccel * syms_dbg_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_FileAccel * accel)
```

AST · строки 341–353

```
342 Вызывает SYMS_ProfBegin("syms_dbg_accel_from_file")
343 Объявляет — SYMS_DbgAccel *result = (SYMS_DbgAccel*)&syms_format_nil;
344 Выбор ветви — switch(accel->format)
345   Ветка SYMS_FileFormat_PDB
347     Записывает в result значение (SYMS_DbgAccel*)syms_pdb_dbg_accel_from_file(arena, data, &accel->pdb_accel)
348     Выходит из ближайшего цикла или switch — break;
350 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
351 Вызывает SYMS_ProfEnd()
352 Возвращает (result)
```

<a id="sym-1579349"></a>

## syms_bin_is_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 356 · function

```
SYMS_API SYMS_B32 syms_bin_is_dbg(SYMS_BinAccel * bin)
```

AST · строки 356–372

```
357 Вызывает SYMS_ProfBegin("syms_bin_is_dbg")
358 Объявляет — SYMS_B32 result = syms_false;
359 Выбор ветви — switch(bin->format)
360   Ветка SYMS_FileFormat_ELF
362     Записывает в result значение syms_dw_elf_bin_accel_is_dbg(&bin->elf_accel)
363     Выходит из ближайшего цикла или switch — break;
364   Ветка SYMS_FileFormat_MACH
366     Записывает в result значение syms_dw_mach_bin_accel_is_dbg(&bin->mach_accel)
367     Выходит из ближайшего цикла или switch — break;
369 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
370 Вызывает SYMS_ProfEnd()
371 Возвращает (result)
```

<a id="sym-1579350"></a>

## syms_dbg_accel_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 375 · function

```
SYMS_API SYMS_DbgAccel * syms_dbg_accel_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

AST · строки 375–392

```
376 Вызывает SYMS_ProfBegin("syms_dbg_accel_from_bin")
377 Объявляет — SYMS_DbgAccel *result = (SYMS_DbgAccel*)&syms_format_nil;
378 Выбор ветви — switch(bin->format)
379   Ветка SYMS_FileFormat_ELF
381     Записывает в result значение (SYMS_DbgAccel*)syms_dw_dbg_accel_from_elf_bin(arena, data, &bin->elf_accel)
382     Выходит из ближайшего цикла или switch — break;
384   Ветка SYMS_FileFormat_MACH
386     Записывает в result значение (SYMS_DbgAccel*)syms_dw_dbg_accel_from_mach_bin(arena, data, &bin->mach_accel)
387     Выходит из ближайшего цикла или switch — break;
389 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
390 Вызывает SYMS_ProfEnd()
391 Возвращает (result)
```

<a id="sym-1579351"></a>

## syms_arch_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 396 · function

```
SYMS_API SYMS_Arch syms_arch_from_dbg(SYMS_DbgAccel * dbg)
```

AST · строки 396–413

```
397 Вызывает SYMS_ProfBegin("syms_arch_from_dbg")
398 Объявляет — SYMS_Arch result = SYMS_Arch_Null;
399 Выбор ветви — switch (dbg->format)
400   Ветка SYMS_FileFormat_PDB
402     Записывает в result значение syms_pdb_arch_from_dbg(&dbg->pdb_accel)
403     Выходит из ближайшего цикла или switch — break;
405   Ветка SYMS_FileFormat_DWARF
407     Записывает в result значение ((SYMS_DwDbgAccel *)dbg)->arch
408     Выходит из ближайшего цикла или switch — break;
410 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
411 Вызывает SYMS_ProfEnd()
412 Возвращает (result)
```

<a id="sym-1579352"></a>

## syms_ext_file_list_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 417 · function

```
SYMS_API SYMS_ExtFileList syms_ext_file_list_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

AST · строки 417–434

```
418 Вызывает SYMS_ProfBegin("syms_ext_file_list_from_dbg")
419 Объявляет — SYMS_ExtFileList result = {0};
420 Выбор ветви — switch (dbg->format)
421   Ветка SYMS_FileFormat_PDB
424     Выходит из ближайшего цикла или switch — break;
426   Ветка SYMS_FileFormat_DWARF
428     Записывает в result значение syms_dw_ext_file_list_from_dbg(arena, data, &dbg->dw_accel)
429     Выходит из ближайшего цикла или switch — break;
431 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
432 Вызывает SYMS_ProfEnd()
433 Возвращает (result)
```

<a id="sym-1579353"></a>

## syms_ext_match_key_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 438 · function

```
SYMS_API SYMS_ExtMatchKey syms_ext_match_key_from_dbg(SYMS_String8 data,SYMS_DbgAccel * dbg)
```

AST · строки 438–455

```
439 Вызывает SYMS_ProfBegin("syms_ext_match_key_from_dbg")
440 Объявляет — SYMS_ExtMatchKey result = {0};
441 Выбор ветви — switch (dbg->format)
442   Ветка SYMS_FileFormat_PDB
444     Записывает в result значение syms_pdb_ext_match_key_from_dbg(data, &dbg->pdb_accel)
445     Выходит из ближайшего цикла или switch — break;
447   Ветка SYMS_FileFormat_DWARF
449     Записывает в result значение syms_dw_ext_match_key_from_dbg(data, &dbg->dw_accel)
450     Выходит из ближайшего цикла или switch — break;
452 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
453 Вызывает SYMS_ProfEnd()
454 Возвращает (result)
```

<a id="sym-1579354"></a>

## syms_sec_info_array_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 459 · function

```
SYMS_API SYMS_SecInfoArray syms_sec_info_array_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

AST · строки 459–476

```
460 Вызывает SYMS_ProfBegin("syms_sec_info_array_from_bin")
461 Объявляет — SYMS_SecInfoArray result = {0};
462 Выбор ветви — switch (dbg->format)
463   Ветка SYMS_FileFormat_PDB
465     Записывает в result значение syms_pdb_sec_info_array_from_dbg(arena, data, &dbg->pdb_accel)
466     Выходит из ближайшего цикла или switch — break;
468   Ветка SYMS_FileFormat_DWARF
470     Записывает в result значение syms_dw_sec_info_array_from_dbg(arena, data, &dbg->dw_accel)
471     Выходит из ближайшего цикла или switch — break;
473 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
474 Вызывает SYMS_ProfEnd()
475 Возвращает (result)
```

<a id="sym-1579355"></a>

## syms_default_vbase_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 480 · function

```
SYMS_API SYMS_U64 syms_default_vbase_from_dbg(SYMS_DbgAccel * dbg)
```

AST · строки 480–497

```
481 Вызывает SYMS_ProfBegin("syms_sec_info_array_from_bin")
482 Объявляет — SYMS_U64 result = 0;
483 Выбор ветви — switch (dbg->format)
484   Ветка SYMS_FileFormat_PDB
487     Выходит из ближайшего цикла или switch — break;
489   Ветка SYMS_FileFormat_DWARF
491     Записывает в result значение syms_dw_default_vbase_from_dbg(&dbg->dw_accel)
492     Выходит из ближайшего цикла или switch — break;
494 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
495 Вызывает SYMS_ProfEnd()
496 Возвращает (result)
```

<a id="sym-1579356"></a>

## syms_unit_set_accel_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 502 · function

```
SYMS_API SYMS_UnitSetAccel * syms_unit_set_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * accel)
```

AST · строки 502–519

```
503 Вызывает SYMS_ProfBegin("syms_unit_set_accel_from_dbg")
504 Объявляет — SYMS_UnitSetAccel *result = (SYMS_UnitSetAccel*)&syms_format_nil;
505 Выбор ветви — switch (accel->format)
506   Ветка SYMS_FileFormat_PDB
508     Записывает в result значение (SYMS_UnitSetAccel*)syms_pdb_unit_set_accel_from_dbg(arena, data, &accel->pdb_accel)
509     Выходит из ближайшего цикла или switch — break;
511   Ветка SYMS_FileFormat_DWARF
513     Записывает в result значение (SYMS_UnitSetAccel*)syms_dw_unit_set_accel_from_dbg(arena, data, &accel->dw_accel)
514     Выходит из ближайшего цикла или switch — break;
516 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
517 Вызывает SYMS_ProfEnd()
518 Возвращает (result)
```

<a id="sym-1579357"></a>

## syms_unit_count_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 522 · function

```
SYMS_API SYMS_U64 syms_unit_count_from_set(SYMS_UnitSetAccel * accel)
```

AST · строки 522–539

```
523 Вызывает SYMS_ProfBegin("syms_unit_count_from_set")
524 Объявляет — SYMS_U64 result = 0;
525 Выбор ветви — switch (accel->format)
526   Ветка SYMS_FileFormat_PDB
528     Записывает в result значение syms_pdb_unit_count_from_set(&accel->pdb_accel)
529     Выходит из ближайшего цикла или switch — break;
531   Ветка SYMS_FileFormat_DWARF
533     Записывает в result значение syms_dw_unit_count_from_set(&accel->dw_accel)
534     Выходит из ближайшего цикла или switch — break;
536 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
537 Вызывает SYMS_ProfEnd()
538 Возвращает (result)
```

<a id="sym-1579358"></a>

## syms_unit_info_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 542 · function

```
SYMS_API SYMS_UnitInfo syms_unit_info_from_uid(SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 542–559

```
543 Вызывает SYMS_ProfBegin("syms_unit_info_from_uid")
544 Объявляет — SYMS_UnitInfo result = {0};
545 Выбор ветви — switch (unit_set->format)
546   Ветка SYMS_FileFormat_PDB
548     Записывает в result значение syms_pdb_unit_info_from_uid(&unit_set->pdb_accel, uid)
549     Выходит из ближайшего цикла или switch — break;
551   Ветка SYMS_FileFormat_DWARF
553     Записывает в result значение syms_dw_unit_info_from_uid(&unit_set->dw_accel, uid)
554     Выходит из ближайшего цикла или switch — break;
556 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
557 Вызывает SYMS_ProfEnd()
558 Возвращает (result)
```

<a id="sym-1579359"></a>

## syms_unit_names_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 562 · function

```
SYMS_API SYMS_UnitNames syms_unit_names_from_uid(SYMS_Arena * arena,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 562–579

```
563 Вызывает SYMS_ProfBegin("syms_unit_names_from_uid")
564 Объявляет — SYMS_UnitNames result = {0};
565 Выбор ветви — switch (unit_set->format)
566   Ветка SYMS_FileFormat_PDB
568     Записывает в result значение syms_pdb_unit_names_from_uid(arena, &unit_set->pdb_accel, uid)
569     Выходит из ближайшего цикла или switch — break;
571   Ветка SYMS_FileFormat_DWARF
573     Записывает в result значение syms_dw_unit_names_from_uid(arena, &unit_set->dw_accel, uid)
574     Выходит из ближайшего цикла или switch — break;
576 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
577 Вызывает SYMS_ProfEnd()
578 Возвращает (result)
```

<a id="sym-1579360"></a>

## syms_unit_ranges_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 582 · function

```
SYMS_API SYMS_UnitRangeArray syms_unit_ranges_from_set(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set)
```

AST · строки 582–601

```
583 Вызывает SYMS_ProfBegin("syms_unit_ranges_from_set")
584 Объявляет — SYMS_UnitRangeArray result = {0};
585 Выбор ветви — switch (unit_set->format)
586   Ветка SYMS_FileFormat_PDB
588     Записывает в result значение syms_pdb_unit_ranges_from_set(arena, data, &dbg->pdb_accel, &unit_set->pdb_accel)
589     Выходит из ближайшего цикла или switch — break;
591   Ветка SYMS_FileFormat_DWARF
593     Записывает в result значение syms_dw_unit_ranges_from_set(arena, data, &dbg->dw_accel, &unit_set->dw_accel)
594     Выходит из ближайшего цикла или switch — break;
596 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
597 Вызывает SYMS_ASSERT_PARANOID(syms_unit_ranges_low_level_invariants(&result))
598 Вызывает SYMS_ASSERT_PARANOID(syms_unit_ranges_high_level_invariants(&result, unit_set))
599 Вызывает SYMS_ProfEnd()
600 Возвращает (result)
```

<a id="sym-1579361"></a>

## syms_uid_collated_types_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 604 · function

```
SYMS_API SYMS_UnitID syms_uid_collated_types_from_set(SYMS_UnitSetAccel * unit_set)
```

AST · строки 604–620

```
605 Вызывает SYMS_ProfBegin("syms_uid_collated_types_from_set")
606 Объявляет — SYMS_UnitID result = 0;
607 Выбор ветви — switch (unit_set->format)
608   Ветка SYMS_FileFormat_PDB
610     Записывает в result значение SYMS_PdbPseudoUnit_TPI
611     Выходит из ближайшего цикла или switch — break;
612   Ветка SYMS_FileFormat_DWARF
614     Записывает в result значение 0
615     Выходит из ближайшего цикла или switch — break;
617 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
618 Вызывает SYMS_ProfEnd()
619 Возвращает (result)
```

<a id="sym-1579362"></a>

## syms_uid_collated_public_symbols_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 623 · function

```
SYMS_API SYMS_UnitID syms_uid_collated_public_symbols_from_set(SYMS_UnitSetAccel * unit_set)
```

AST · строки 623–639

```
624 Вызывает SYMS_ProfBegin("syms_uid_collated_public_symbols_from_set")
625 Объявляет — SYMS_UnitID result = 0;
626 Выбор ветви — switch (unit_set->format)
627   Ветка SYMS_FileFormat_PDB
629     Записывает в result значение SYMS_PdbPseudoUnit_SYM
630     Выходит из ближайшего цикла или switch — break;
631   Ветка SYMS_FileFormat_DWARF
633     Записывает в result значение 0
634     Выходит из ближайшего цикла или switch — break;
636 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
637 Вызывает SYMS_ProfEnd()
638 Возвращает (result)
```

<a id="sym-1579363"></a>

## syms_unit_accel_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 643 · function

```
SYMS_API SYMS_UnitAccel * syms_unit_accel_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 643–666

```
645 Вызывает SYMS_ProfBegin("syms_unit_accel_from_uid")
646 Объявляет — SYMS_UnitAccel *result = (SYMS_UnitAccel*)&syms_format_nil;
647 Если (unit_set->format == dbg->format)
648   Выбор ветви — switch (unit_set->format)
649     Ветка SYMS_FileFormat_PDB
651       Записывает в result значение (SYMS_UnitAccel*)syms_pdb_unit_accel_from_uid(arena, data, &dbg->pdb_accel, &unit_set->pdb_accel, uid)
654       Выходит из ближайшего цикла или switch — break;
656     Ветка SYMS_FileFormat_DWARF
658       Записывает в result значение (SYMS_UnitAccel*)syms_dw_unit_accel_from_uid(arena, data, &dbg->dw_accel, &unit_set->dw_accel, uid)
660       Выходит из ближайшего цикла или switch — break;
663 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
664 Вызывает SYMS_ProfEnd()
665 Возвращает (result)
```

<a id="sym-1579364"></a>

## syms_uid_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 669 · function

```
SYMS_API SYMS_UnitID syms_uid_from_unit(SYMS_UnitAccel * unit)
```

AST · строки 669–686

```
670 Вызывает SYMS_ProfBegin("syms_uid_from_unit")
671 Объявляет — SYMS_UnitID result = 0;
672 Выбор ветви — switch (unit->format)
673   Ветка SYMS_FileFormat_PDB
675     Записывает в result значение syms_cv_uid_from_accel(&unit->cv_accel)
676     Выходит из ближайшего цикла или switch — break;
678   Ветка SYMS_FileFormat_DWARF
680     Записывает в result значение syms_dw_uid_from_accel(&unit->dw_accel)
681     Выходит из ближайшего цикла или switch — break;
683 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
684 Вызывает SYMS_ProfEnd()
685 Возвращает (result)
```

<a id="sym-1579365"></a>

## syms_proc_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 689 · function

```
SYMS_API SYMS_SymbolIDArray syms_proc_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

AST · строки 689–706

```
690 Вызывает SYMS_ProfBegin("syms_proc_sid_array_from_unit")
691 Объявляет — SYMS_SymbolIDArray result = {0};
692 Выбор ветви — switch (unit->format)
693   Ветка SYMS_FileFormat_PDB
695     Записывает в result значение syms_cv_proc_sid_array_from_unit(arena, &unit->cv_accel)
696     Выходит из ближайшего цикла или switch — break;
698   Ветка SYMS_FileFormat_DWARF
700     Записывает в result значение syms_dw_proc_sid_array_from_unit(arena, &unit->dw_accel)
701     Выходит из ближайшего цикла или switch — break;
703 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
704 Вызывает SYMS_ProfEnd()
705 Возвращает (result)
```

<a id="sym-1579366"></a>

## syms_var_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 709 · function

```
SYMS_API SYMS_SymbolIDArray syms_var_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

AST · строки 709–726

```
710 Вызывает SYMS_ProfBegin("syms_var_sid_array_from_unit")
711 Объявляет — SYMS_SymbolIDArray result = {0};
712 Выбор ветви — switch (unit->format)
713   Ветка SYMS_FileFormat_PDB
715     Записывает в result значение syms_cv_var_sid_array_from_unit(arena, &unit->cv_accel)
716     Выходит из ближайшего цикла или switch — break;
718   Ветка SYMS_FileFormat_DWARF
720     Записывает в result значение syms_dw_var_sid_array_from_unit(arena, &unit->dw_accel)
721     Выходит из ближайшего цикла или switch — break;
723 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
724 Вызывает SYMS_ProfEnd()
725 Возвращает (result)
```

<a id="sym-1579367"></a>

## syms_type_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 729 · function

```
SYMS_API SYMS_SymbolIDArray syms_type_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

AST · строки 729–746

```
730 Вызывает SYMS_ProfBegin("syms_type_sid_array_from_unit")
731 Объявляет — SYMS_SymbolIDArray result = {0};
732 Выбор ветви — switch (unit->format)
733   Ветка SYMS_FileFormat_PDB
735     Записывает в result значение syms_cv_type_sid_array_from_unit(arena, &unit->cv_accel)
736     Выходит из ближайшего цикла или switch — break;
738   Ветка SYMS_FileFormat_DWARF
740     Записывает в result значение syms_dw_type_sid_array_from_unit(arena, &unit->dw_accel)
741     Выходит из ближайшего цикла или switch — break;
743 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
744 Вызывает SYMS_ProfEnd()
745 Возвращает (result)
```

<a id="sym-1579368"></a>

## syms_symbol_kind_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 749 · function

```
SYMS_API SYMS_SymbolKind syms_symbol_kind_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 749–768

```
750 Вызывает SYMS_ProfBegin("syms_symbol_kind_from_sid")
751 Объявляет — SYMS_SymbolKind result = SYMS_SymbolKind_Null;
752 Если (unit->format == dbg->format)
753   Выбор ветви — switch (unit->format)
754     Ветка SYMS_FileFormat_PDB
756       Записывает в result значение syms_pdb_symbol_kind_from_sid(data, &dbg->pdb_accel, &unit->cv_accel, sid)
757       Выходит из ближайшего цикла или switch — break;
759     Ветка SYMS_FileFormat_DWARF
761       Записывает в result значение syms_dw_symbol_kind_from_sid(data, &dbg->dw_accel, &unit->dw_accel, sid)
762       Выходит из ближайшего цикла или switch — break;
765 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
766 Вызывает SYMS_ProfEnd()
767 Возвращает (result)
```

<a id="sym-1579369"></a>

## syms_symbol_name_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 771 · function

```
SYMS_API SYMS_String8 syms_symbol_name_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 771–791

```
773 Вызывает SYMS_ProfBegin("syms_symbol_kind_from_sid")
774 Объявляет — SYMS_String8 result = {0};
775 Если (unit->format == dbg->format)
776   Выбор ветви — switch (unit->format)
777     Ветка SYMS_FileFormat_PDB
779       Записывает в result значение syms_cv_symbol_name_from_sid(arena, &unit->cv_accel, sid)
780       Выходит из ближайшего цикла или switch — break;
782     Ветка SYMS_FileFormat_DWARF
784       Записывает в result значение syms_dw_symbol_name_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
785       Выходит из ближайшего цикла или switch — break;
788 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
789 Вызывает SYMS_ProfEnd()
790 Возвращает (result)
```

<a id="sym-1579370"></a>

## syms_type_info_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 794 · function

```
SYMS_API SYMS_TypeInfo syms_type_info_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 794–813

```
795 Вызывает SYMS_ProfBegin("syms_type_info_from_sid")
796 Объявляет — SYMS_TypeInfo result = {SYMS_TypeKind_Null};
797 Если (unit->format == dbg->format)
798   Выбор ветви — switch (unit->format)
799     Ветка SYMS_FileFormat_PDB
801       Записывает в result значение syms_pdb_type_info_from_sid(data, &dbg->pdb_accel, &unit->cv_accel, id)
802       Выходит из ближайшего цикла или switch — break;
804     Ветка SYMS_FileFormat_DWARF
806       Записывает в result значение syms_dw_type_info_from_sid(data, &dbg->dw_accel, &unit->dw_accel, id)
807       Выходит из ближайшего цикла или switch — break;
810 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
811 Вызывает SYMS_ProfEnd()
812 Возвращает (result)
```

<a id="sym-1579371"></a>

## syms_const_info_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 816 · function

```
SYMS_API SYMS_ConstInfo syms_const_info_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 816–835

```
817 Вызывает SYMS_ProfBegin("syms_const_info_from_sid")
818 Объявляет — SYMS_ConstInfo result = {SYMS_TypeKind_Null};
819 Если (unit->format == dbg->format)
820   Выбор ветви — switch (unit->format)
821     Ветка SYMS_FileFormat_PDB
823       Записывает в result значение syms_pdb_const_info_from_id(data, &dbg->pdb_accel, &unit->cv_accel, id)
824       Выходит из ближайшего цикла или switch — break;
826     Ветка SYMS_FileFormat_DWARF
828       Записывает в result значение syms_dw_const_info_from_sid(data, &dbg->dw_accel, &unit->dw_accel, id)
829       Выходит из ближайшего цикла или switch — break;
832 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
833 Вызывает SYMS_ProfEnd()
834 Возвращает (result)
```

<a id="sym-1579372"></a>

## syms_type_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 840 · function

```
SYMS_API SYMS_USID syms_type_from_var_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 840–859

```
841 Вызывает SYMS_ProfBegin("syms_type_from_var_sid")
842 Объявляет — SYMS_USID result = {0};
843 Если (unit->format == dbg->format)
844   Выбор ветви — switch (unit->format)
845     Ветка SYMS_FileFormat_PDB
847       Записывает в result значение syms_pdb_type_from_var_id(data, &dbg->pdb_accel, &unit->cv_accel, id)
848       Выходит из ближайшего цикла или switch — break;
850     Ветка SYMS_FileFormat_DWARF
852       Записывает в result значение syms_dw_type_from_var_sid(data, &dbg->dw_accel, &unit->dw_accel, id)
853       Выходит из ближайшего цикла или switch — break;
856 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
857 Вызывает SYMS_ProfEnd()
858 Возвращает (result)
```

<a id="sym-1579373"></a>

## syms_voff_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 862 · function

```
SYMS_API SYMS_U64 syms_voff_from_var_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 862–881

```
863 Вызывает SYMS_ProfBegin("syms_voff_from_var_sid")
864 Объявляет — SYMS_U64 result = 0;
865 Если (unit->format == dbg->format)
866   Выбор ветви — switch (unit->format)
867     Ветка SYMS_FileFormat_PDB
869       Записывает в result значение syms_pdb_voff_from_var_sid(data, &dbg->pdb_accel, &unit->cv_accel, id)
870       Выходит из ближайшего цикла или switch — break;
872     Ветка SYMS_FileFormat_DWARF
874       Записывает в result значение syms_dw_voff_from_var_sid(data, &dbg->dw_accel, &unit->dw_accel, id)
875       Выходит из ближайшего цикла или switch — break;
878 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
879 Вызывает SYMS_ProfEnd()
880 Возвращает (result)
```

<a id="sym-1579374"></a>

## syms_location_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 884 · function

```
SYMS_API SYMS_Location syms_location_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 884–904

```
886 Вызывает SYMS_ProfBegin("syms_location_from_var_sid")
887 Объявляет — SYMS_Location result = {0};
888 Если (unit->format == dbg->format)
889   Выбор ветви — switch (unit->format)
890     Ветка SYMS_FileFormat_PDB
892       Записывает в result значение syms_pdb_location_from_var_sid(arena, data, &dbg->pdb_accel, &unit->cv_accel, sid)
893       Выходит из ближайшего цикла или switch — break;
895     Ветка SYMS_FileFormat_DWARF
897       Записывает в result значение syms_dw_location_from_var_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
898       Выходит из ближайшего цикла или switch — break;
901 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
902 Вызывает SYMS_ProfEnd()
903 Возвращает (result)
```

<a id="sym-1579375"></a>

## syms_location_ranges_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 907 · function

```
SYMS_API SYMS_LocRangeArray syms_location_ranges_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 907–928

```
909 Вызывает SYMS_ProfBegin("syms_location_ranges_from_var_sid")
910 Объявляет — SYMS_LocRangeArray result = {0};
911 Если (unit->format == dbg->format)
912   Выбор ветви — switch (unit->format)
913     Ветка SYMS_FileFormat_PDB
915       Записывает в result значение syms_pdb_location_ranges_from_var_sid(arena, data, &dbg->pdb_accel, &unit->cv_accel, sid)
917       Выходит из ближайшего цикла или switch — break;
919     Ветка SYMS_FileFormat_DWARF
921       Записывает в result значение syms_dw_location_ranges_from_var_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
922       Выходит из ближайшего цикла или switch — break;
925 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
926 Вызывает SYMS_ProfEnd()
927 Возвращает (result)
```

<a id="sym-1579376"></a>

## syms_location_from_id

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 931 · function

```
SYMS_API SYMS_Location syms_location_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_LocID loc_id)
```

AST · строки 931–951

```
933 Вызывает SYMS_ProfBegin("syms_location_from_id")
934 Объявляет — SYMS_Location result = {0};
935 Если (unit->format == dbg->format)
936   Выбор ветви — switch (unit->format)
937     Ветка SYMS_FileFormat_PDB
939       Записывает в result значение syms_pdb_location_from_id(arena, data, &dbg->pdb_accel, &unit->cv_accel, loc_id)
940       Выходит из ближайшего цикла или switch — break;
942     Ветка SYMS_FileFormat_DWARF
944       Записывает в result значение syms_dw_location_from_id(arena, data, &dbg->dw_accel, &unit->dw_accel, loc_id)
945       Выходит из ближайшего цикла или switch — break;
948 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
949 Вызывает SYMS_ProfEnd()
950 Возвращает (result)
```

<a id="sym-1579377"></a>

## syms_mems_accel_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 957 · function

```
SYMS_API SYMS_MemsAccel * syms_mems_accel_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 957–977

```
959 Вызывает SYMS_ProfBegin("syms_mems_accel_from_sid")
960 Объявляет — SYMS_MemsAccel *result = (SYMS_MemsAccel *)&syms_format_nil;
961 Если (dbg->format == unit->format)
962   Выбор ветви — switch (unit->format)
963     Ветка SYMS_FileFormat_PDB
965       Записывает в result значение (SYMS_MemsAccel*)syms_pdb_mems_accel_from_sid(arena, data, &dbg->pdb_accel, &unit->cv_accel, id)
966       Выходит из ближайшего цикла или switch — break;
968     Ветка SYMS_FileFormat_DWARF
970       Записывает в result значение (SYMS_MemsAccel *)syms_dw_mems_accel_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, id)
971       Выходит из ближайшего цикла или switch — break;
974 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
975 Вызывает SYMS_ProfEnd()
976 Возвращает (result)
```

<a id="sym-1579378"></a>

## syms_mem_count_from_mems

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 980 · function

```
SYMS_API SYMS_U64 syms_mem_count_from_mems(SYMS_MemsAccel * mems)
```

AST · строки 980–997

```
981 Вызывает SYMS_ProfBegin("syms_mem_count_from_mems")
982 Объявляет — SYMS_U64 result = 0;
983 Выбор ветви — switch (mems->format)
984   Ветка SYMS_FileFormat_PDB
986     Записывает в result значение syms_pdb_mem_count_from_mems(&mems->cv_accel)
987     Выходит из ближайшего цикла или switch — break;
989   Ветка SYMS_FileFormat_DWARF
991     Записывает в result значение syms_dw_mem_count_from_mems(&mems->dw_accel)
992     Выходит из ближайшего цикла или switch — break;
994 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
995 Вызывает SYMS_ProfEnd()
996 Возвращает (result)
```

<a id="sym-1579379"></a>

## syms_mem_info_from_number

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1000 · function

```
SYMS_API SYMS_MemInfo syms_mem_info_from_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

AST · строки 1000–1020

```
1002 Вызывает SYMS_ProfBegin("syms_mem_info_from_number")
1003 Объявляет — SYMS_MemInfo result = {SYMS_MemKind_Null};
1004 Если (dbg->format == unit->format && unit->format == mems->format)
1005   Выбор ветви — switch (mems->format)
1006     Ветка SYMS_FileFormat_PDB
1008       Записывает в result значение syms_pdb_mem_info_from_number(arena, data, &dbg->pdb_accel, &unit->cv_accel, &mems->cv_accel, n)
1009       Выходит из ближайшего цикла или switch — break;
1011     Ветка SYMS_FileFormat_DWARF
1013       Записывает в result значение syms_dw_mem_info_from_number(arena, data, &dbg->dw_accel, &unit->dw_accel, &mems->dw_accel, n)
1014       Выходит из ближайшего цикла или switch — break;
1017 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1018 Вызывает SYMS_ProfEnd()
1019 Возвращает (result)
```

<a id="sym-1579380"></a>

## syms_type_from_mem_number

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1023 · function

```
SYMS_API SYMS_USID syms_type_from_mem_number(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

AST · строки 1023–1043

```
1025 Вызывает SYMS_ProfBegin("syms_type_from_mem_number")
1026 Объявляет — SYMS_USID result = {0};
1027 Если (dbg->format == unit->format && unit->format == mems->format)
1028   Выбор ветви — switch (mems->format)
1029     Ветка SYMS_FileFormat_PDB
1031       Записывает в result значение syms_pdb_type_from_mem_number(data, &dbg->pdb_accel, &unit->cv_accel, &mems->cv_accel, n)
1032       Выходит из ближайшего цикла или switch — break;
1034     Ветка SYMS_FileFormat_DWARF
1036       Записывает в result значение syms_dw_type_from_mem_number(data, &dbg->dw_accel, &unit->dw_accel, &mems->dw_accel, n)
1037       Выходит из ближайшего цикла или switch — break;
1040 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1041 Вызывает SYMS_ProfEnd()
1042 Возвращает (result)
```

<a id="sym-1579381"></a>

## syms_sig_info_from_mem_number

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1046 · function

```
SYMS_API SYMS_SigInfo syms_sig_info_from_mem_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

AST · строки 1046–1067

```
1048 Вызывает SYMS_ProfBegin("syms_sig_info_from_mem_number")
1049 Объявляет — SYMS_SigInfo result = {0};
1050 Если (dbg->format == unit->format && unit->format == mems->format)
1051   Выбор ветви — switch (mems->format)
1052     Ветка SYMS_FileFormat_PDB
1054       Записывает в result значение syms_pdb_sig_info_from_mem_number(arena, data, &dbg->pdb_accel, &unit->cv_accel, &mems->cv_accel, n)
1056       Выходит из ближайшего цикла или switch — break;
1058     Ветка SYMS_FileFormat_DWARF
1060       Записывает в result значение syms_dw_sig_info_from_mem_number(arena, data, &dbg->dw_accel, &unit->dw_accel, &mems->dw_accel, n)
1061       Выходит из ближайшего цикла или switch — break;
1064 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1065 Вызывает SYMS_ProfEnd()
1066 Возвращает (result)
```

<a id="sym-1579382"></a>

## syms_symbol_from_mem_number

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1070 · function

```
SYMS_API SYMS_USID syms_symbol_from_mem_number(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

AST · строки 1070–1090

```
1072 Вызывает SYMS_ProfBegin("syms_symbol_from_mem_number")
1073 Объявляет — SYMS_USID result = {0};
1074 Если (dbg->format == unit->format && unit->format == mems->format)
1075   Выбор ветви — switch (mems->format)
1076     Ветка SYMS_FileFormat_PDB
1079       Выходит из ближайшего цикла или switch — break;
1081     Ветка SYMS_FileFormat_DWARF
1083       Записывает в result значение syms_dw_symbol_from_mem_number(data, &dbg->dw_accel, &unit->dw_accel, &mems->dw_accel, n)
1084       Выходит из ближайшего цикла или switch — break;
1087 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1088 Вызывает SYMS_ProfEnd()
1089 Возвращает (result)
```

<a id="sym-1579383"></a>

## syms_containing_type_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1093 · function

```
SYMS_API SYMS_USID syms_containing_type_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1093–1112

```
1094 Вызывает SYMS_ProfBegin("syms_containing_type_from_sid")
1095 Объявляет — SYMS_USID result = {0};
1096 Если (dbg->format == unit->format)
1097   Выбор ветви — switch(unit->format)
1098     Ветка SYMS_FileFormat_PDB
1101       Выходит из ближайшего цикла или switch — break;
1103     Ветка SYMS_FileFormat_DWARF
1105       Записывает в result значение syms_dw_containing_type_from_sid(data, &dbg->dw_accel, &unit->dw_accel, sid)
1106       Выходит из ближайшего цикла или switch — break;
1109 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1110 Вызывает SYMS_ProfEnd()
1111 Возвращает (result)
```

<a id="sym-1579384"></a>

## syms_linkage_name_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1115 · function

```
SYMS_API SYMS_String8 syms_linkage_name_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1115–1134

```
1116 Вызывает SYMS_ProfBegin("syms_linkage_name_from_sid")
1117 Объявляет — SYMS_String8 result = {0};
1118 Если (dbg->format == unit->format)
1119   Выбор ветви — switch(unit->format)
1120     Ветка SYMS_FileFormat_PDB
1123       Выходит из ближайшего цикла или switch — break;
1125     Ветка SYMS_FileFormat_DWARF
1127       Записывает в result значение syms_dw_linkage_name_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
1128       Выходит из ближайшего цикла или switch — break;
1131 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1132 Вызывает SYMS_ProfEnd()
1133 Возвращает result
```

<a id="sym-1579385"></a>

## syms_enum_member_array_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1137 · function

```
SYMS_API SYMS_EnumMemberArray syms_enum_member_array_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1137–1157

```
1139 Вызывает SYMS_ProfBegin("syms_enum_member_array_from_sid")
1140 Объявляет — SYMS_EnumMemberArray result = {0};
1141 Если (dbg->format == unit->format)
1142   Выбор ветви — switch (unit->format)
1143     Ветка SYMS_FileFormat_PDB
1145       Записывает в result значение syms_pdb_enum_member_array_from_sid(arena, data, &dbg->pdb_accel, &unit->cv_accel, sid)
1146       Выходит из ближайшего цикла или switch — break;
1148     Ветка SYMS_FileFormat_DWARF
1150       Записывает в result значение syms_dw_enum_member_array_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
1151       Выходит из ближайшего цикла или switch — break;
1154 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1155 Вызывает SYMS_ProfEnd()
1156 Возвращает (result)
```

<a id="sym-1579386"></a>

## syms_sig_handle_from_proc_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1162 · function

```
SYMS_API SYMS_UnitIDAndSig syms_sig_handle_from_proc_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1162–1181

```
1163 Вызывает SYMS_ProfBegin("syms_sig_handle_from_proc_sid")
1164 Объявляет — SYMS_UnitIDAndSig result = {0};
1165 Если (unit->format == dbg->format)
1166   Выбор ветви — switch (unit->format)
1167     Ветка SYMS_FileFormat_PDB
1169       Записывает в result значение syms_pdb_proc_sig_handle_from_id(data, &dbg->pdb_accel, &unit->cv_accel, sid)
1170       Выходит из ближайшего цикла или switch — break;
1172     Ветка SYMS_FileFormat_DWARF
1174       Записывает в result значение syms_dw_proc_sig_handle_from_sid(data, &dbg->dw_accel, &unit->dw_accel, sid)
1175       Выходит из ближайшего цикла или switch — break;
1178 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1179 Вызывает SYMS_ProfEnd()
1180 Возвращает (result)
```

<a id="sym-1579387"></a>

## syms_sig_info_from_handle

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1184 · function

```
SYMS_API SYMS_SigInfo syms_sig_info_from_handle(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SigHandle handle)
```

AST · строки 1184–1204

```
1186 Вызывает SYMS_ProfBegin("syms_sig_info_from_handle")
1187 Объявляет — SYMS_SigInfo result = {0};
1188 Если (unit->format == dbg->format)
1189   Выбор ветви — switch (unit->format)
1190     Ветка SYMS_FileFormat_PDB
1192       Записывает в result значение syms_pdb_sig_info_from_handle(arena, data, &dbg->pdb_accel, &unit->cv_accel, handle)
1193       Выходит из ближайшего цикла или switch — break;
1195     Ветка SYMS_FileFormat_DWARF
1197       Записывает в result значение syms_dw_sig_info_from_handle(arena, data, &dbg->dw_accel, &unit->dw_accel, handle)
1198       Выходит из ближайшего цикла или switch — break;
1201 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1202 Вызывает SYMS_ProfEnd()
1203 Возвращает (result)
```

<a id="sym-1579388"></a>

## syms_scope_vranges_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1207 · function

```
SYMS_API SYMS_U64RangeArray syms_scope_vranges_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID id)
```

AST · строки 1207–1227

```
1209 Вызывает SYMS_ProfBegin("syms_scope_vranges_from_sid")
1210 Объявляет — SYMS_U64RangeArray result = {0};
1211 Если (unit->format == dbg->format)
1212   Выбор ветви — switch (unit->format)
1213     Ветка SYMS_FileFormat_PDB
1215       Записывает в result значение syms_pdb_scope_vranges_from_sid(arena, data, &dbg->pdb_accel, &unit->cv_accel, id)
1216       Выходит из ближайшего цикла или switch — break;
1218     Ветка SYMS_FileFormat_DWARF
1220       Записывает в result значение syms_dw_scope_vranges_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, id)
1221       Выходит из ближайшего цикла или switch — break;
1224 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1225 Вызывает SYMS_ProfEnd()
1226 Возвращает (result)
```

<a id="sym-1579389"></a>

## syms_scope_children_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1230 · function

```
SYMS_API SYMS_SymbolIDArray syms_scope_children_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1230–1250

```
1232 Вызывает SYMS_ProfBegin("syms_scope_children_from_sid")
1233 Объявляет — SYMS_SymbolIDArray result = {0};
1234 Если (unit->format == dbg->format)
1235   Выбор ветви — switch (unit->format)
1236     Ветка SYMS_FileFormat_PDB
1238       Записывает в result значение syms_pdb_scope_children_from_sid(arena, data, &dbg->pdb_accel, &unit->cv_accel, sid)
1239       Выходит из ближайшего цикла или switch — break;
1241     Ветка SYMS_FileFormat_DWARF
1243       Записывает в result значение syms_dw_scope_children_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
1244       Выходит из ближайшего цикла или switch — break;
1247 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1248 Вызывает SYMS_ProfEnd()
1249 Возвращает (result)
```

<a id="sym-1579390"></a>

## syms_location_from_proc_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1253 · function

```
SYMS_API SYMS_Location syms_location_from_proc_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid,SYMS_ProcLoc proc_loc)
```

AST · строки 1253–1273

```
1255 Вызывает SYMS_ProfBegin("syms_location_from_proc_sid")
1256 Объявляет — SYMS_Location result = {0};
1257 Если (unit->format == dbg->format)
1258   Выбор ветви — switch (unit->format)
1259     Ветка SYMS_FileFormat_PDB
1262       Выходит из ближайшего цикла или switch — break;
1264     Ветка SYMS_FileFormat_DWARF
1266       Записывает в result значение syms_dw_location_from_proc_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid, proc_loc)
1267       Выходит из ближайшего цикла или switch — break;
1270 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1271 Вызывает SYMS_ProfEnd()
1272 Возвращает (result)
```

<a id="sym-1579391"></a>

## syms_location_ranges_from_proc_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1276 · function

```
SYMS_API SYMS_LocRangeArray syms_location_ranges_from_proc_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid,SYMS_ProcLoc proc_loc)
```

AST · строки 1276–1296

```
1278 Вызывает SYMS_ProfBegin("syms_location_ranges_from_proc_sid")
1279 Объявляет — SYMS_LocRangeArray result = {0};
1280 Если (unit->format == dbg->format)
1281   Выбор ветви — switch (unit->format)
1282     Ветка SYMS_FileFormat_PDB
1285       Выходит из ближайшего цикла или switch — break;
1287     Ветка SYMS_FileFormat_DWARF
1289       Записывает в result значение syms_dw_location_ranges_from_proc_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid, proc_loc)
1290       Выходит из ближайшего цикла или switch — break;
1293 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1294 Вызывает SYMS_ProfEnd()
1295 Возвращает (result)
```

<a id="sym-1579392"></a>

## syms_sig_info_from_type_sid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1300 · function

```
SYMS_API SYMS_SigInfo syms_sig_info_from_type_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

AST · строки 1300–1320

```
1302 Вызывает SYMS_ProfBegin("syms_sig_info_from_type_sid")
1303 Объявляет — SYMS_SigInfo result = {0};
1304 Если (unit->format == dbg->format)
1305   Выбор ветви — switch (unit->format)
1306     Ветка SYMS_FileFormat_PDB
1308       Записывает в result значение syms_pdb_sig_info_from_id(arena, data, &dbg->pdb_accel, &unit->cv_accel, sid)
1309       Выходит из ближайшего цикла или switch — break;
1311     Ветка SYMS_FileFormat_DWARF
1313       Записывает в result значение syms_dw_sig_info_from_sid(arena, data, &dbg->dw_accel, &unit->dw_accel, sid)
1314       Выходит из ближайшего цикла или switch — break;
1317 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1318 Вызывает SYMS_ProfEnd()
1319 Возвращает (result)
```

<a id="sym-1579393"></a>

## syms_file_name_from_id

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1324 · function

```
SYMS_API SYMS_String8 syms_file_name_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid,SYMS_FileID file_id)
```

AST · строки 1324–1344

```
1326 Вызывает SYMS_ProfBegin("syms_file_name_from_id")
1327 Объявляет — SYMS_String8 result = {0};
1328 Если (unit_set->format == dbg->format)
1329   Выбор ветви — switch (unit_set->format)
1330     Ветка SYMS_FileFormat_PDB
1332       Записывает в result значение syms_pdb_file_name_from_id(arena, data, &dbg->pdb_accel, &unit_set->pdb_accel, uid, file_id)
1333       Выходит из ближайшего цикла или switch — break;
1335     Ветка SYMS_FileFormat_DWARF
1337       Записывает в result значение syms_dw_file_name_from_id(arena, &unit_set->dw_accel, uid, file_id)
1338       Выходит из ближайшего цикла или switch — break;
1341 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1342 Вызывает SYMS_ProfEnd()
1343 Возвращает (result)
```

<a id="sym-1579394"></a>

## syms_file_table_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1347 · function

```
SYMS_API SYMS_String8Array syms_file_table_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 1347–1363

```
1350 Вызывает SYMS_ProfBegin("syms_file_table_from_uid")
1351 Объявляет — SYMS_String8Array result = {0};
1352 Если (unit_set->format == dbg->format)
1353   Выбор ветви — switch (unit_set->format)
1354     Ветка SYMS_FileFormat_DWARF
1356       Записывает в result значение syms_dw_file_table_from_uid(arena, data, &dbg->dw_accel, &unit_set->dw_accel, uid)
1357       Выходит из ближайшего цикла или switch — break;
1360 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1361 Вызывает SYMS_ProfEnd()
1362 Возвращает (result)
```

<a id="sym-1579395"></a>

## syms_line_parse_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1366 · function

```
SYMS_API SYMS_LineParseOut syms_line_parse_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

AST · строки 1366–1388

```
1368 Вызывает SYMS_ProfBegin("syms_line_parse_from_uid")
1369 Объявляет — SYMS_LineParseOut result = {0};
1370 Если (dbg->format == unit_set->format)
1371   Выбор ветви — switch (unit_set->format)
1372     Ветка SYMS_FileFormat_PDB
1374       Записывает в result значение syms_pdb_line_parse_from_uid(arena, data, &dbg->pdb_accel, &unit_set->pdb_accel, uid)
1375       Выходит из ближайшего цикла или switch — break;
1377     Ветка SYMS_FileFormat_DWARF
1379       Записывает в result значение syms_dw_line_parse_from_uid(arena, data, &dbg->dw_accel, &unit_set->dw_accel, uid)
1380       Выходит из ближайшего цикла или switch — break;
1383 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1384 Вызывает SYMS_ASSERT_PARANOID(syms_line_table_low_level_invariants(&result.line_table))
1385 Вызывает SYMS_ASSERT_PARANOID(syms_line_table_high_level_invariants(&result.line_table))
1386 Вызывает SYMS_ProfEnd()
1387 Возвращает (result)
```

<a id="sym-1579396"></a>

## syms_type_map_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1392 · function

```
SYMS_API SYMS_MapAccel * syms_type_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

AST · строки 1392–1409

```
1393 Вызывает SYMS_ProfBegin("syms_type_map_from_dbg")
1394 Объявляет — SYMS_MapAccel *result = (SYMS_MapAccel*)&syms_format_nil;
1395 Выбор ветви — switch (dbg->format)
1396   Ветка SYMS_FileFormat_PDB
1398     Записывает в result значение (SYMS_MapAccel*)syms_pdb_type_map_from_dbg(arena, data, &dbg->pdb_accel)
1399     Выходит из ближайшего цикла или switch — break;
1401   Ветка SYMS_FileFormat_DWARF
1403     Записывает в result значение (SYMS_MapAccel*)syms_dw_type_map_from_dbg(arena, data, &dbg->dw_accel)
1404     Выходит из ближайшего цикла или switch — break;
1406 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1407 Вызывает SYMS_ProfEnd()
1408 Возвращает (result)
```

<a id="sym-1579397"></a>

## syms_unmangled_symbol_map_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1412 · function

```
SYMS_API SYMS_MapAccel * syms_unmangled_symbol_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

AST · строки 1412–1429

```
1413 Вызывает SYMS_ProfBegin("syms_unmangled_symbol_map_from_dbg")
1414 Объявляет — SYMS_MapAccel *result = (SYMS_MapAccel*)&syms_format_nil;
1415 Выбор ветви — switch (dbg->format)
1416   Ветка SYMS_FileFormat_PDB
1418     Записывает в result значение (SYMS_MapAccel*)syms_pdb_unmangled_symbol_map_from_dbg(arena, data, &dbg->pdb_accel)
1419     Выходит из ближайшего цикла или switch — break;
1421   Ветка SYMS_FileFormat_DWARF
1423     Записывает в result значение (SYMS_MapAccel*)syms_dw_image_symbol_map_from_dbg(arena, data, &dbg->dw_accel)
1424     Выходит из ближайшего цикла или switch — break;
1426 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1427 Вызывает SYMS_ProfEnd()
1428 Возвращает (result)
```

<a id="sym-1579398"></a>

## syms_partner_uid_from_map

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1432 · function

```
SYMS_API SYMS_UnitID syms_partner_uid_from_map(SYMS_MapAccel * map)
```

AST · строки 1432–1449

```
1433 Вызывает SYMS_ProfBegin("syms_partner_uid_from_map")
1434 Объявляет — SYMS_UnitID result = 0;
1435 Выбор ветви — switch (map->format)
1436   Ветка SYMS_FileFormat_PDB
1438     Записывает в result значение syms_pdb_partner_uid_from_map(&map->pdb_accel)
1439     Выходит из ближайшего цикла или switch — break;
1441   Ветка SYMS_FileFormat_DWARF
1444     Выходит из ближайшего цикла или switch — break;
1446 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1447 Вызывает SYMS_ProfEnd()
1448 Возвращает (result)
```

<a id="sym-1579399"></a>

## syms_usid_list_from_string

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1452 · function

```
SYMS_API SYMS_USIDList syms_usid_list_from_string(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_MapAndUnit * map_and_unit,SYMS_String8 string)
```

AST · строки 1452–1475

```
1454 Вызывает SYMS_ProfBegin("syms_usid_list_from_string")
1455 Объявляет — SYMS_USIDList result = {0};
1456 Если (map_and_unit->map->format == dbg->format)
1457   Выбор ветви — switch (dbg->format)
1458     Ветка SYMS_FileFormat_PDB
1460       Записывает в result значение syms_pdb_usid_list_from_string(arena, data, &dbg->pdb_accel, &map_and_unit->unit->cv_accel, &map_and_unit->map->pdb_accel, string)
1464       Выходит из ближайшего цикла или switch — break;
1466     Ветка SYMS_FileFormat_DWARF
1468       Записывает в result значение syms_dw_usid_list_from_string(arena, &map_and_unit->map->dw_accel, string)
1469       Выходит из ближайшего цикла или switch — break;
1472 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1473 Вызывает SYMS_ProfEnd()
1474 Возвращает (result)
```

<a id="sym-1579400"></a>

## syms_link_names_uid

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1480 · function

```
SYMS_API SYMS_UnitID syms_link_names_uid(SYMS_DbgAccel * dbg)
```

AST · строки 1480–1494

```
1481 Объявляет — SYMS_UnitID result = 0;
1482 Выбор ветви — switch (dbg->format)
1483   Ветка SYMS_FileFormat_PDB
1485     Записывает в result значение syms_pdb_link_names_uid()
1486     Выходит из ближайшего цикла или switch — break;
1488   Ветка SYMS_FileFormat_DWARF
1491     Выходит из ближайшего цикла или switch — break;
1493 Возвращает (result)
```

<a id="sym-1579401"></a>

## syms_link_map_is_complete

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1497 · function

```
SYMS_API SYMS_B32 syms_link_map_is_complete(SYMS_LinkMapAccel * map)
```

AST · строки 1497–1512

```
1498 Вызывает SYMS_ProfBegin("syms_link_map_is_complete")
1499 Объявляет — SYMS_B32 result = syms_false;
1500 Выбор ветви — switch (map->format)
1501   Ветка SYMS_FileFormat_PDB
1503     Записывает в result значение syms_true
1504     Выходит из ближайшего цикла или switch — break;
1505   Ветка SYMS_FileFormat_DWARF
1507     Записывает в result значение syms_false
1508     Выходит из ближайшего цикла или switch — break;
1510 Вызывает SYMS_ProfEnd()
1511 Возвращает (result)
```

<a id="sym-1579402"></a>

## syms_link_map_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1515 · function

```
SYMS_API SYMS_LinkMapAccel * syms_link_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

AST · строки 1515–1531

```
1516 Вызывает SYMS_ProfBegin("syms_link_map_from_dbg")
1517 Объявляет — SYMS_LinkMapAccel *result = (SYMS_LinkMapAccel*)&syms_format_nil;
1518 Выбор ветви — switch (dbg->format)
1519   Ветка SYMS_FileFormat_PDB
1521     Записывает в result значение (SYMS_LinkMapAccel*)syms_pdb_link_map_from_dbg(arena, data, (SYMS_PdbDbgAccel*)dbg)
1522     Выходит из ближайшего цикла или switch — break;
1524   Ветка SYMS_FileFormat_DWARF
1527     Выходит из ближайшего цикла или switch — break;
1529 Вызывает SYMS_ProfEnd()
1530 Возвращает (result)
```

<a id="sym-1579403"></a>

## syms_voff_from_link_name

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1534 · function

```
SYMS_API SYMS_U64 syms_voff_from_link_name(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_LinkMapAccel * map,SYMS_UnitAccel * link_unit,SYMS_String8 name)
```

AST · строки 1534–1554

```
1536 Вызывает SYMS_ProfBegin("syms_voff_from_link_name")
1537 Объявляет — SYMS_U64 result = 0;
1538 Если (dbg->format == map->format)
1539   Выбор ветви — switch (dbg->format)
1540     Ветка SYMS_FileFormat_PDB
1542       Записывает в result значение syms_pdb_voff_from_link_name(data, (SYMS_PdbDbgAccel*)dbg, (SYMS_PdbLinkMapAccel*)map, (SYMS_CvUnitAccel*)link_unit, name)
1544       Выходит из ближайшего цикла или switch — break;
1546     Ветка SYMS_FileFormat_DWARF
1549       Выходит из ближайшего цикла или switch — break;
1552 Вызывает SYMS_ProfEnd()
1553 Возвращает (result)
```

<a id="sym-1579404"></a>

## syms_link_name_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1557 · function

```
SYMS_API SYMS_LinkNameRecArray syms_link_name_array_from_unit(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit)
```

AST · строки 1557–1575

```
1558 Вызывает SYMS_ProfBegin("syms_link_name_array_from_unit")
1559 Объявляет — SYMS_LinkNameRecArray result = {0};
1560 Если (dbg->format == unit->format)
1561   Выбор ветви — switch (dbg->format)
1562     Ветка SYMS_FileFormat_PDB
1564       Записывает в result значение syms_pdb_link_name_array_from_unit(arena, data, (SYMS_PdbDbgAccel*)dbg, (SYMS_CvUnitAccel*)unit)
1565       Выходит из ближайшего цикла или switch — break;
1567     Ветка SYMS_FileFormat_DWARF
1570       Выходит из ближайшего цикла или switch — break;
1573 Вызывает SYMS_ProfEnd()
1574 Возвращает (result)
```

<a id="sym-1579405"></a>

## syms_tls_var_uid_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1580 · function

```
SYMS_API SYMS_UnitID syms_tls_var_uid_from_dbg(SYMS_DbgAccel * dbg)
```

AST · строки 1580–1589

```
1581 Объявляет — SYMS_UnitID result = 0;
1582 Выбор ветви — switch (dbg->format)
1583   Ветка SYMS_FileFormat_PDB
1585     Записывает в result значение syms_pdb_tls_var_uid_from_dbg(&dbg->pdb_accel)
1586     Выходит из ближайшего цикла или switch — break;
1588 Возвращает (result)
```

<a id="sym-1579406"></a>

## syms_tls_var_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.c, строка 1592 · function

```
SYMS_API SYMS_SymbolIDArray syms_tls_var_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

AST · строки 1592–1609

```
1593 Вызывает SYMS_ProfBegin("syms_tls_var_sid_array_from_unit")
1594 Объявляет — SYMS_SymbolIDArray result = {0};
1595 Выбор ветви — switch (unit->format)
1596   Ветка SYMS_FileFormat_PDB
1598     Записывает в result значение syms_pdb_tls_var_sid_array_from_unit(arena, &unit->cv_accel)
1599     Выходит из ближайшего цикла или switch — break;
1601   Ветка SYMS_FileFormat_DWARF
1604     Выходит из ближайшего цикла или switch — break;
1606 Вызывает SYMS_ASSERT_PARANOID(syms_parser_api_invariants())
1607 Вызывает SYMS_ProfEnd()
1608 Возвращает (result)
```

<a id="sym-1579407"></a>

## syms_file_accel_from_data

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 92 · prototype

```
SYMS_C_LINKAGE_BEGIN SYMS_API SYMS_FileAccel * syms_file_accel_from_data(SYMS_Arena * arena,SYMS_String8 data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579408"></a>

## syms_file_format_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 93 · prototype

```
SYMS_API SYMS_FileFormat syms_file_format_from_file(SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579409"></a>

## syms_file_is_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 98 · prototype

```
SYMS_API SYMS_B32 syms_file_is_bin(SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579410"></a>

## syms_bin_accel_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 99 · prototype

```
SYMS_API SYMS_BinAccel * syms_bin_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579411"></a>

## syms_arch_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 103 · prototype

```
SYMS_API SYMS_Arch syms_arch_from_bin(SYMS_BinAccel * bin)
```

Комментарий исходника

```
arch
```

<a id="sym-1579412"></a>

## syms_ext_file_list_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 106 · prototype

```
SYMS_API SYMS_ExtFileList syms_ext_file_list_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

Комментарий исходника

```
external info
```

<a id="sym-1579413"></a>

## syms_sec_info_array_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 110 · prototype

```
SYMS_API SYMS_SecInfoArray syms_sec_info_array_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

Комментарий исходника

```
binary secs
```

<a id="sym-1579414"></a>

## syms_default_vbase_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 114 · prototype

```
SYMS_API SYMS_U64 syms_default_vbase_from_bin(SYMS_BinAccel * bin)
```

Комментарий исходника

```
default vbase
```

<a id="sym-1579415"></a>

## syms_entry_point_voff_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 117 · prototype

```
SYMS_API SYMS_U64 syms_entry_point_voff_from_bin(SYMS_BinAccel * bin)
```

Комментарий исходника

```
entry point
```

<a id="sym-1579416"></a>

## syms_imports_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 120 · prototype

```
SYMS_API SYMS_ImportArray syms_imports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

Комментарий исходника

```
imports & exports
```

<a id="sym-1579417"></a>

## syms_exports_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 122 · prototype

```
SYMS_API SYMS_ExportArray syms_exports_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579418"></a>

## syms_file_is_bin_list

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 128 · prototype

```
SYMS_API SYMS_B32 syms_file_is_bin_list(SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579419"></a>

## syms_bin_list_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 129 · prototype

```
SYMS_API SYMS_BinListAccel * syms_bin_list_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579420"></a>

## syms_bin_info_array_from_bin_list

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 131 · prototype

```
SYMS_API SYMS_BinInfoArray syms_bin_info_array_from_bin_list(SYMS_Arena * arena,SYMS_BinListAccel * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579421"></a>

## syms_bin_accel_from_bin_list_number

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 132 · prototype

```
SYMS_API SYMS_BinAccel * syms_bin_accel_from_bin_list_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinListAccel * list,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579422"></a>

## syms_file_is_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 138 · prototype

```
SYMS_API SYMS_B32 syms_file_is_dbg(SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579423"></a>

## syms_dbg_accel_from_file

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 139 · prototype

```
SYMS_API SYMS_DbgAccel * syms_dbg_accel_from_file(SYMS_Arena * arena,SYMS_String8 data,SYMS_FileAccel * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579424"></a>

## syms_bin_is_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 142 · prototype

```
SYMS_API SYMS_B32 syms_bin_is_dbg(SYMS_BinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579425"></a>

## syms_dbg_accel_from_bin

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 143 · prototype

```
SYMS_API SYMS_DbgAccel * syms_dbg_accel_from_bin(SYMS_Arena * arena,SYMS_String8 data,SYMS_BinAccel * bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579426"></a>

## syms_arch_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 147 · prototype

```
SYMS_API SYMS_Arch syms_arch_from_dbg(SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
arch
```

<a id="sym-1579427"></a>

## syms_ext_file_list_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 150 · prototype

```
SYMS_API SYMS_ExtFileList syms_ext_file_list_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
external info
```

<a id="sym-1579428"></a>

## syms_ext_match_key_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 154 · prototype

```
SYMS_API SYMS_ExtMatchKey syms_ext_match_key_from_dbg(SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
match key
```

<a id="sym-1579429"></a>

## syms_sec_info_array_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 157 · prototype

```
SYMS_API SYMS_SecInfoArray syms_sec_info_array_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
binary secs
```

<a id="sym-1579430"></a>

## syms_default_vbase_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 161 · prototype

```
SYMS_API SYMS_U64 syms_default_vbase_from_dbg(SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
default vbase
```

<a id="sym-1579431"></a>

## syms_unit_set_accel_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 164 · prototype

```
SYMS_API SYMS_UnitSetAccel * syms_unit_set_accel_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
compilation units
```

<a id="sym-1579432"></a>

## syms_unit_count_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 166 · prototype

```
SYMS_API SYMS_U64 syms_unit_count_from_set(SYMS_UnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579433"></a>

## syms_unit_info_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 167 · prototype

```
SYMS_API SYMS_UnitInfo syms_unit_info_from_uid(SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579434"></a>

## syms_unit_names_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 168 · prototype

```
SYMS_API SYMS_UnitNames syms_unit_names_from_uid(SYMS_Arena * arena,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579435"></a>

## syms_unit_ranges_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 171 · prototype

```
SYMS_API SYMS_UnitRangeArray syms_unit_ranges_from_set(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579436"></a>

## syms_uid_collated_types_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 174 · prototype

```
SYMS_API SYMS_UnitID syms_uid_collated_types_from_set(SYMS_UnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579437"></a>

## syms_uid_collated_public_symbols_from_set

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 175 · prototype

```
SYMS_API SYMS_UnitID syms_uid_collated_public_symbols_from_set(SYMS_UnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579438"></a>

## syms_unit_accel_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 178 · prototype

```
SYMS_API SYMS_UnitAccel * syms_unit_accel_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

Комментарий исходника

```
symbol parsing
```

<a id="sym-1579439"></a>

## syms_uid_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 182 · prototype

```
SYMS_API SYMS_UnitID syms_uid_from_unit(SYMS_UnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579440"></a>

## syms_proc_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 184 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_proc_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579441"></a>

## syms_var_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 185 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_var_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579442"></a>

## syms_type_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 186 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_type_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579443"></a>

## syms_symbol_kind_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 189 · prototype

```
SYMS_API SYMS_SymbolKind syms_symbol_kind_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579444"></a>

## syms_symbol_name_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 191 · prototype

```
SYMS_API SYMS_String8 syms_symbol_name_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579445"></a>

## syms_type_info_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 196 · prototype

```
SYMS_API SYMS_TypeInfo syms_type_info_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579446"></a>

## syms_const_info_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 199 · prototype

```
SYMS_API SYMS_ConstInfo syms_const_info_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579447"></a>

## syms_type_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 203 · prototype

```
SYMS_API SYMS_USID syms_type_from_var_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Комментарий исходника

```
variable info
```

<a id="sym-1579448"></a>

## syms_voff_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 206 · prototype

```
SYMS_API SYMS_U64 syms_voff_from_var_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579449"></a>

## syms_location_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 209 · prototype

```
SYMS_API SYMS_Location syms_location_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579450"></a>

## syms_location_ranges_from_var_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 212 · prototype

```
SYMS_API SYMS_LocRangeArray syms_location_ranges_from_var_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579451"></a>

## syms_location_from_id

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 215 · prototype

```
SYMS_API SYMS_Location syms_location_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_LocID loc_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579452"></a>

## syms_mems_accel_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 219 · prototype

```
SYMS_API SYMS_MemsAccel * syms_mems_accel_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Комментарий исходника

```
member info
```

<a id="sym-1579453"></a>

## syms_mem_count_from_mems

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 223 · prototype

```
SYMS_API SYMS_U64 syms_mem_count_from_mems(SYMS_MemsAccel * mems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579454"></a>

## syms_mem_info_from_number

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 224 · prototype

```
SYMS_API SYMS_MemInfo syms_mem_info_from_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579455"></a>

## syms_type_from_mem_number

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 228 · prototype

```
SYMS_API SYMS_USID syms_type_from_mem_number(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579456"></a>

## syms_sig_info_from_mem_number

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 231 · prototype

```
SYMS_API SYMS_SigInfo syms_sig_info_from_mem_number(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579457"></a>

## syms_symbol_from_mem_number

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 235 · prototype

```
SYMS_API SYMS_USID syms_symbol_from_mem_number(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_MemsAccel * mems,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579458"></a>

## syms_containing_type_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 238 · prototype

```
SYMS_API SYMS_USID syms_containing_type_from_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579459"></a>

## syms_linkage_name_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 241 · prototype

```
SYMS_API SYMS_String8 syms_linkage_name_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579460"></a>

## syms_enum_member_array_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 245 · prototype

```
SYMS_API SYMS_EnumMemberArray syms_enum_member_array_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579461"></a>

## syms_sig_handle_from_proc_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 250 · prototype

```
SYMS_API SYMS_UnitIDAndSig syms_sig_handle_from_proc_sid(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID proc_sid)
```

Комментарий исходника

```
procedure info
```

<a id="sym-1579462"></a>

## syms_sig_info_from_handle

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 252 · prototype

```
SYMS_API SYMS_SigInfo syms_sig_info_from_handle(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SigHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579463"></a>

## syms_scope_vranges_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 257 · prototype

```
SYMS_API SYMS_U64RangeArray syms_scope_vranges_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579464"></a>

## syms_scope_children_from_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 260 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_scope_children_from_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579465"></a>

## syms_location_from_proc_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 264 · prototype

```
SYMS_API SYMS_Location syms_location_from_proc_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid,SYMS_ProcLoc proc_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579466"></a>

## syms_location_ranges_from_proc_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 267 · prototype

```
SYMS_API SYMS_LocRangeArray syms_location_ranges_from_proc_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid,SYMS_ProcLoc proc_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579467"></a>

## syms_sig_info_from_type_sid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 272 · prototype

```
SYMS_API SYMS_SigInfo syms_sig_info_from_type_sid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit,SYMS_SymbolID sid)
```

Комментарий исходника

```
signature info
```

<a id="sym-1579468"></a>

## syms_file_name_from_id

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 277 · prototype

```
SYMS_API SYMS_String8 syms_file_name_from_id(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid,SYMS_FileID file_id)
```

Комментарий исходника

```
line info
```

<a id="sym-1579469"></a>

## syms_file_table_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 280 · prototype

```
SYMS_API SYMS_String8Array syms_file_table_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579470"></a>

## syms_line_parse_from_uid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 283 · prototype

```
SYMS_API SYMS_LineParseOut syms_line_parse_from_uid(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitSetAccel * unit_set,SYMS_UnitID uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579471"></a>

## syms_type_map_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 289 · prototype

```
SYMS_API SYMS_MapAccel * syms_type_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
name maps
```

<a id="sym-1579472"></a>

## syms_unmangled_symbol_map_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 291 · prototype

```
SYMS_API SYMS_MapAccel * syms_unmangled_symbol_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579473"></a>

## syms_partner_uid_from_map

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 292 · prototype

```
SYMS_API SYMS_UnitID syms_partner_uid_from_map(SYMS_MapAccel * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579474"></a>

## syms_usid_list_from_string

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 293 · prototype

```
SYMS_API SYMS_USIDList syms_usid_list_from_string(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_MapAndUnit * map_and_unit,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579475"></a>

## syms_link_names_uid

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 298 · prototype

```
SYMS_API SYMS_UnitID syms_link_names_uid(SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
linker names
```

<a id="sym-1579476"></a>

## syms_link_map_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 300 · prototype

```
SYMS_API SYMS_LinkMapAccel * syms_link_map_from_dbg(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579477"></a>

## syms_link_map_is_complete

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 302 · prototype

```
SYMS_API SYMS_B32 syms_link_map_is_complete(SYMS_LinkMapAccel * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579478"></a>

## syms_voff_from_link_name

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 303 · prototype

```
SYMS_API SYMS_U64 syms_voff_from_link_name(SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_LinkMapAccel * map,SYMS_UnitAccel * link_unit,SYMS_String8 name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579479"></a>

## syms_link_name_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 306 · prototype

```
SYMS_API SYMS_LinkNameRecArray syms_link_name_array_from_unit(SYMS_Arena * arena,SYMS_String8 data,SYMS_DbgAccel * dbg,SYMS_UnitAccel * unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579480"></a>

## syms_tls_var_uid_from_dbg

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 310 · prototype

```
SYMS_API SYMS_UnitID syms_tls_var_uid_from_dbg(SYMS_DbgAccel * dbg)
```

Комментарий исходника

```
thread vars
```

<a id="sym-1579481"></a>

## syms_tls_var_sid_array_from_unit

Source/Runtime/SymsLib/syms/core/syms_parser.h, строка 311 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_tls_var_sid_array_from_unit(SYMS_Arena * arena,SYMS_UnitAccel * thread_unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579482"></a>

## syms_parser_api_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.c, строка 7 · function

```
SYMS_API SYMS_B32 syms_parser_api_invariants(void)
```

AST · строки 7–17

```
8 Объявляет — SYMS_B32 result = syms_true;
13 Вызывает SYMS_INVARIANT(result, syms_format_nil == SYMS_FileFormat_Null)
15 Операция — finish_invariants:;
16 Возвращает (result)
```

<a id="sym-1579483"></a>

## syms_unit_ranges_low_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.c, строка 20 · function

```
SYMS_API SYMS_B32 syms_unit_ranges_low_level_invariants(SYMS_UnitRangeArray * ranges)
```

AST · строки 20–34

```
21 Объявляет — SYMS_B32 result = syms_true;
23 Объявляет — SYMS_U64 count = ranges->count;
24 Объявляет — SYMS_UnitRange *range_ptr = ranges->ranges;
25 Цикл — for (SYMS_U64 i = 0; i < count; i += 1, range_ptr += 1)
27   Вызывает SYMS_INVARIANT(result, range_ptr->vrange.min < range_ptr->vrange.max)
29   Вызывает SYMS_INVARIANT(result, range_ptr->uid != 0)
32 Операция — finish_invariants:;
33 Возвращает (result)
```

<a id="sym-1579484"></a>

## syms_unit_ranges_high_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.c, строка 37 · function

```
SYMS_API SYMS_B32 syms_unit_ranges_high_level_invariants(SYMS_UnitRangeArray * ranges,SYMS_UnitSetAccel * unit_set)
```

AST · строки 37–51

```
38 Объявляет — SYMS_B32 result = syms_true;
40 Объявляет — SYMS_U64 unit_count = syms_unit_count_from_set(unit_set);
41 Объявляет — SYMS_U64 count = ranges->count;
42 Объявляет — SYMS_UnitRange *range_ptr = ranges->ranges;
43 Цикл — for (SYMS_U64 i = 0; i < count; i += 1, range_ptr += 1)
45   Объявляет — SYMS_U64 n = range_ptr->uid;
46   Вызывает SYMS_INVARIANT(result, 0 < n && n <= unit_count)
49 Операция — finish_invariants:;
50 Возвращает (result)
```

<a id="sym-1579485"></a>

## syms_line_table_low_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.c, строка 54 · function

```
SYMS_API SYMS_B32 syms_line_table_low_level_invariants(SYMS_LineTable * line_table)
```

AST · строки 54–81

```
55 Объявляет — SYMS_B32 result = syms_true;
57 Объявляет — SYMS_U64 line_count = line_table->line_count;
58 Объявляет — SYMS_U64 seq_count = line_table->sequence_count;
61 Вызывает SYMS_INVARIANT(result, (line_count == 0) == (seq_count == 0))
63 Если (seq_count > 0 && line_count > 0)
65   Вызывает SYMS_INVARIANT(result, line_table->sequence_index_array[0] == 0)
67   Вызывает SYMS_INVARIANT(result, line_table->sequence_index_array[seq_count] == line_count)
69   Объявляет — SYMS_U64 *seq_idx_ptr = line_table->sequence_index_array;
70   Цикл — for (SYMS_U64 i = 0; i < seq_count; i += 1)
71     Объявляет — SYMS_U64 first = *seq_idx_ptr;
72     Обновляет seq_idx_ptr операцией += с 1
73     Объявляет — SYMS_U64 opl = *seq_idx_ptr;
75     Вызывает SYMS_INVARIANT(result, first + 1 < opl)
79 Операция — finish_invariants:;
80 Возвращает (result)
```

<a id="sym-1579486"></a>

## syms_line_table_high_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.c, строка 84 · function

```
SYMS_API SYMS_B32 syms_line_table_high_level_invariants(SYMS_LineTable * line_table)
```

AST · строки 84–103

```
85 Объявляет — SYMS_B32 result = syms_true;
87 Объявляет — SYMS_U64 seq_count = line_table->sequence_count;
88 Объявляет — SYMS_U64 *seq_idx_ptr = line_table->sequence_index_array;
89 Цикл — for (SYMS_U64 i = 0; i < seq_count; i += 1)
90   Объявляет — SYMS_U64 first = *seq_idx_ptr;
91   Обновляет seq_idx_ptr операцией += с 1
92   Объявляет — SYMS_U64 opl = *seq_idx_ptr;
93   Объявляет — SYMS_U64 last = opl - 1;
94   Объявляет — SYMS_Line *line = line_table->line_array + first;
95   Цикл — for (SYMS_U64 j = first; j < last; j += 1, line += 1)
97     Вызывает SYMS_INVARIANT(result, line->voff <= (line + 1)->voff)
101 Операция — finish_invariants:;
102 Возвращает (result)
```

<a id="sym-1579487"></a>

## syms_parser_api_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.h, строка 17 · prototype

```
SYMS_API SYMS_B32 syms_parser_api_invariants(void)
```

Комментарий исходника

```
invariants that apply to the global state of the syms parser API.
```

<a id="sym-1579488"></a>

## syms_unit_ranges_low_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.h, строка 20 · prototype

```
SYMS_API SYMS_B32 syms_unit_ranges_low_level_invariants(SYMS_UnitRangeArray * ranges)
```

Комментарий исходника

```
invariants that apply to the unit ranges returned by the syms parser API.
```

<a id="sym-1579489"></a>

## syms_unit_ranges_high_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.h, строка 21 · prototype

```
SYMS_API SYMS_B32 syms_unit_ranges_high_level_invariants(SYMS_UnitRangeArray * ranges,SYMS_UnitSetAccel * unit_set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579490"></a>

## syms_line_table_low_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.h, строка 24 · prototype

```
SYMS_API SYMS_B32 syms_line_table_low_level_invariants(SYMS_LineTable * line_table)
```

Комментарий исходника

```
invariants that apply to the line tables returned by the syms parser API;
```

<a id="sym-1579491"></a>

## syms_line_table_high_level_invariants

Source/Runtime/SymsLib/syms/core/syms_parser_invariants.h, строка 25 · prototype

```
SYMS_API SYMS_B32 syms_line_table_high_level_invariants(SYMS_LineTable * line_table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579492"></a>

## syms_unwind_elf_x64

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 15 · function

```
SYMS_API SYMS_UnwindResult syms_unwind_elf_x64(SYMS_String8 bin_data,SYMS_ElfBinAccel * bin,SYMS_U64 bin_base,SYMS_MemoryView * memview,SYMS_U64 stack_pointer,SYMS_DwRegsX64 * regs)
```

AST · строки 15–142

```
17 Вызывает SYMS_LogOpen(SYMS_LogFeature_DwarfUnwind, 0, log)
18 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
20 Вызывает syms_unwind_elf_x64__init()
22 Объявляет — SYMS_UnwindResult result = {0};
25 Объявляет — SYMS_U64 default_vbase = syms_elf_default_vbase_from_bin(bin);
26 Объявляет — SYMS_U64 rebase_voff_to_vaddr = (bin_base - default_vbase);
29 Объявляет — SYMS_U64 ip_value = regs->rip;
30 Объявляет — SYMS_U64 ip_voff = ip_value - rebase_voff_to_vaddr;
33 Объявляет — SYMS_ElfSection *sec_text = syms_elf_sec_from_bin_name__unstable(bin, syms_str8_lit(".text"));
34 Объявляет — SYMS_ElfSection *sec_frame_info = syms_elf_sec_from_bin_name__unstable(bin, syms_str8_lit(".eh_frame"));
35 Объявляет — SYMS_ElfSection *sec_extra_data = syms_elf_sec_from_bin_name__unstable(bin, syms_str8_lit(".eh_frame_hdr"));
38 Объявляет — SYMS_B32 has_needed_sections = (sec_text != 0 && sec_frame_info != 0);
39 Если (!has_needed_sections)
40   Вызывает SYMS_Log("Does not have needed sections\n")
41   Записывает в result.dead значение syms_true
45 Объявляет — void *frame_base = 0;
46 Объявляет — SYMS_U64Range frame_range = {0};
47 Если (has_needed_sections)
48   Записывает в frame_base значение bin_data.str + sec_frame_info->file_range.min
49   Записывает в frame_range.max значение sec_frame_info->file_range.max - sec_frame_info->file_range.min
53 Объявляет — SYMS_U64 text_base_vaddr = 0;
54 Объявляет — SYMS_U64 frame_base_voff = 0;
55 Если (has_needed_sections)
56   Записывает в text_base_vaddr значение sec_text->virtual_range.min + rebase_voff_to_vaddr
57   Записывает в frame_base_voff значение sec_frame_info->virtual_range.min
59 Объявляет — SYMS_U64 data_base_vaddr = 0;
60 Если (sec_extra_data != 0)
61   Записывает в data_base_vaddr значение sec_extra_data->virtual_range.min + rebase_voff_to_vaddr
65 Объявляет — SYMS_DwCFIRecords cfi_recs = {0};
66 Если (has_needed_sections)
67   Объявляет — SYMS_DwEhPtrCtx ptr_ctx = {0};
69   Записывает в ptr_ctx.raw_base_vaddr значение frame_base_voff
70   Записывает в ptr_ctx.text_vaddr значение text_base_vaddr
71   Записывает в ptr_ctx.data_vaddr значение data_base_vaddr
72   Записывает в ptr_ctx.func_vaddr значение 0
73   Если (sec_extra_data != 0)
74     Записывает в cfi_recs значение syms_unwind_elf_x64__eh_frame_hdr_from_ip(bin_data.str, sec_extra_data->file_range, sec_frame_info->file_range, &ptr_ctx, ip_voff)
76   Иначе
77     Записывает в cfi_recs значение syms_unwind_elf_x64__eh_frame_cfi_from_ip__sloppy(frame_base, frame_range, &ptr_ctx, ip_voff)
82 Если (!cfi_recs.valid)
83   Вызывает SYMS_Log("No matching CFI record\n")
84   Записывает в result.dead значение syms_true
88 Объявляет — SYMS_DwCFIMachine machine = {0};
89 Если (cfi_recs.valid)
90   Объявляет — SYMS_DwEhPtrCtx ptr_ctx = {0};
92   Записывает в ptr_ctx.raw_base_vaddr значение frame_base_voff
93   Записывает в ptr_ctx.text_vaddr значение text_base_vaddr
94   Записывает в ptr_ctx.data_vaddr значение data_base_vaddr
96   Записывает в ptr_ctx.func_vaddr значение cfi_recs.fde.ip_voff_range.min + rebase_voff_to_vaddr
97   Записывает в machine значение syms_unwind_elf_x64__machine_make(SYMS_UNWIND_ELF_X64__REG_SLOT_COUNT, &cfi_recs.cie, &ptr_ctx)
101 Объявляет — SYMS_DwCFIRow *init_row = 0;
102 Если (cfi_recs.valid)
103   Объявляет — SYMS_U64Range init_cfi_range = cfi_recs.cie.cfi_range;
104   Объявляет — SYMS_DwCFIRow *row = syms_unwind_elf_x64__row_alloc(scratch.arena, machine.cells_per_row);
105   Если (syms_unwind_elf_x64__machine_run_to_ip(frame_base, init_cfi_range, &machine, SYMS_U64_MAX, row))
106     Записывает в init_row значение row
108   Если (init_row == 0)
109     Вызывает SYMS_Log("Could not decode initial row\n")
110     Записывает в result.dead значение syms_true
115 Объявляет — SYMS_DwCFIRow *main_row = 0;
116 Если (init_row != 0)
118   Вызывает syms_unwind_elf_x64__machine_equip_initial_row(&machine, init_row)
119   Вызывает syms_unwind_elf_x64__machine_equip_fde_ip(&machine, cfi_recs.fde.ip_voff_range.min)
122   Объявляет — SYMS_U64Range main_cfi_range = cfi_recs.fde.cfi_range;
123   Объявляет — SYMS_DwCFIRow *row = syms_unwind_elf_x64__row_alloc(scratch.arena, machine.cells_per_row);
124   Если (syms_unwind_elf_x64__machine_run_to_ip(frame_base, main_cfi_range, &machine, ip_value, row))
125     Записывает в main_row значение row
127   Если (main_row == 0)
128     Вызывает SYMS_Log("Could not decode main row\n")
129     Записывает в result.dead значение syms_true
134 Если (main_row != 0)
135   Записывает в result значение syms_unwind_elf_x64__apply_rules(bin_data, main_row, text_base_vaddr, memview, stack_pointer, regs)
138 Вызывает syms_release_scratch(scratch)
139 Вызывает SYMS_LogClose(log)
141 Возвращает (result)
```

<a id="sym-1579493"></a>

## syms_unwind_elf_x64__apply_rules

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 145 · function

```
SYMS_API SYMS_UnwindResult syms_unwind_elf_x64__apply_rules(SYMS_String8 bin_data,SYMS_DwCFIRow * row,SYMS_U64 text_base_vaddr,SYMS_MemoryView * memview,SYMS_U64 stack_pointer,SYMS_DwRegsX64 * regs)
```

AST · строки 145–314

```
147 Вызывает SYMS_LogOpen(SYMS_LogFeature_DwarfCFIApply, 0, log)
149 Объявляет — SYMS_UnwindResult result = {0};
150 Объявляет — SYMS_U64 missed_read_addr = 0;
153 Объявляет — SYMS_DwExprMachineConfig dwexpr_config = {0};
154 Записывает в dwexpr_config.max_step_count значение 0xFFFF
155 Записывает в dwexpr_config.memview значение memview
156 Записывает в dwexpr_config.regs значение regs
157 Записывает в dwexpr_config.text_section_base значение &text_base_vaddr
160 Объявляет — SYMS_U64 cfa = 0;
161 Выбор ветви — switch (row->cfa_cell.rule)
162   Ветка SYMS_DwCFICFARule_REGOFF
164     Вызывает SYMS_Log("CFA rule: REGOFF(%llu,0x%llx)\n", row->cfa_cell.reg_idx, row->cfa_cell.offset)
167     Объявляет — SYMS_U64 reg_idx = row->cfa_cell.reg_idx;
170     Объявляет — SYMS_B32 is_roll_over_cfa = syms_false;
171     Если (reg_idx == SYMS_DwRegX64_RSP)
172       Объявляет — SYMS_DwCFIRegisterRule rule = row->cells[reg_idx].rule;
173       Если (rule == SYMS_DwCFIRegisterRule_UNDEFINED || rule == SYMS_DwCFIRegisterRule_SAME_VALUE)
175         Вызывает SYMS_Log("CFA rollover\n")
176         Записывает в is_roll_over_cfa значение syms_true
181     Если (is_roll_over_cfa)
182       Записывает в cfa значение stack_pointer + row->cfa_cell.offset
184     Иначе
185       Записывает в cfa значение regs->r[reg_idx] + row->cfa_cell.offset
187     Выходит из ближайшего цикла или switch — break;
189   Ветка SYMS_DwCFICFARule_EXPR
191     Вызывает SYMS_Log("CFA rule: EXPR\n")
192     Объявляет — SYMS_U64Range expr_range = row->cfa_cell.expr;
193     Объявляет — SYMS_DwLocation location = syms_dw_expr__eval(0, bin_data.str, expr_range, &dwexpr_config);
194     Если (location.non_piece_loc.kind == SYMS_DwSimpleLocKind_Fail && location.non_piece_loc.fail_kind == SYMS_DwLocFailKind_MissingMemory)
196       Записывает в missed_read_addr значение location.non_piece_loc.fail_data
197       Переходит к метке — goto error_out;
199     Если (location.non_piece_loc.kind == SYMS_DwSimpleLocKind_Address)
200       Записывает в cfa значение location.non_piece_loc.addr
202     Выходит из ближайшего цикла или switch — break;
204 Вызывает SYMS_Log("CFA value: 0x%llx\n", cfa)
208 Объявляет — SYMS_DwCFICell *cell = row->cells;
209 Объявляет — SYMS_DwRegsX64 new_regs = {0};
210 Цикл — for (SYMS_U64 i = 0; i < SYMS_UNWIND_ELF_X64__REG_SLOT_COUNT; i += 1, cell += 1)
211   Вызывает SYMS_Log("REG[%llu] RULE: ", i)
214   Объявляет — SYMS_U64 v = 0;
215   Выбор ветви — switch (cell->rule)
216     Ветка default
218       Вызывает SYMS_Log("UNEXPECTED-RULE\n")
219       Выходит из ближайшего цикла или switch — break;
221     Ветка SYMS_DwCFIRegisterRule_UNDEFINED
223       Вызывает SYMS_Log("UNDEFINED\n")
224       Выходит из ближайшего цикла или switch — break;
226     Ветка SYMS_DwCFIRegisterRule_SAME_VALUE
228       Вызывает SYMS_Log("SAME_VALUE\n")
229       Записывает в v значение regs->r[i]
230       Выходит из ближайшего цикла или switch — break;
232     Ветка SYMS_DwCFIRegisterRule_OFFSET
234       Вызывает SYMS_Log("OFFSET [cfa + %llx]\n", cell->n)
235       Объявляет — SYMS_U64 addr = cfa + cell->n;
236       Если (!syms_memory_view_read_struct(memview, addr, &v))
237         Записывает в missed_read_addr значение addr
238         Переходит к метке — goto error_out;
240       Выходит из ближайшего цикла или switch — break;
242     Ветка SYMS_DwCFIRegisterRule_VAL_OFFSET
244       Вызывает SYMS_Log("VAL_OFFSET (cfa + %llx)\n", cell->n)
245       Записывает в v значение cfa + cell->n
246       Выходит из ближайшего цикла или switch — break;
248     Ветка SYMS_DwCFIRegisterRule_REGISTER
250       Вызывает SYMS_Log("REGISTER r[%llu]\n", cell->n)
251       Записывает в v значение regs->r[i]
252       Выходит из ближайшего цикла или switch — break;
254     Ветка SYMS_DwCFIRegisterRule_EXPRESSION
256       Вызывает SYMS_Log("EXPRESSION\n")
258       Объявляет — SYMS_U64Range expr_range = cell->expr;
259       Объявляет — SYMS_U64 addr = 0;
260       Объявляет — SYMS_DwLocation location = syms_dw_expr__eval(0, bin_data.str, expr_range, &dwexpr_config);
261       Если (location.non_piece_loc.kind == SYMS_DwSimpleLocKind_Fail && location.non_piece_loc.fail_kind == SYMS_DwLocFailKind_MissingMemory)
263         Записывает в missed_read_addr значение location.non_piece_loc.fail_data
264         Переходит к метке — goto error_out;
266       Если (location.non_piece_loc.kind == SYMS_DwSimpleLocKind_Address)
267         Записывает в addr значение location.non_piece_loc.addr
269       Если (!syms_memory_view_read_struct(memview, addr, &v))
270         Записывает в missed_read_addr значение addr
271         Переходит к метке — goto error_out;
273       Выходит из ближайшего цикла или switch — break;
275     Ветка SYMS_DwCFIRegisterRule_VAL_EXPRESSION
277       Вызывает SYMS_Log("VAL_EXPRESSION\n")
279       Объявляет — SYMS_U64Range expr_range = cell->expr;
280       Объявляет — SYMS_DwLocation location = syms_dw_expr__eval(0, bin_data.str, expr_range, &dwexpr_config);
281       Если (location.non_piece_loc.kind == SYMS_DwSimpleLocKind_Fail && location.non_piece_loc.fail_kind == SYMS_DwLocFailKind_MissingMemory)
283         Записывает в missed_read_addr значение location.non_piece_loc.fail_data
284         Переходит к метке — goto error_out;
286       Если (location.non_piece_loc.kind == SYMS_DwSimpleLocKind_Address)
287         Записывает в v значение location.non_piece_loc.addr
289       Выходит из ближайшего цикла или switch — break;
293   Записывает в new_regs.r[i] значение v
295   Вызывает SYMS_Log("REG[%llu] VAL: 0x%llx\n", i, v)
299 Вызывает syms_memmove(regs, &new_regs, sizeof(new_regs))
303 Записывает в result.stack_pointer значение cfa
305 Операция — error_out:;
306 Если (missed_read_addr != 0)
307   Вызывает SYMS_Log("Memory read miss: 0x%llx\n", missed_read_addr)
308   Вызывает syms_unwind_result_missed_read(&result, missed_read_addr)
311 Вызывает SYMS_LogClose(log)
313 Возвращает (result)
```

<a id="sym-1579494"></a>

## syms_unwind_elf_x64__init

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 321 · function

```
SYMS_API void syms_unwind_elf_x64__init(void)
```

AST с фрагментами · строки 321–356

```
322 Объявляет — SYMS_LOCAL SYMS_B32 did_init = syms_false;
324 Если (!did_init)
325   Записывает в did_init значение syms_true
328   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_NOP ] значение 0x000
329   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_SET_LOC ] значение 0x809
330   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_ADVANCE_LOC1 ] значение 0x801
331   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_ADVANCE_LOC2 ] значение 0x802
332   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_ADVANCE_LOC4 ] значение 0x804
333   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_OFFSET_EXT ] значение 0x2AA
334   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_RESTORE_EXT ] значение 0x20A
335   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_UNDEFINED ] значение 0x20A
336   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_SAME_VALUE ] значение 0x20A
337   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_REGISTER ] значение 0x6AA
338   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_REMEMBER_STATE ] значение 0x000
339   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_RESTORE_STATE ] значение 0x000
340   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_DEF_CFA ] значение 0x2AA
341   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_DEF_CFA_REGISTER ] значение 0x20A
342   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_DEF_CFA_OFFSET ] значение 0x00A
343   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_DEF_CFA_EXPR ] значение 0x00A
344   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_EXPR ] значение 0x2AA
345   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_OFFSET_EXT_SF ] значение 0x2BA
346   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_DEF_CFA_SF ] значение 0x2BA
347   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_DEF_CFA_OFFSET_SF] значение 0x00B
348   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_VAL_OFFSET ] значение 0x2AA
349   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_VAL_OFFSET_SF ] значение 0x2BA
350   Записывает в syms_unwind_elf__cfa_control_bits_kind1[SYMS_DwCFA_VAL_EXPR ] значение 0x2AA
352   Записывает в syms_unwind_elf__cfa_control_bits_kind2[SYMS_DwCFA_ADVANCE_LOC >> 6] значение 0x800
353   Записывает в syms_unwind_elf__cfa_control_bits_kind2[SYMS_DwCFA_OFFSET >> 6] значение 0x10A
354   Записывает в syms_unwind_elf__cfa_control_bits_kind2[SYMS_DwCFA_RESTORE >> 6] значение 0x100
```

<a id="sym-1579495"></a>

## syms_unwind_elf_x64__parse_pointer

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 359 · function

```
SYMS_API SYMS_U64 syms_unwind_elf_x64__parse_pointer(void * frame_base,SYMS_U64Range frame_range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_DwEhPtrEnc encoding,SYMS_U64 off,SYMS_U64 * ptr_out)
```

AST · строки 359–448

```
364 Объявляет — SYMS_U64 pointer_off = off;
365 Если (encoding == SYMS_DwEhPtrEnc_ALIGNED)
366   Записывает в pointer_off значение (off + 7) & ~7
367   Записывает в encoding значение SYMS_DwEhPtrEnc_PTR
371 Объявляет — SYMS_U64 size_param = 0;
372 Объявляет — SYMS_U64 after_pointer_off = 0;
373 Объявляет — SYMS_U64 raw_pointer = 0;
374 Выбор ветви — switch (encoding & SYMS_DwEhPtrEnc_TYPE_MASK)
375   Ветка default
375     Выходит из ближайшего цикла или switch — break;
377   Ветка SYMS_DwEhPtrEnc_PTR
377     Записывает в size_param значение 8
377     Переходит к метке — goto ufixed;
378   Ветка SYMS_DwEhPtrEnc_UDATA2
378     Записывает в size_param значение 2
378     Переходит к метке — goto ufixed;
379   Ветка SYMS_DwEhPtrEnc_UDATA4
379     Записывает в size_param значение 4
379     Переходит к метке — goto ufixed;
380   Ветка SYMS_DwEhPtrEnc_UDATA8
380     Записывает в size_param значение 8
380     Переходит к метке — goto ufixed;
381     Операция — ufixed: { syms_based_range_read(frame_base, frame_range, pointer_off, size_param, &raw_pointer); after_pointer_off = pointer_off + size_param; }
385     Выходит из ближайшего цикла или switch — break;
390   Ветка SYMS_DwEhPtrEnc_SIGNED
390     Записывает в size_param значение 8
390     Переходит к метке — goto sfixed;
392   Ветка SYMS_DwEhPtrEnc_SDATA2
392     Записывает в size_param значение 2
392     Переходит к метке — goto sfixed;
393   Ветка SYMS_DwEhPtrEnc_SDATA4
393     Записывает в size_param значение 4
393     Переходит к метке — goto sfixed;
394   Ветка SYMS_DwEhPtrEnc_SDATA8
394     Записывает в size_param значение 8
394     Переходит к метке — goto sfixed;
395     Операция — sfixed: { syms_based_range_read(frame_base, frame_range, pointer_off, size_param, &raw_pointer); after_pointer_off = pointer_off + size_param; // sign extension SYMS_U64 sign_bit = size_param*8 - 1; if ((raw_pointer >> sign_bit) != 0){ raw_pointer |= (~(1 << sign_bit)) + 1; } }
404     Выходит из ближайшего цикла или switch — break;
406   Ветка SYMS_DwEhPtrEnc_ULEB128
408     Объявляет — SYMS_U64 size = syms_based_range_read_uleb128(frame_base, frame_range, pointer_off, &raw_pointer);
409     Записывает в after_pointer_off значение pointer_off + size
410     Выходит из ближайшего цикла или switch — break;
412   Ветка SYMS_DwEhPtrEnc_SLEB128
414     Объявляет — SYMS_U64 size = syms_based_range_read_sleb128(frame_base, frame_range, pointer_off, (SYMS_S64*)&raw_pointer);
416     Записывает в after_pointer_off значение pointer_off + size
417     Выходит из ближайшего цикла или switch — break;
421 Объявляет — SYMS_U64 pointer = raw_pointer;
422 Если (pointer != 0)
423   Выбор ветви — switch (encoding & SYMS_DwEhPtrEnc_MODIF_MASK)
424     Ветка SYMS_DwEhPtrEnc_PCREL
426       Записывает в pointer значение ptr_ctx->raw_base_vaddr + frame_range.min + off + raw_pointer
427       Выходит из ближайшего цикла или switch — break;
428     Ветка SYMS_DwEhPtrEnc_TEXTREL
430       Записывает в pointer значение ptr_ctx->text_vaddr + raw_pointer
431       Выходит из ближайшего цикла или switch — break;
432     Ветка SYMS_DwEhPtrEnc_DATAREL
434       Записывает в pointer значение ptr_ctx->data_vaddr + raw_pointer
435       Выходит из ближайшего цикла или switch — break;
436     Ветка SYMS_DwEhPtrEnc_FUNCREL
439       Записывает в pointer значение ptr_ctx->func_vaddr + raw_pointer
440       Выходит из ближайшего цикла или switch — break;
445 Записывает в *ptr_out значение pointer
446 Объявляет — SYMS_U64 result = after_pointer_off - off;
447 Возвращает (result)
```

<a id="sym-1579496"></a>

## syms_unwind_elf_x64__eh_frame_parse_cie

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 453 · function

```
SYMS_API void syms_unwind_elf_x64__eh_frame_parse_cie(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 off,SYMS_DwCIEUnpacked * cie_out)
```

AST · строки 453–582

```
455 Вызывает syms_memzero_struct(cie_out)
458 Объявляет — SYMS_U64 version_off = off;
459 Объявляет — SYMS_U8 version = 0;
460 Вызывает syms_based_range_read(base, range, version_off, 1, &version)
463 Если (version == 1 || version == 3)
466   Объявляет — SYMS_U64 augmentation_off = version_off + 1;
467   Объявляет — SYMS_String8 augmentation = syms_based_range_read_string(base, range, augmentation_off);
470   Объявляет — SYMS_U64 code_align_factor_off = augmentation_off + augmentation.size + 1;
471   Объявляет — SYMS_U64 code_align_factor = 0;
472   Объявляет — SYMS_U64 code_align_factor_size = syms_based_range_read_uleb128(base, range, code_align_factor_off, &code_align_factor);
476   Объявляет — SYMS_U64 data_align_factor_off = code_align_factor_off + code_align_factor_size;
477   Объявляет — SYMS_S64 data_align_factor = 0;
478   Объявляет — SYMS_U64 data_align_factor_size = syms_based_range_read_sleb128(base, range, data_align_factor_off, &data_align_factor);
482   Объявляет — SYMS_U64 ret_addr_reg_off = data_align_factor_off + data_align_factor_size;
483   Объявляет — SYMS_U64 after_ret_addr_reg_off = 0;
484   Объявляет — SYMS_U64 ret_addr_reg = 0;
485   Если (version == 1)
486     Вызывает syms_based_range_read(base, range, ret_addr_reg_off, 1, &ret_addr_reg)
487     Записывает в after_ret_addr_reg_off значение ret_addr_reg_off + 1
489   Иначе
490     Объявляет — SYMS_U64 ret_addr_reg_size = syms_based_range_read_uleb128(base, range, ret_addr_reg_off, &ret_addr_reg);
492     Записывает в after_ret_addr_reg_off значение ret_addr_reg_off + ret_addr_reg_size
502   Объявляет — SYMS_U64 aug_size_off = after_ret_addr_reg_off;
503   Объявляет — SYMS_U64 after_aug_size_off = after_ret_addr_reg_off;
504   Объявляет — SYMS_B8 has_augmentation_size = syms_false;
505   Объявляет — SYMS_U64 augmentation_size = 0;
506   Если (augmentation.size > 0 && augmentation.str[0] == 'z')
507     Записывает в has_augmentation_size значение syms_true
508     Объявляет — SYMS_U64 aug_size_size = syms_based_range_read_uleb128(base, range, aug_size_off, &augmentation_size);
509     Обновляет after_aug_size_off операцией += с aug_size_size
513   Объявляет — SYMS_U64 aug_data_off = after_aug_size_off;
514   Объявляет — SYMS_U64 after_aug_data_off = after_aug_size_off;
516   Объявляет — SYMS_DwEhPtrEnc lsda_encoding = SYMS_DwEhPtrEnc_OMIT;
517   Объявляет — SYMS_U64 handler_ip = 0;
518   Объявляет — SYMS_DwEhPtrEnc addr_encoding = SYMS_DwEhPtrEnc_UDATA8;
520   Если (has_augmentation_size > 0)
521     Объявляет — SYMS_U64 aug_data_cursor = aug_data_off;
522     Цикл — for (SYMS_U8 *ptr = augmentation.str + 1, *opl = augmentation.str + augmentation.size; ptr < opl; ptr += 1)
525       Выбор ветви — switch (*ptr)
526         Ветка 'L'
528           Вызывает syms_based_range_read_struct(base, range, aug_data_cursor, &lsda_encoding)
529           Обновляет aug_data_cursor операцией += с sizeof(lsda_encoding)
530           Выходит из ближайшего цикла или switch — break;
532         Ветка 'P'
534           Объявляет — SYMS_DwEhPtrEnc handler_encoding = SYMS_DwEhPtrEnc_OMIT;
535           Вызывает syms_based_range_read_struct(base, range, aug_data_cursor, &handler_encoding)
537           Объявляет — SYMS_U64 ptr_off = aug_data_cursor + sizeof(handler_encoding);
538           Объявляет — SYMS_U64 ptr_size = syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, handler_encoding, ptr_off, &handler_ip);
541           Записывает в aug_data_cursor значение ptr_off + ptr_size
542           Выходит из ближайшего цикла или switch — break;
544         Ветка 'R'
546           Вызывает syms_based_range_read_struct(base, range, aug_data_cursor, &addr_encoding)
547           Обновляет aug_data_cursor операцией += с sizeof(addr_encoding)
549           Выходит из ближайшего цикла или switch — break;
551         Ветка default
553           Переходит к метке — goto dbl_break_aug;
554           Выходит из ближайшего цикла или switch — break;
557     Операция — dbl_break_aug:;
558     Записывает в after_aug_data_off значение aug_data_cursor
562   Объявляет — SYMS_U64 cfi_off = range.min + after_aug_data_off;
563   Объявляет — SYMS_U64 cfi_size = 0;
564   Если (range.max > cfi_off)
565     Записывает в cfi_size значение range.max - cfi_off
569   Записывает в cie_out->version значение version
570   Записывает в cie_out->lsda_encoding значение lsda_encoding
571   Записывает в cie_out->addr_encoding значение addr_encoding
572   Записывает в cie_out->has_augmentation_size значение has_augmentation_size
573   Записывает в cie_out->augmentation_size значение augmentation_size
574   Записывает в cie_out->augmentation значение augmentation
575   Записывает в cie_out->code_align_factor значение code_align_factor
576   Записывает в cie_out->data_align_factor значение data_align_factor
577   Записывает в cie_out->ret_addr_reg значение ret_addr_reg
578   Записывает в cie_out->handler_ip значение handler_ip
579   Записывает в cie_out->cfi_range.min значение cfi_off
580   Записывает в cie_out->cfi_range.max значение cfi_off + cfi_size
```

<a id="sym-1579497"></a>

## syms_unwind_elf_x64__eh_frame_parse_fde

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 585 · function

```
SYMS_API void syms_unwind_elf_x64__eh_frame_parse_fde(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_DwCIEUnpacked * cie,SYMS_U64 off,SYMS_DwFDEUnpacked * fde_out)
```

AST · строки 585–638

```
588 Объявляет — SYMS_DwEhPtrEnc ptr_enc = cie->addr_encoding;
591 Объявляет — SYMS_U64 ip_first_off = off;
592 Объявляет — SYMS_U64 ip_first = 0;
593 Объявляет — SYMS_U64 ip_first_size = syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, ptr_enc, ip_first_off, &ip_first);
597 Объявляет — SYMS_U64 ip_range_size_off = ip_first_off + ip_first_size;
598 Объявляет — SYMS_U64 ip_range_size = 0;
599 Объявляет — SYMS_U64 ip_range_size_size = syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, ptr_enc & SYMS_DwEhPtrEnc_TYPE_MASK, ip_range_size_off, &ip_range_size);
604 Объявляет — SYMS_U64 aug_data_off = ip_range_size_off + ip_range_size_size;
605 Объявляет — SYMS_U64 after_aug_data_off = aug_data_off;
606 Объявляет — SYMS_U64 lsda_ip = 0;
608 Если (cie->has_augmentation_size)
610   Объявляет — SYMS_U64 augmentation_size = 0;
611   Объявляет — SYMS_U64 aug_size_size = syms_based_range_read_uleb128(base, range, aug_data_off, &augmentation_size);
612   Объявляет — SYMS_U64 after_aug_size_off = aug_data_off + aug_size_size;
615   Объявляет — SYMS_DwEhPtrEnc lsda_encoding = cie->lsda_encoding;
616   Если (lsda_encoding != SYMS_DwEhPtrEnc_OMIT)
617     Объявляет — SYMS_U64 lsda_off = after_aug_size_off;
618     Вызывает syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, lsda_encoding, lsda_off, &lsda_ip)
622   Записывает в after_aug_data_off значение after_aug_size_off + augmentation_size
626 Объявляет — SYMS_U64 cfi_off = range.min + after_aug_data_off;
627 Объявляет — SYMS_U64 cfi_size = 0;
628 Если (range.max > cfi_off)
629   Записывает в cfi_size значение range.max - cfi_off
633 Записывает в fde_out->ip_voff_range.min значение ip_first
634 Записывает в fde_out->ip_voff_range.max значение ip_first + ip_range_size
635 Записывает в fde_out->lsda_ip значение lsda_ip
636 Записывает в fde_out->cfi_range.min значение cfi_off
637 Записывает в fde_out->cfi_range.max значение cfi_off + cfi_size
```

<a id="sym-1579498"></a>

## syms_unwind_elf_x64__eh_frame_cfi_from_ip__sloppy

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 641 · function

```
SYMS_API SYMS_DwCFIRecords syms_unwind_elf_x64__eh_frame_cfi_from_ip__sloppy(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 ip_voff)
```

AST · строки 641–737

```
643 Вызывает SYMS_LogOpen(SYMS_LogFeature_DwarfCFILookup, 0, log)
645 Объявляет — SYMS_DwCFIRecords result = {0};
647 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
648 Объявляет — SYMS_DwCIEUnpackedNode *cie_first = 0;
649 Объявляет — SYMS_DwCIEUnpackedNode *cie_last = 0;
651 Объявляет — SYMS_U64 cursor = 0;
652 Цикл — for (;;)
654   Объявляет — SYMS_U64 rec_off = cursor;
655   Объявляет — SYMS_U64 after_rec_size_off = 0;
656   Объявляет — SYMS_U64 rec_size = 0;
659   Вызывает syms_based_range_read(base, range, rec_off, 4, &rec_size)
660   Записывает в after_rec_size_off значение 4
661   Если (rec_size == SYMS_U32_MAX)
662     Вызывает syms_based_range_read(base, range, rec_off + 4, 8, &rec_size)
663     Записывает в after_rec_size_off значение 12
668   Если (rec_size == 0)
669     Выходит из ближайшего цикла или switch — break;
673   Объявляет — SYMS_U64 rec_opl = rec_off + after_rec_size_off + rec_size;
676   Объявляет — SYMS_U64Range rec_range = {0};
677   Записывает в rec_range.min значение range.min + rec_off
678   Записывает в rec_range.max значение range.min + rec_opl
681   Объявляет — SYMS_U64 discrim_off = after_rec_size_off;
682   Объявляет — SYMS_U32 discrim = 0;
683   Вызывает syms_based_range_read(base, rec_range, discrim_off, 4, &discrim)
685   Объявляет — SYMS_U64 after_discrim_off = discrim_off + 4;
688   Если (discrim == 0)
689     Объявляет — SYMS_DwCIEUnpackedNode *node = syms_push_array(scratch.arena, SYMS_DwCIEUnpackedNode, 1);
690     Вызывает syms_unwind_elf_x64__eh_frame_parse_cie(base, rec_range, ptr_ctx, after_discrim_off, &node->cie)
691     Если (node->cie.version != 0)
692       Вызывает SYMS_QueuePush(cie_first, cie_last, node)
693       Записывает в node->offset значение range.min + rec_off
698   Иначе
700     Объявляет — SYMS_U64 cie_offset = rec_range.min + discrim_off - discrim;
703     Объявляет — SYMS_DwCIEUnpackedNode *cie_node = 0;
704     Цикл — for (SYMS_DwCIEUnpackedNode *node = cie_first; node != 0; node = node->next)
707       Если (node->offset == cie_offset)
708         Записывает в cie_node значение node
709         Выходит из ближайшего цикла или switch — break;
714     Объявляет — SYMS_DwFDEUnpacked fde = {0};
715     Если (cie_node != 0)
716       Вызывает syms_unwind_elf_x64__eh_frame_parse_fde(base, rec_range, ptr_ctx, &cie_node->cie, after_discrim_off, &fde)
719     Если (fde.ip_voff_range.min <= ip_voff && ip_voff < fde.ip_voff_range.max)
720       Вызывает SYMS_Log("CIE/FDE match {CIE:0x%llx, FDE:0x%llx}\n", cie_offset, rec_range.min)
721       Записывает в result.valid значение syms_true
722       Записывает в result.cie значение cie_node->cie
723       Записывает в result.fde значение fde
724       Выходит из ближайшего цикла или switch — break;
729   Записывает в cursor значение rec_opl
732 Вызывает syms_release_scratch(scratch)
734 Вызывает SYMS_LogClose(log)
736 Возвращает (result)
```

<a id="sym-1579499"></a>

## syms_search_eh_frame_hdr__linear

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 740 · function

```
SYMS_API SYMS_U64 syms_search_eh_frame_hdr__linear(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 location)
```

AST · строки 740–791

```
746 Объявляет — SYMS_U64 closest_location = SYMS_U64_MAX;
747 Объявляет — SYMS_U64 closest_address = SYMS_U64_MAX;
749 Объявляет — SYMS_U64 read_offset = 0;
751 Объявляет — SYMS_U8 version = 0;
752 Обновляет read_offset операцией += с syms_based_range_read_struct(base, range, read_offset, &version)
754 Если (version == 1)
755   Ветка препроцессора — #if 0
756     Объявляет — SYMS_DwEhPtrCtx ptr_ctx;
756     Вызывает syms_memzero_struct(&ptr_ctx)
759     Записывает в ptr_ctx.data_vaddr значение range.min
762     Записывает в ptr_ctx.text_vaddr значение 0
765   Объявляет — SYMS_DwEhPtrEnc eh_frame_ptr_enc = 0, fde_count_enc = 0, table_enc = 0;
766   Обновляет read_offset операцией += с syms_based_range_read_struct(base, range, read_offset, &eh_frame_ptr_enc)
767   Обновляет read_offset операцией += с syms_based_range_read_struct(base, range, read_offset, &fde_count_enc)
768   Обновляет read_offset операцией += с syms_based_range_read_struct(base, range, read_offset, &table_enc)
770   Объявляет — SYMS_U64 eh_frame_ptr = 0, fde_count = 0;
771   Обновляет read_offset операцией += с syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, eh_frame_ptr_enc, read_offset, &eh_frame_ptr)
772   Обновляет read_offset операцией += с syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, fde_count_enc, read_offset, &fde_count)
774   Цикл — for (SYMS_U64 fde_idx = 0; fde_idx < fde_count; ++fde_idx)
775     Объявляет — SYMS_U64 init_location = 0, address = 0;
776     Обновляет read_offset операцией += с syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, table_enc, read_offset, &init_location)
777     Обновляет read_offset операцией += с syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, table_enc, read_offset, &address)
779     Объявляет — SYMS_S64 current_delta = (SYMS_S64)(location - init_location);
780     Объявляет — SYMS_S64 closest_delta = (SYMS_S64)(location - closest_location);
781     Если (0 <= current_delta && current_delta < closest_delta)
782       Записывает в closest_location значение init_location
783       Записывает в closest_address значение address
790 Возвращает closest_address
```

<a id="sym-1579500"></a>

## syms_unwind_elf_x64__eh_frame_hdr_from_ip

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 794 · function

```
SYMS_API SYMS_DwCFIRecords syms_unwind_elf_x64__eh_frame_hdr_from_ip(void * base,SYMS_U64Range eh_frame_hdr_range,SYMS_U64Range eh_frame_range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 ip_voff)
```

AST · строки 794–850

```
796 Объявляет — SYMS_DwCFIRecords result;
796 Вызывает syms_memzero_struct(&result)
799 Объявляет — void *eh_frame_hdr = (void*)((SYMS_U8*)base+eh_frame_hdr_range.min);
800 Объявляет — SYMS_U64 fde_offset = syms_search_eh_frame_hdr__linear(eh_frame_hdr, syms_make_u64_range(0, syms_u64_range_size(eh_frame_hdr_range)), ptr_ctx, ip_voff);
802 Объявляет — SYMS_B32 is_fde_offset_valid = (fde_offset != SYMS_U64_MAX);
803 Если (is_fde_offset_valid)
804   Объявляет — SYMS_U64 fde_read_offset = (fde_offset - ptr_ctx->raw_base_vaddr);
807   Объявляет — SYMS_U64 fde_size = 0;
808   Обновляет fde_read_offset операцией += с syms_dw_based_range_read_length(base, eh_frame_range, fde_read_offset, &fde_size)
811   Объявляет — SYMS_U32 fde_discrim = 0;
812   Обновляет fde_read_offset операцией += с syms_based_range_read_struct(base, eh_frame_range, fde_read_offset, &fde_discrim)
815   Объявляет — SYMS_U64 cie_read_offset = fde_read_offset - (fde_discrim + sizeof(fde_discrim));
818   Объявляет — SYMS_U64 cie_size = 0;
819   Обновляет cie_read_offset операцией += с syms_dw_based_range_read_length(base, eh_frame_range, cie_read_offset, &cie_size)
822   Объявляет — SYMS_U32 cie_discrim = SYMS_U32_MAX;
823   Обновляет cie_read_offset операцией += с syms_based_range_read_struct(base, eh_frame_range, cie_read_offset, &cie_discrim)
825   Объявляет — SYMS_B32 is_fde = (fde_discrim != 0);
826   Объявляет — SYMS_B32 is_cie = (cie_discrim == 0);
827   Если (is_fde && is_cie)
828     Объявляет — void *eh_frame = (void*)((SYMS_U8*)base + eh_frame_range.min);
829     Объявляет — SYMS_U64Range cie_range = syms_make_u64_range(0, cie_read_offset + (cie_size - sizeof(cie_discrim)));
830     Объявляет — SYMS_U64Range fde_range = syms_make_u64_range(0, fde_read_offset + (fde_size - sizeof(fde_discrim)));
833     Объявляет — SYMS_DwCIEUnpacked cie;
833     Вызывает syms_memzero_struct(&cie)
834     Вызывает syms_unwind_elf_x64__eh_frame_parse_cie(eh_frame, cie_range, ptr_ctx, cie_read_offset, &cie)
837     Объявляет — SYMS_DwFDEUnpacked fde;
837     Вызывает syms_memzero_struct(&fde)
838     Вызывает syms_unwind_elf_x64__eh_frame_parse_fde(eh_frame, fde_range, ptr_ctx, &cie, fde_read_offset, &fde)
841     Если (fde.ip_voff_range.min <= ip_voff && ip_voff < fde.ip_voff_range.max)
842       Записывает в result.valid значение syms_true
843       Записывает в result.cie значение cie
844       Записывает в result.fde значение fde
849 Возвращает (result)
```

<a id="sym-1579501"></a>

## syms_unwind_elf_x64__machine_make

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 855 · function

```
SYMS_API SYMS_DwCFIMachine syms_unwind_elf_x64__machine_make(SYMS_U64 cells_per_row,SYMS_DwCIEUnpacked * cie,SYMS_DwEhPtrCtx * ptr_ctx)
```

AST · строки 855–861

```
856 Объявляет — SYMS_DwCFIMachine result = {0};
857 Записывает в result.cells_per_row значение cells_per_row
858 Записывает в result.cie значение cie
859 Записывает в result.ptr_ctx значение ptr_ctx
860 Возвращает (result)
```

<a id="sym-1579502"></a>

## syms_unwind_elf_x64__machine_equip_initial_row

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 864 · function

```
SYMS_API void syms_unwind_elf_x64__machine_equip_initial_row(SYMS_DwCFIMachine * machine,SYMS_DwCFIRow * initial_row)
```

Выполняет присваивание machine->initial_row из initial_row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 864–866

```
865 Записывает в machine->initial_row значение initial_row
```

<a id="sym-1579503"></a>

## syms_unwind_elf_x64__machine_equip_fde_ip

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 869 · function

```
SYMS_API void syms_unwind_elf_x64__machine_equip_fde_ip(SYMS_DwCFIMachine * machine,SYMS_U64 fde_ip)
```

Выполняет присваивание machine->fde_ip из fde_ip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 869–871

```
870 Записывает в machine->fde_ip значение fde_ip
```

<a id="sym-1579504"></a>

## syms_unwind_elf_x64__row_alloc

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 874 · function

```
SYMS_API SYMS_DwCFIRow * syms_unwind_elf_x64__row_alloc(SYMS_Arena * arena,SYMS_U64 cells_per_row)
```

AST · строки 874–878

```
875 Объявляет — SYMS_DwCFIRow *result = syms_push_array(arena, SYMS_DwCFIRow, 1);
876 Записывает в result->cells значение syms_push_array(arena, SYMS_DwCFICell, cells_per_row)
877 Возвращает (result)
```

<a id="sym-1579505"></a>

## syms_unwind_elf_x64__row_zero

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 881 · function

```
SYMS_API void syms_unwind_elf_x64__row_zero(SYMS_DwCFIRow * row,SYMS_U64 cells_per_row)
```

AST · строки 881–884

```
882 Вызывает syms_memset(row->cells, 0, sizeof(*row->cells)*cells_per_row)
883 Вызывает syms_memzero_struct(&row->cfa_cell)
```

<a id="sym-1579506"></a>

## syms_unwind_elf_x64__row_copy

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 887 · function

```
SYMS_API void syms_unwind_elf_x64__row_copy(SYMS_DwCFIRow * dst,SYMS_DwCFIRow * src,SYMS_U64 cells_per_row)
```

AST · строки 887–890

```
888 Вызывает syms_memmove(dst->cells, src->cells, sizeof(*src->cells)*cells_per_row)
889 Записывает в dst->cfa_cell значение src->cfa_cell
```

<a id="sym-1579507"></a>

## syms_unwind_elf_x64__machine_run_to_ip

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.c, строка 894 · function

```
SYMS_API SYMS_B32 syms_unwind_elf_x64__machine_run_to_ip(void * base,SYMS_U64Range range,SYMS_DwCFIMachine * machine,SYMS_U64 target_ip,SYMS_DwCFIRow * row)
```

AST · строки 894–1327

```
896 Вызывает SYMS_LogOpen(SYMS_LogFeature_DwarfCFIDecode, 0, log)
898 Объявляет — SYMS_B32 result = syms_false;
901 Объявляет — SYMS_DwCIEUnpacked *cie = machine->cie;
902 Объявляет — SYMS_DwEhPtrCtx *ptr_ctx = machine->ptr_ctx;
903 Объявляет — SYMS_U64 cells_per_row = machine->cells_per_row;
904 Объявляет — SYMS_DwCFIRow *initial_row = machine->initial_row;
907 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
908 Объявляет — SYMS_DwCFIRow *stack = 0;
909 Объявляет — SYMS_DwCFIRow *free_rows = 0;
912 Если (initial_row != 0)
913   Вызывает syms_unwind_elf_x64__row_copy(row, initial_row, cells_per_row)
915 Иначе
916   Вызывает syms_unwind_elf_x64__row_zero(row, cells_per_row)
918 Объявляет — SYMS_U64 table_ip = machine->fde_ip;
921 Ветка препроцессора — #if SYMS_ENABLE_DEV_LOG
922   Если (initial_row == 0)
923     Вызывает SYMS_Log("CFA decode INIT:\n")
925   Иначе
926     Вызывает SYMS_Log("CFA decode MAIN:\n")
928   Вызывает SYMS_Log("CFA row ip: %llx\n", table_ip)
932 Объявляет — SYMS_U64 cfi_off = 0;
933 Цикл — for (;;)
935   Объявляет — SYMS_DwCFA opcode = 0;
936   Объявляет — SYMS_U64 operand0 = 0;
937   Объявляет — SYMS_U64 operand1 = 0;
938   Объявляет — SYMS_U64 operand2 = 0;
939   Объявляет — SYMS_DwCFAControlBits control_bits = 0;
942   Если (!syms_based_range_read(base, range, cfi_off, 1, &opcode))
943     Записывает в result значение syms_true
944     Переходит к метке — goto done;
946   Если ((opcode & SYMS_DwCFAMask_HI_OPCODE) != 0)
947     Записывает в operand0 значение (opcode & SYMS_DwCFAMask_OPERAND)
948     Записывает в opcode значение (opcode & SYMS_DwCFAMask_HI_OPCODE)
949     Записывает в control_bits значение syms_unwind_elf__cfa_control_bits_kind2[opcode >> 6]
951   Иначе
952     Если (opcode < SYMS_DwCFADetail_OPL_KIND1)
953       Записывает в control_bits значение syms_unwind_elf__cfa_control_bits_kind1[opcode]
958   Объявляет — SYMS_U64 decode_cursor = cfi_off + 1;
961   Объявляет — SYMS_U64 o[2];
962   Объявляет — SYMS_DwCFADecode dec[2] = {0};
963   Записывает в dec[0] значение (control_bits & 0xF)
964   Записывает в dec[1] значение ((control_bits >> 4) & 0xF)
967   Объявляет — SYMS_U64 *out = o;
968   Цикл — for (SYMS_U64 i = 0; i < 2; i += 1, out += 1)
969     Объявляет — SYMS_DwCFADecode d = dec[i];
970     Объявляет — SYMS_U64 o_size = 0;
971     Выбор ветви — switch (d)
972       Ветка 0
974         Записывает в *out значение 0
975         Выходит из ближайшего цикла или switch — break;
976       Ветка default
978         Если (d <= 8)
979           Вызывает syms_based_range_read(base, range, decode_cursor, d, out)
980           Записывает в o_size значение d
982         Выходит из ближайшего цикла или switch — break;
983       Ветка SYMS_DwCFADecode_ADDRESS
985         Записывает в o_size значение syms_unwind_elf_x64__parse_pointer(base, range, ptr_ctx, cie->addr_encoding, decode_cursor, out)
986         Выходит из ближайшего цикла или switch — break;
987       Ветка SYMS_DwCFADecode_ULEB128
989         Записывает в o_size значение syms_based_range_read_uleb128(base, range, decode_cursor, out)
990         Выходит из ближайшего цикла или switch — break;
991       Ветка SYMS_DwCFADecode_SLEB128
993         Записывает в o_size значение syms_based_range_read_sleb128(base, range, decode_cursor, (SYMS_S64*)out)
994         Выходит из ближайшего цикла или switch — break;
996     Обновляет decode_cursor операцией += с o_size
1000   Записывает в operand1 значение o[0]
1001   Записывает в operand2 значение o[1]
1003   Объявляет — SYMS_U64 after_decode_off = decode_cursor;
1006   Если (control_bits & SYMS_DwCFAControlBits_IS_REG_0)
1007     Если (operand0 >= cells_per_row)
1008       Переходит к метке — goto done;
1011   Если (control_bits & SYMS_DwCFAControlBits_IS_REG_1)
1012     Если (operand1 >= cells_per_row)
1013       Переходит к метке — goto done;
1016   Если (control_bits & SYMS_DwCFAControlBits_IS_REG_2)
1017     Если (operand2 >= cells_per_row)
1018       Переходит к метке — goto done;
1023   Ветка препроцессора — #if SYMS_ENABLE_DEV_LOG
1025     Объявляет — SYMS_String8 opstring = syms_string_from_enum_value(SYMS_DwCFA, opcode);
1026     Вызывает SYMS_Log("%.*s %llx %llx %llx\n", syms_expand_string(opstring), operand0, operand1, operand2)
1031   Объявляет — SYMS_U64 new_table_ip = table_ip;
1034   Объявляет — SYMS_U64 step_cursor = after_decode_off;
1035   Выбор ветви — switch (opcode)
1036     Ветка default
1036       Переходит к метке — goto done;
1037     Ветка SYMS_DwCFA_NOP
1037       Выходит из ближайшего цикла или switch — break;
1042     Ветка SYMS_DwCFA_SET_LOC
1044       Записывает в new_table_ip значение operand1
1045       Выходит из ближайшего цикла или switch — break;
1046     Ветка SYMS_DwCFA_ADVANCE_LOC
1048       Записывает в new_table_ip значение table_ip + operand0*cie->code_align_factor
1049       Выходит из ближайшего цикла или switch — break;
1050     Ветка SYMS_DwCFA_ADVANCE_LOC1
1050     Ветка SYMS_DwCFA_ADVANCE_LOC2
1050     Ветка SYMS_DwCFA_ADVANCE_LOC4
1052       Объявляет — SYMS_U64 advance = operand1*cie->code_align_factor;
1053       Записывает в new_table_ip значение table_ip + advance
1054       Выходит из ближайшего цикла или switch — break;
1059     Ветка SYMS_DwCFA_DEF_CFA
1061       Записывает в row->cfa_cell.rule значение SYMS_DwCFICFARule_REGOFF
1062       Записывает в row->cfa_cell.reg_idx значение operand1
1063       Записывает в row->cfa_cell.offset значение operand2
1064       Выходит из ближайшего цикла или switch — break;
1066     Ветка SYMS_DwCFA_DEF_CFA_SF
1068       Записывает в row->cfa_cell.rule значение SYMS_DwCFICFARule_REGOFF
1069       Записывает в row->cfa_cell.reg_idx значение operand1
1070       Записывает в row->cfa_cell.offset значение ((SYMS_S64)operand2)*cie->data_align_factor
1071       Выходит из ближайшего цикла или switch — break;
1073     Ветка SYMS_DwCFA_DEF_CFA_REGISTER
1076       Если (row->cfa_cell.rule != SYMS_DwCFICFARule_REGOFF)
1077         Переходит к метке — goto done;
1080       Записывает в row->cfa_cell.reg_idx значение operand1
1081       Выходит из ближайшего цикла или switch — break;
1083     Ветка SYMS_DwCFA_DEF_CFA_OFFSET
1086       Если (row->cfa_cell.rule != SYMS_DwCFICFARule_REGOFF)
1087         Переходит к метке — goto done;
1090       Записывает в row->cfa_cell.offset значение operand1
1091       Выходит из ближайшего цикла или switch — break;
1093     Ветка SYMS_DwCFA_DEF_CFA_OFFSET_SF
1096       Если (row->cfa_cell.rule != SYMS_DwCFICFARule_REGOFF)
1097         Переходит к метке — goto done;
1100       Записывает в row->cfa_cell.offset значение ((SYMS_S64)operand1)*cie->data_align_factor
1101       Выходит из ближайшего цикла или switch — break;
1103     Ветка SYMS_DwCFA_DEF_CFA_EXPR
1106       Объявляет — SYMS_U64 expr_first = range.min + after_decode_off;
1107       Объявляет — SYMS_U64 expr_size = operand1;
1108       Обновляет step_cursor операцией += с expr_size
1111       Записывает в row->cfa_cell.rule значение SYMS_DwCFICFARule_EXPR
1112       Записывает в row->cfa_cell.expr.min значение expr_first
1113       Записывает в row->cfa_cell.expr.max значение expr_first + expr_size
1114       Выходит из ближайшего цикла или switch — break;
1119     Ветка SYMS_DwCFA_UNDEFINED
1121       Записывает в row->cells[operand1].rule значение SYMS_DwCFIRegisterRule_UNDEFINED
1122       Выходит из ближайшего цикла или switch — break;
1124     Ветка SYMS_DwCFA_SAME_VALUE
1126       Записывает в row->cells[operand1].rule значение SYMS_DwCFIRegisterRule_SAME_VALUE
1127       Выходит из ближайшего цикла или switch — break;
1129     Ветка SYMS_DwCFA_OFFSET
1131       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand0];
1132       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_OFFSET
1133       Записывает в cell->n значение operand1*cie->data_align_factor
1134       Выходит из ближайшего цикла или switch — break;
1136     Ветка SYMS_DwCFA_OFFSET_EXT
1138       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1139       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_OFFSET
1140       Записывает в cell->n значение operand2*cie->data_align_factor
1141       Выходит из ближайшего цикла или switch — break;
1143     Ветка SYMS_DwCFA_OFFSET_EXT_SF
1145       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1146       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_OFFSET
1147       Записывает в cell->n значение ((SYMS_S64)operand2)*cie->data_align_factor
1148       Выходит из ближайшего цикла или switch — break;
1150     Ветка SYMS_DwCFA_VAL_OFFSET
1152       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1153       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_VAL_OFFSET
1154       Записывает в cell->n значение operand2*cie->data_align_factor
1155       Выходит из ближайшего цикла или switch — break;
1157     Ветка SYMS_DwCFA_VAL_OFFSET_SF
1159       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1160       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_VAL_OFFSET
1161       Записывает в cell->n значение ((SYMS_S64)operand2)*cie->data_align_factor
1162       Выходит из ближайшего цикла или switch — break;
1164     Ветка SYMS_DwCFA_REGISTER
1166       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1167       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_REGISTER
1168       Записывает в cell->n значение operand2
1169       Выходит из ближайшего цикла или switch — break;
1171     Ветка SYMS_DwCFA_EXPR
1174       Объявляет — SYMS_U64 expr_first = range.min + after_decode_off;
1175       Объявляет — SYMS_U64 expr_size = operand2;
1176       Обновляет step_cursor операцией += с expr_size
1179       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1180       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_EXPRESSION
1181       Записывает в cell->expr.min значение expr_first
1182       Записывает в cell->expr.max значение expr_first + expr_size
1183       Выходит из ближайшего цикла или switch — break;
1185     Ветка SYMS_DwCFA_VAL_EXPR
1188       Объявляет — SYMS_U64 expr_first = range.min + after_decode_off;
1189       Объявляет — SYMS_U64 expr_size = operand2;
1190       Обновляет step_cursor операцией += с expr_size
1193       Объявляет — SYMS_DwCFICell *cell = &row->cells[operand1];
1194       Записывает в cell->rule значение SYMS_DwCFIRegisterRule_VAL_EXPRESSION
1195       Записывает в cell->expr.min значение expr_first
1196       Записывает в cell->expr.max значение expr_first + expr_size
1197       Выходит из ближайшего цикла или switch — break;
1199     Ветка SYMS_DwCFA_RESTORE
1202       Если (initial_row == 0)
1203         Переходит к метке — goto done;
1206       Записывает в row->cells[operand0] значение initial_row->cells[operand0]
1207       Выходит из ближайшего цикла или switch — break;
1209     Ветка SYMS_DwCFA_RESTORE_EXT
1212       Если (initial_row == 0)
1213         Переходит к метке — goto done;
1216       Записывает в row->cells[operand1] значение initial_row->cells[operand1]
1217       Выходит из ближайшего цикла или switch — break;
1222     Ветка SYMS_DwCFA_REMEMBER_STATE
1224       Объявляет — SYMS_DwCFIRow *stack_row = free_rows;
1225       Если (stack_row != 0)
1226         Вызывает SYMS_StackPop(free_rows)
1228       Иначе
1229         Записывает в stack_row значение syms_unwind_elf_x64__row_alloc(scratch.arena, cells_per_row)
1231       Вызывает syms_unwind_elf_x64__row_copy(stack_row, row, cells_per_row)
1232       Вызывает SYMS_StackPush(stack, stack_row)
1233       Выходит из ближайшего цикла или switch — break;
1235     Ветка SYMS_DwCFA_RESTORE_STATE
1237       Если (stack != 0)
1238         Объявляет — SYMS_DwCFIRow *stack_row = stack;
1239         Вызывает SYMS_StackPop(stack)
1240         Вызывает syms_unwind_elf_x64__row_copy(row, stack_row, cells_per_row)
1241         Вызывает SYMS_StackPush(free_rows, stack_row)
1243       Иначе
1244         Вызывает syms_unwind_elf_x64__row_zero(row, cells_per_row)
1246       Выходит из ближайшего цикла или switch — break;
1250   Если (control_bits & SYMS_DwCFAControlBits_NEW_ROW)
1252     Если (new_table_ip <= table_ip)
1253       Переходит к метке — goto done;
1256     Если (table_ip <= target_ip && target_ip < new_table_ip)
1257       Записывает в result значение syms_true
1258       Переходит к метке — goto done;
1261     Записывает в table_ip значение new_table_ip
1263     Вызывает SYMS_Log("CFA row ip: %llx\n", table_ip)
1267   Записывает в cfi_off значение step_cursor
1269 Операция — done:;
1272 Ветка препроцессора — #if SYMS_ENABLE_DEV_LOG
1274   Выбор ветви — switch (row->cfa_cell.rule)
1275     Ветка SYMS_DwCFICFARule_REGOFF
1277       Вызывает SYMS_Log("CFA:(%llu, %lld); ", row->cfa_cell.reg_idx, row->cfa_cell.offset)
1278       Выходит из ближайшего цикла или switch — break;
1279     Ветка SYMS_DwCFICFARule_EXPR
1281       Вызывает SYMS_Log("CFA:EXPR; ")
1282       Выходит из ближайшего цикла или switch — break;
1284   Объявляет — SYMS_DwCFICell *cell = row->cells;
1285   Цикл — for (SYMS_U64 i = 0; i < cells_per_row; i += 1, cell += 1)
1286     Вызывает SYMS_Log("[%llu]:", i)
1287     Выбор ветви — switch (cell->rule)
1288       Ветка SYMS_DwCFIRegisterRule_UNDEFINED
1290         Вызывает SYMS_Log("UNDEFINED ")
1291         Выходит из ближайшего цикла или switch — break;
1292       Ветка SYMS_DwCFIRegisterRule_SAME_VALUE
1294         Вызывает SYMS_Log("SAME_VALUE ")
1295         Выходит из ближайшего цикла или switch — break;
1296       Ветка SYMS_DwCFIRegisterRule_OFFSET
1298         Вызывает SYMS_Log("[CFA+0x%llx] ", cell->n)
1299         Выходит из ближайшего цикла или switch — break;
1300       Ветка SYMS_DwCFIRegisterRule_VAL_OFFSET
1302         Вызывает SYMS_Log("(CFA+0x%llx) ", cell->n)
1303         Выходит из ближайшего цикла или switch — break;
1304       Ветка SYMS_DwCFIRegisterRule_REGISTER
1306         Вызывает SYMS_Log("R[%lld] ", cell->n)
1307         Выходит из ближайшего цикла или switch — break;
1308       Ветка SYMS_DwCFIRegisterRule_EXPRESSION
1310         Вызывает SYMS_Log("EXPRESSION ")
1311         Выходит из ближайшего цикла или switch — break;
1312       Ветка SYMS_DwCFIRegisterRule_VAL_EXPRESSION
1314         Вызывает SYMS_Log("VAL_EXPRESSION ")
1315         Выходит из ближайшего цикла или switch — break;
1318   Вызывает SYMS_Log("\n")
1322 Вызывает syms_release_scratch(scratch)
1324 Вызывает SYMS_LogClose(log)
1326 Возвращает (result)
```

<a id="sym-1579508"></a>

## syms_unwind_elf_x64

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 168 · prototype

```
SYMS_API SYMS_UnwindResult syms_unwind_elf_x64(SYMS_String8 bin_data,SYMS_ElfBinAccel * bin,SYMS_U64 bin_base,SYMS_MemoryView * memview,SYMS_U64 stack_pointer,SYMS_DwRegsX64 * regs_in_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579509"></a>

## syms_unwind_elf_x64__apply_rules

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 172 · prototype

```
SYMS_API SYMS_UnwindResult syms_unwind_elf_x64__apply_rules(SYMS_String8 bin_data,SYMS_DwCFIRow * row,SYMS_U64 text_base_vaddr,SYMS_MemoryView * memview,SYMS_U64 stack_pointer,SYMS_DwRegsX64 * regs_in_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579510"></a>

## syms_unwind_elf_x64__init

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 180 · prototype

```
SYMS_API void syms_unwind_elf_x64__init(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-1580.md#sym-1579492)

<a id="sym-1579511"></a>

## syms_unwind_elf_x64__parse_pointer

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 182 · prototype

```
SYMS_API SYMS_U64 syms_unwind_elf_x64__parse_pointer(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_DwEhPtrEnc ptr_enc,SYMS_U64 off,SYMS_U64 * ptr_out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 618](symbols-1580.md#sym-1579497)

<a id="sym-1579512"></a>

## syms_unwind_elf_x64__eh_frame_parse_cie

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 187 · prototype

```
SYMS_API void syms_unwind_elf_x64__eh_frame_parse_cie(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 off,SYMS_DwCIEUnpacked * cie_out)
```

Комментарий исходника

```
- eh_frame parsing
```

<a id="sym-1579513"></a>

## syms_unwind_elf_x64__eh_frame_parse_fde

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 189 · prototype

```
SYMS_API void syms_unwind_elf_x64__eh_frame_parse_fde(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_DwCIEUnpacked * parent_cie,SYMS_U64 off,SYMS_DwFDEUnpacked * fde_out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 716](symbols-1580.md#sym-1579498) · [строка 838](symbols-1580.md#sym-1579500)

<a id="sym-1579514"></a>

## syms_unwind_elf_x64__eh_frame_cfi_from_ip__sloppy

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 193 · prototype

```
SYMS_API SYMS_DwCFIRecords syms_unwind_elf_x64__eh_frame_cfi_from_ip__sloppy(void * base,SYMS_U64Range range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 ip_voff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579515"></a>

## syms_unwind_elf_x64__eh_frame_hdr_from_ip

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 196 · prototype

```
SYMS_API SYMS_DwCFIRecords syms_unwind_elf_x64__eh_frame_hdr_from_ip(void * base,SYMS_U64Range eh_frame_hdr_range,SYMS_U64Range eh_frame_range,SYMS_DwEhPtrCtx * ptr_ctx,SYMS_U64 ip_voff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579516"></a>

## syms_unwind_elf_x64__machine_make

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 204 · prototype

```
SYMS_API SYMS_DwCFIMachine syms_unwind_elf_x64__machine_make(SYMS_U64 cells_per_row,SYMS_DwCIEUnpacked * cie,SYMS_DwEhPtrCtx * ptr_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579517"></a>

## syms_unwind_elf_x64__machine_equip_initial_row

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 206 · prototype

```
SYMS_API void syms_unwind_elf_x64__machine_equip_initial_row(SYMS_DwCFIMachine * machine,SYMS_DwCFIRow * initial_row)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 118](symbols-1580.md#sym-1579492)

<a id="sym-1579518"></a>

## syms_unwind_elf_x64__machine_equip_fde_ip

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 208 · prototype

```
SYMS_API void syms_unwind_elf_x64__machine_equip_fde_ip(SYMS_DwCFIMachine * machine,SYMS_U64 fde_ip)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1580.md#sym-1579492)

<a id="sym-1579519"></a>

## syms_unwind_elf_x64__row_alloc

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 211 · prototype

```
SYMS_API SYMS_DwCFIRow * syms_unwind_elf_x64__row_alloc(SYMS_Arena * arena,SYMS_U64 cells_per_row)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579520"></a>

## syms_unwind_elf_x64__row_zero

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 212 · prototype

```
SYMS_API void syms_unwind_elf_x64__row_zero(SYMS_DwCFIRow * row,SYMS_U64 cells_per_row)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 916](symbols-1580.md#sym-1579507)

<a id="sym-1579521"></a>

## syms_unwind_elf_x64__row_copy

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 213 · prototype

```
SYMS_API void syms_unwind_elf_x64__row_copy(SYMS_DwCFIRow * dst,SYMS_DwCFIRow * src,SYMS_U64 cells_per_row)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 913](symbols-1580.md#sym-1579507)

<a id="sym-1579522"></a>

## syms_unwind_elf_x64__machine_run_to_ip

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_elf_x64.h, строка 216 · prototype

```
SYMS_API SYMS_B32 syms_unwind_elf_x64__machine_run_to_ip(void * base,SYMS_U64Range range,SYMS_DwCFIMachine * machine,SYMS_U64 target_ip,SYMS_DwCFIRow * row_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579523"></a>

## syms_unwind_pe_x64

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.c, строка 10 · function

```
SYMS_API SYMS_UnwindResult syms_unwind_pe_x64(SYMS_String8 data,SYMS_PeBinAccel * bin,SYMS_U64 bin_base,SYMS_MemoryView * memview,SYMS_RegX64 * regs)
```

AST · строки 10–359

```
12 Объявляет — SYMS_UnwindResult result = {0};
13 Объявляет — SYMS_U64 missed_read_addr = 0;
16 Объявляет — SYMS_U64 ip_voff = regs->rip.u64 - bin_base;
19 Объявляет — SYMS_PeIntelPdata *initial_pdata = 0;
21 Объявляет — SYMS_U64 initial_pdata_off = syms_pe_binary_search_intel_pdata(data, bin, ip_voff);
22 Если (initial_pdata_off != 0)
23   Записывает в initial_pdata значение (SYMS_PeIntelPdata*)(data.str + initial_pdata_off)
28 Если (initial_pdata == 0)
30   Объявляет — SYMS_U64 sp = regs->rsp.u64;
31   Объявляет — SYMS_U64 new_ip = 0;
32   Если (!syms_memory_view_read_struct(memview, sp, &new_ip))
33     Записывает в missed_read_addr значение sp
34     Переходит к метке — goto error_out;
38   Объявляет — SYMS_U64 new_sp = sp + 8;
41   Записывает в regs->rip.u64 значение new_ip
42   Записывает в regs->rsp.u64 значение new_sp
46 Иначе
48   Объявляет — SYMS_B32 did_epilog_unwind = syms_false;
49   Если (syms_unwind_pe_x64__voff_is_in_epilog(data, bin, ip_voff, initial_pdata))
50     Записывает в result значение syms_unwind_pe_x64__epilog(data, bin, bin_base, memview, regs)
51     Записывает в did_epilog_unwind значение syms_true
55   Если (!did_epilog_unwind)
56     Объявляет — SYMS_B32 did_machframe = syms_false;
59     Объявляет — SYMS_Reg64 *frame_reg = 0;
60     Объявляет — SYMS_U64 frame_off = 0;
63     Объявляет — SYMS_U64 unwind_info_off = initial_pdata->voff_unwind_info;
64     Объявляет — SYMS_UnwindPeInfo *unwind_info = (SYMS_UnwindPeInfo*)(syms_pe_ptr_from_voff(data, bin, unwind_info_off));
66     Объявляет — SYMS_U32 frame_reg_id = SYMS_UnwindPeInfo_RegFromFrame(unwind_info->frame);
67     Объявляет — SYMS_U64 frame_off_val = SYMS_UnwindPeInfo_OffFromFrame(unwind_info->frame);
69     Если (frame_reg_id != 0)
70       Записывает в frame_reg значение syms_unwind_pe_x64__gpr_reg(regs, frame_reg_id)
73     Записывает в frame_off значение frame_off_val
76     Объявляет — SYMS_PeIntelPdata *pdata = initial_pdata;
77     Цикл — for (;;)
79       Объявляет — SYMS_U64 unwind_info_off = pdata->voff_unwind_info;
80       Объявляет — SYMS_UnwindPeInfo *unwind_info = (SYMS_UnwindPeInfo*)(syms_pe_ptr_from_voff(data, bin, unwind_info_off));
81       Объявляет — SYMS_UnwindPeCode *unwind_codes = (SYMS_UnwindPeCode*)(unwind_info + 1);
84       Объявляет — SYMS_U64 frame_base = regs->rsp.u64;
85       Если (frame_reg != 0)
86         Объявляет — SYMS_U64 raw_frame_base = frame_reg->u64;
87         Объявляет — SYMS_U64 adjusted_frame_base = raw_frame_base - frame_off*16;
88         Если (adjusted_frame_base < raw_frame_base)
89           Записывает в frame_base значение adjusted_frame_base
91         Иначе
92           Записывает в frame_base значение 0
97       Объявляет — SYMS_UnwindPeCode *code_ptr = unwind_codes;
98       Объявляет — SYMS_UnwindPeCode *code_opl = unwind_codes + unwind_info->codes_num;
99       Цикл — for (SYMS_UnwindPeCode *next_code_ptr = 0; code_ptr < code_opl; code_ptr = next_code_ptr)
101         Объявляет — SYMS_U32 op_code = SYMS_UnwindPeCode_CodeFromFlags(code_ptr->flags);
102         Объявляет — SYMS_U32 op_info = SYMS_UnwindPeCode_InfoFromFlags(code_ptr->flags);
105         Объявляет — SYMS_U32 slot_count = syms_unwind_pe_x64__slot_count_from_op_code(op_code);
106         Если (op_code == SYMS_UnwindPeOpCode_ALLOC_LARGE && op_info == 1)
107           Обновляет slot_count операцией += с 1
111         Если (slot_count == 0 || code_ptr + slot_count > code_opl)
112           Записывает в result.dead значение syms_true
113           Переходит к метке — goto end_xdata_unwind;
117         Записывает в next_code_ptr значение code_ptr + slot_count
120         Объявляет — SYMS_U64 code_voff = pdata->voff_first + code_ptr->off_in_prolog;
121         Если (code_voff <= ip_voff)
122           Выбор ветви — switch (op_code)
123             Ветка SYMS_UnwindPeOpCode_PUSH_NONVOL
126               Объявляет — SYMS_U64 sp = regs->rsp.u64;
127               Объявляет — SYMS_U64 value = 0;
128               Если (!syms_memory_view_read_struct(memview, sp, &value))
129                 Записывает в missed_read_addr значение sp
130                 Переходит к метке — goto error_out;
134               Объявляет — SYMS_U64 new_sp = sp + 8;
137               Объявляет — SYMS_Reg64 *reg = syms_unwind_pe_x64__gpr_reg(regs, op_info);
138               Записывает в reg->u64 значение value
139               Записывает в regs->rsp.u64 значение new_sp
140               Выходит из ближайшего цикла или switch — break;
142             Ветка SYMS_UnwindPeOpCode_ALLOC_LARGE
145               Объявляет — SYMS_U64 size = 0;
146               Если (op_info == 0)
147                 Записывает в size значение code_ptr[1].u16*8
149               Иначе
149                 Если (op_info == 1)
150                   Записывает в size значение code_ptr[1].u16 + ((SYMS_U32)code_ptr[2].u16 << 16)
152                 Иначе
153                   Записывает в result.dead значение syms_true
154                   Переходит к метке — goto end_xdata_unwind;
158               Объявляет — SYMS_U64 sp = regs->rsp.u64;
159               Объявляет — SYMS_U64 new_sp = sp + size;
162               Записывает в regs->rsp.u64 значение new_sp
163               Выходит из ближайшего цикла или switch — break;
165             Ветка SYMS_UnwindPeOpCode_ALLOC_SMALL
168               Обновляет regs->rsp.u64 операцией += с op_info*8 + 8
169               Выходит из ближайшего цикла или switch — break;
171             Ветка SYMS_UnwindPeOpCode_SET_FPREG
174               Записывает в regs->rsp.u64 значение frame_base
175               Выходит из ближайшего цикла или switch — break;
177             Ветка SYMS_UnwindPeOpCode_SAVE_NONVOL
180               Объявляет — SYMS_U64 off = code_ptr[1].u16*8;
181               Объявляет — SYMS_U64 addr = frame_base + off;
182               Объявляет — SYMS_U64 value = 0;
183               Если (!syms_memory_view_read_struct(memview, addr, &value))
184                 Записывает в missed_read_addr значение addr
185                 Переходит к метке — goto error_out;
189               Объявляет — SYMS_Reg64 *reg = syms_unwind_pe_x64__gpr_reg(regs, op_info);
190               Записывает в reg->u64 значение value
191               Выходит из ближайшего цикла или switch — break;
193             Ветка SYMS_UnwindPeOpCode_SAVE_NONVOL_FAR
196               Объявляет — SYMS_U64 off = code_ptr[1].u16 + ((SYMS_U32)code_ptr[2].u16 << 16);
197               Объявляет — SYMS_U64 addr = frame_base + off;
198               Объявляет — SYMS_U64 value = 0;
199               Если (!syms_memory_view_read_struct(memview, addr, &value))
200                 Записывает в missed_read_addr значение addr
201                 Переходит к метке — goto error_out;
205               Объявляет — SYMS_Reg64 *reg = syms_unwind_pe_x64__gpr_reg(regs, op_info);
206               Записывает в reg->u64 значение value
207               Выходит из ближайшего цикла или switch — break;
209             Ветка SYMS_UnwindPeOpCode_EPILOG
214               Записывает в result.dead значение syms_true
216               Выходит из ближайшего цикла или switch — break;
218             Ветка SYMS_UnwindPeOpCode_SPARE_CODE
220               Вызывает SYMS_ASSERT(!"Hit me!")
222               Выходит из ближайшего цикла или switch — break;
224             Ветка SYMS_UnwindPeOpCode_SAVE_XMM128
227               Объявляет — SYMS_U8 buf[16];
228               Объявляет — SYMS_U64 off = code_ptr[1].u16*16;
229               Объявляет — SYMS_U64 addr = frame_base + off;
230               Если (!syms_memory_view_read(memview, addr, 16, buf))
231                 Записывает в missed_read_addr значение addr
232                 Переходит к метке — goto error_out;
236               Объявляет — void *xmm_reg = (&regs->ymm0) + op_info;
237               Вызывает syms_memmove(xmm_reg, buf, sizeof(buf))
238               Выходит из ближайшего цикла или switch — break;
240             Ветка SYMS_UnwindPeOpCode_SAVE_XMM128_FAR
243               Объявляет — SYMS_U8 buf[16];
244               Объявляет — SYMS_U64 off = code_ptr[1].u16 + ((SYMS_U32)code_ptr[2].u16 << 16);
245               Объявляет — SYMS_U64 addr = frame_base + off;
246               Если (!syms_memory_view_read(memview, addr, 16, buf))
247                 Записывает в missed_read_addr значение addr
248                 Переходит к метке — goto error_out;
252               Объявляет — void *xmm_reg = (&regs->ymm0) + op_info;
253               Вызывает syms_memmove(xmm_reg, buf, sizeof(buf))
254               Выходит из ближайшего цикла или switch — break;
256             Ветка SYMS_UnwindPeOpCode_PUSH_MACHFRAME
262               Если (op_info > 1)
263                 Записывает в result.dead значение syms_true
264                 Переходит к метке — goto end_xdata_unwind;
268               Объявляет — SYMS_U64 sp_og = regs->rsp.u64;
269               Объявляет — SYMS_U64 sp_adj = sp_og;
270               Если (op_info == 1)
271                 Обновляет sp_adj операцией += с 8
274               Объявляет — SYMS_U64 ip_value = 0;
275               Если (!syms_memory_view_read_struct(memview, sp_adj, &ip_value))
276                 Записывает в missed_read_addr значение sp_adj
277                 Переходит к метке — goto error_out;
280               Объявляет — SYMS_U64 sp_after_ip = sp_adj + 8;
281               Объявляет — SYMS_U16 ss_value = 0;
282               Если (!syms_memory_view_read_struct(memview, sp_after_ip, &ss_value))
283                 Записывает в missed_read_addr значение sp_after_ip
284                 Переходит к метке — goto error_out;
287               Объявляет — SYMS_U64 sp_after_ss = sp_after_ip + 8;
288               Объявляет — SYMS_U64 rflags_value = 0;
289               Если (!syms_memory_view_read_struct(memview, sp_after_ss, &rflags_value))
290                 Записывает в missed_read_addr значение sp_after_ss
291                 Переходит к метке — goto error_out;
294               Объявляет — SYMS_U64 sp_after_rflags = sp_after_ss + 8;
295               Объявляет — SYMS_U64 sp_value = 0;
296               Если (!syms_memory_view_read_struct(memview, sp_after_rflags, &sp_value))
297                 Записывает в missed_read_addr значение sp_after_rflags
298                 Переходит к метке — goto error_out;
302               Записывает в regs->rip.u64 значение ip_value
303               Записывает в regs->ss.u16 значение ss_value
304               Записывает в regs->rflags.u64 значение rflags_value
305               Записывает в regs->rsp.u64 значение sp_value
308               Записывает в did_machframe значение syms_true
309               Выходит из ближайшего цикла или switch — break;
315       Объявляет — SYMS_U32 flags = SYMS_UnwindPeInfo_FlagsFromHeader(unwind_info->header);
316       Если (!(flags & SYMS_UnwindPeInfoFlag_CHAINED))
317         Выходит из ближайшего цикла или switch — break;
320       Объявляет — SYMS_U64 code_count_rounded = SYMS_AlignPow2(unwind_info->codes_num, 2);
321       Объявляет — SYMS_U64 code_size = code_count_rounded*sizeof(SYMS_UnwindPeCode);
322       Объявляет — SYMS_U64 chained_pdata_off = unwind_info_off + sizeof(SYMS_UnwindPeInfo) + code_size;
324       Записывает в pdata значение (SYMS_PeIntelPdata*)syms_pe_ptr_from_voff(data, bin, chained_pdata_off)
327     Если (!did_machframe)
328       Объявляет — SYMS_U64 sp = regs->rsp.u64;
329       Объявляет — SYMS_U64 new_ip = 0;
330       Если (!syms_memory_view_read_struct(memview, sp, &new_ip))
331         Записывает в missed_read_addr значение sp
332         Переходит к метке — goto error_out;
336       Объявляет — SYMS_U64 new_sp = sp + 8;
339       Записывает в regs->rip.u64 значение new_ip
340       Записывает в regs->rsp.u64 значение new_sp
343     Операция — end_xdata_unwind:;
347 Операция — error_out:;
349 Если (missed_read_addr != 0)
350   Вызывает SYMS_Log("Memory read miss: 0x%llx\n", missed_read_addr)
351   Вызывает syms_unwind_result_missed_read(&result, missed_read_addr)
354 Если (!result.dead)
355   Записывает в result.stack_pointer значение regs->rsp.u64
358 Возвращает (result)
```

<a id="sym-1579524"></a>

## syms_unwind_pe_x64__epilog

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.c, строка 362 · function

```
SYMS_API SYMS_UnwindResult syms_unwind_pe_x64__epilog(SYMS_String8 bin_data,SYMS_PeBinAccel * bin,SYMS_U64 bin_base,SYMS_MemoryView * memview,SYMS_RegX64 * regs)
```

AST · строки 362–563

```
364 Вызывает SYMS_LogOpen(SYMS_LogFeature_PEEpilog, 0, log)
366 Объявляет — SYMS_UnwindResult result = {0};
367 Объявляет — SYMS_U64 missed_read_addr = 0;
370 Объявляет — SYMS_U64 ip_voff = regs->rip.u64 - bin_base;
371 Объявляет — SYMS_U64 sec_number = syms_pe_sec_number_from_voff(bin_data, bin, ip_voff);
372 Объявляет — SYMS_CoffSectionHeader *sec = syms_pecoff_sec_hdr_from_n(bin_data, bin->section_array_off, sec_number);
373 Объявляет — void* inst_base = syms_pe_ptr_from_sec_number(bin_data, bin, sec_number);
374 Объявляет — SYMS_U64Range inst_range = {0, sec->virt_size};
377 Объявляет — SYMS_B32 keep_parsing = syms_true;
378 Объявляет — SYMS_U64 off = ip_voff - sec->virt_off;
381 Цикл — for (;keep_parsing;)
382   Записывает в keep_parsing значение syms_false
384   Объявляет — SYMS_U8 inst_byte = 0;
385   Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &inst_byte)
386   Обновляет off операцией += с 1
388   Объявляет — SYMS_U8 rex = 0;
389   Если ((inst_byte & 0xF0) == 0x40)
390     Записывает в rex значение inst_byte & 0x0F
391     Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &inst_byte)
392     Обновляет off операцией += с 1
395   Выбор ветви — switch (inst_byte)
397     Ветка 0x58
398     Ветка 0x59
399     Ветка 0x5A
400     Ветка 0x5B
401     Ветка 0x5C
402     Ветка 0x5D
403     Ветка 0x5E
404     Ветка 0x5F
406       Объявляет — SYMS_U64 sp = regs->rsp.u64;
407       Объявляет — SYMS_U64 value = 0;
408       Если (!syms_memory_view_read_struct(memview, sp, &value))
409         Записывает в missed_read_addr значение sp
410         Переходит к метке — goto error_out;
414       Объявляет — SYMS_UnwindPeX64GprReg gpr_reg = (inst_byte - 0x58) + (rex & 1)*8;
415       Объявляет — SYMS_Reg64 *reg = syms_unwind_pe_x64__gpr_reg(regs, gpr_reg);
418       Записывает в keep_parsing значение syms_true
421       Записывает в reg->u64 значение value
422       Записывает в regs->rsp.u64 значение sp + 8
423       Выходит из ближайшего цикла или switch — break;
426     Ветка 0x81
429       Обновляет off операцией += с 1
432       Объявляет — SYMS_S32 imm = 0;
433       Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &imm)
434       Обновляет off операцией += с 4
437       Записывает в keep_parsing значение syms_true
440       Записывает в regs->rsp.u64 значение (SYMS_U64)(regs->rsp.u64 + imm)
441       Выходит из ближайшего цикла или switch — break;
444     Ветка 0x83
447       Обновляет off операцией += с 1
450       Объявляет — SYMS_S8 imm = 0;
451       Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &imm)
452       Обновляет off операцией += с 1
455       Записывает в regs->rsp.u64 значение (SYMS_U64)(regs->rsp.u64 + imm)
456       Записывает в keep_parsing значение syms_true
457       Выходит из ближайшего цикла или switch — break;
460     Ветка 0x8D
463       Объявляет — SYMS_U8 modrm = 0;
464       Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &modrm)
465       Объявляет — SYMS_UnwindPeX64GprReg gpr_reg = (modrm & 7) + (rex & 1)*8;
466       Объявляет — SYMS_Reg64 *reg = syms_unwind_pe_x64__gpr_reg(regs, gpr_reg);
467       Объявляет — SYMS_U64 reg_value = reg->u64;
470       Обновляет off операцией += с 1
472       Объявляет — SYMS_S32 imm = 0;
474       Если ((modrm >> 6) == 1)
475         Объявляет — SYMS_S8 imm8 = 0;
476         Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &imm8)
477         Записывает в imm значение imm8
478         Обновляет off операцией += с 1
482       Иначе
483         Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &imm)
484         Обновляет off операцией += с 4
487       Записывает в regs->rsp.u64 значение (SYMS_U64)(reg_value + imm)
488       Записывает в keep_parsing значение syms_true
489       Выходит из ближайшего цикла или switch — break;
492     Ветка 0xC2
495       Объявляет — SYMS_U64 sp = regs->rsp.u64;
496       Объявляет — SYMS_U64 new_ip = 0;
497       Если (!syms_memory_view_read_struct(memview, sp, &new_ip))
498         Записывает в missed_read_addr значение sp
499         Переходит к метке — goto error_out;
503       Объявляет — SYMS_U16 imm = 0;
504       Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &imm)
505       Объявляет — SYMS_U64 new_sp = sp + 8 + imm;
508       Записывает в regs->rip.u64 значение new_ip
509       Записывает в regs->rsp.u64 значение new_sp
510       Выходит из ближайшего цикла или switch — break;
513     Ветка 0xF3
515       Вызывает SYMS_ASSERT(!"Hit me!")
517     Ветка 0xC3
520       Объявляет — SYMS_U64 sp = regs->rsp.u64;
521       Объявляет — SYMS_U64 new_ip = 0;
522       Если (!syms_memory_view_read_struct(memview, sp, &new_ip))
523         Записывает в missed_read_addr значение sp
524         Переходит к метке — goto error_out;
528       Объявляет — SYMS_U64 new_sp = sp + 8;
531       Записывает в regs->rip.u64 значение new_ip
532       Записывает в regs->rsp.u64 значение new_sp
533       Выходит из ближайшего цикла или switch — break;
536     Ветка 0xE9
538       Вызывает SYMS_ASSERT(!"Hit Me")
541       Выходит из ближайшего цикла или switch — break;
544     Ветка 0xEB
546       Вызывает SYMS_ASSERT(!"Hit Me")
549       Выходит из ближайшего цикла или switch — break;
553 Операция — error_out:;
555 Если (missed_read_addr != 0)
556   Вызывает SYMS_Log("Memory read miss: 0x%llx\n", missed_read_addr)
557   Вызывает syms_unwind_result_missed_read(&result, missed_read_addr)
560 Вызывает SYMS_LogClose(log)
562 Возвращает (result)
```

<a id="sym-1579525"></a>

## syms_unwind_pe_x64__slot_count_from_op_code

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.c, строка 570 · function

```
SYMS_API SYMS_U32 syms_unwind_pe_x64__slot_count_from_op_code(SYMS_UnwindPeOpCode op_code)
```

AST · строки 570–586

```
571 Объявляет — SYMS_U32 result = 0;
572 Выбор ветви — switch (op_code)
573   Ветка SYMS_UnwindPeOpCode_PUSH_NONVOL
573     Записывает в result значение 1
573     Выходит из ближайшего цикла или switch — break;
574   Ветка SYMS_UnwindPeOpCode_ALLOC_LARGE
574     Записывает в result значение 2
574     Выходит из ближайшего цикла или switch — break;
575   Ветка SYMS_UnwindPeOpCode_ALLOC_SMALL
575     Записывает в result значение 1
575     Выходит из ближайшего цикла или switch — break;
576   Ветка SYMS_UnwindPeOpCode_SET_FPREG
576     Записывает в result значение 1
576     Выходит из ближайшего цикла или switch — break;
577   Ветка SYMS_UnwindPeOpCode_SAVE_NONVOL
577     Записывает в result значение 2
577     Выходит из ближайшего цикла или switch — break;
578   Ветка SYMS_UnwindPeOpCode_SAVE_NONVOL_FAR
578     Записывает в result значение 3
578     Выходит из ближайшего цикла или switch — break;
579   Ветка SYMS_UnwindPeOpCode_EPILOG
579     Записывает в result значение 2
579     Выходит из ближайшего цикла или switch — break;
580   Ветка SYMS_UnwindPeOpCode_SPARE_CODE
580     Записывает в result значение 3
580     Выходит из ближайшего цикла или switch — break;
581   Ветка SYMS_UnwindPeOpCode_SAVE_XMM128
581     Записывает в result значение 2
581     Выходит из ближайшего цикла или switch — break;
582   Ветка SYMS_UnwindPeOpCode_SAVE_XMM128_FAR
582     Записывает в result значение 3
582     Выходит из ближайшего цикла или switch — break;
583   Ветка SYMS_UnwindPeOpCode_PUSH_MACHFRAME
583     Записывает в result значение 1
583     Выходит из ближайшего цикла или switch — break;
585 Возвращает (result)
```

<a id="sym-1579526"></a>

## syms_unwind_pe_x64__voff_is_in_epilog

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.c, строка 589 · function

```
SYMS_API SYMS_B32 syms_unwind_pe_x64__voff_is_in_epilog(SYMS_String8 bin_data,SYMS_PeBinAccel * bin,SYMS_U64 voff,SYMS_PeIntelPdata * final_pdata)
```

AST · строки 589–739

```
599 Объявляет — SYMS_U64 sec_number = syms_pe_sec_number_from_voff(bin_data, bin, voff);
600 Объявляет — SYMS_CoffSectionHeader *sec = syms_pecoff_sec_hdr_from_n(bin_data, bin->section_array_off, sec_number);
601 Объявляет — void* inst_base = syms_pe_ptr_from_sec_number(bin_data, bin, sec_number);
602 Объявляет — SYMS_U64Range inst_range = {0, sec->virt_size};
605 Объявляет — SYMS_B32 is_epilog = syms_false;
606 Объявляет — SYMS_B32 keep_parsing = syms_true;
607 Объявляет — SYMS_U64 off = voff - sec->virt_off;
611 Объявляет — SYMS_U8 inst[4];
612 Если (!syms_based_range_read(inst_base, inst_range, off, 4, inst))
613   Записывает в keep_parsing значение syms_false
615 Иначе
616   Если ((inst[0] & 0xF8) == 0x48)
617     Выбор ветви — switch (inst[1])
619       Ветка 0x81
621         Если (inst[0] == 0x48 && inst[2] == 0xC4)
622           Обновляет off операцией += с 7
624         Иначе
625           Записывает в keep_parsing значение syms_false
627         Выходит из ближайшего цикла или switch — break;
630       Ветка 0x83
632         Если (inst[0] == 0x48 && inst[2] == 0xC4)
633           Обновляет off операцией += с 4
635         Иначе
636           Записывает в keep_parsing значение syms_false
638         Выходит из ближайшего цикла или switch — break;
641       Ветка 0x8D
643         Если ((inst[0] & 0x06) == 0 && ((inst[2] >> 3) & 0x07) == 0x04 && (inst[2] & 0x07) != 0x04)
646           Объявляет — SYMS_U8 imm_size = (inst[2] >> 6);
648           Если (imm_size == 1)
649             Обновляет off операцией += с 4
652           Иначе
652             Если (imm_size == 2)
653               Обновляет off операцией += с 7
655             Иначе
656               Записывает в keep_parsing значение syms_false
659         Иначе
660           Записывает в keep_parsing значение syms_false
662         Выходит из ближайшего цикла или switch — break;
669 Если (keep_parsing)
670   Цикл — for (;;)
672     Объявляет — SYMS_U8 inst_byte = 0;
673     Если (!syms_based_range_read_struct(inst_base, inst_range, off, &inst_byte))
674       Переходит к метке — goto loop_break;
678     Объявляет — SYMS_U64 check_off = off;
679     Объявляет — SYMS_U8 check_inst_byte = inst_byte;
680     Если ((inst_byte & 0xF0) == 0x40)
681       Записывает в check_off значение off + 1
682       Если (!syms_based_range_read_struct(inst_base, inst_range, check_off, &check_inst_byte))
683         Переходит к метке — goto loop_break;
687     Выбор ветви — switch (check_inst_byte)
689       Ветка 0x58
689       Ветка 0x59
689       Ветка 0x5A
689       Ветка 0x5B
690       Ветка 0x5C
690       Ветка 0x5D
690       Ветка 0x5E
690       Ветка 0x5F
692         Записывает в off значение check_off + 1
693         Выходит из ближайшего цикла или switch — break;
696       Ветка 0xC2
696       Ветка 0xC3
698         Записывает в is_epilog значение syms_true
699         Переходит к метке — goto loop_break;
700         Выходит из ближайшего цикла или switch — break;
703       Ветка 0xE9
705         Объявляет — SYMS_U64 imm_off = check_off + 1;
706         Объявляет — SYMS_S32 imm = 0;
707         Если (!syms_based_range_read_struct(inst_base, inst_range, imm_off, &imm))
708           Переходит к метке — goto loop_break;
711         Объявляет — SYMS_U64 next_off = (SYMS_U64)(imm_off + sizeof(imm) + imm);
712         Если (!(final_pdata->voff_first <= next_off && next_off < final_pdata->voff_one_past_last))
713           Переходит к метке — goto loop_break;
716         Записывает в off значение next_off
718         Выходит из ближайшего цикла или switch — break;
721       Ветка 0xF3
723         Объявляет — SYMS_U8 next_inst_byte = 0;
724         Вызывает syms_based_range_read_struct(inst_base, inst_range, off, &next_inst_byte)
725         Записывает в is_epilog значение (next_inst_byte == 0xC3)
726         Переходит к метке — goto loop_break;
727         Выходит из ближайшего цикла или switch — break;
729       Ветка default
729         Переходит к метке — goto loop_break;
733   Операция — loop_break:;
737 Объявляет — SYMS_B32 result = is_epilog;
738 Возвращает (result)
```

<a id="sym-1579527"></a>

## syms_unwind_pe_x64__gpr_reg

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.c, строка 742 · function

```
SYMS_API SYMS_Reg64 * syms_unwind_pe_x64__gpr_reg(SYMS_RegX64 * regs,SYMS_UnwindPeX64GprReg reg_id)
```

AST с фрагментами · строки 742–764

```
743 Объявляет — SYMS_LOCAL SYMS_Reg64 dummy = {0};
744 Объявляет — SYMS_Reg64 *result = &dummy;
745 Выбор ветви — switch (reg_id)
746   Ветка SYMS_UnwindPeX64GprReg_RAX
746     Записывает в result значение &regs->rax
746     Выходит из ближайшего цикла или switch — break;
747   Ветка SYMS_UnwindPeX64GprReg_RCX
747     Записывает в result значение &regs->rcx
747     Выходит из ближайшего цикла или switch — break;
748   Ветка SYMS_UnwindPeX64GprReg_RDX
748     Записывает в result значение &regs->rdx
748     Выходит из ближайшего цикла или switch — break;
749   Ветка SYMS_UnwindPeX64GprReg_RBX
749     Записывает в result значение &regs->rbx
749     Выходит из ближайшего цикла или switch — break;
750   Ветка SYMS_UnwindPeX64GprReg_RSP
750     Записывает в result значение &regs->rsp
750     Выходит из ближайшего цикла или switch — break;
751   Ветка SYMS_UnwindPeX64GprReg_RBP
751     Записывает в result значение &regs->rbp
751     Выходит из ближайшего цикла или switch — break;
752   Ветка SYMS_UnwindPeX64GprReg_RSI
752     Записывает в result значение &regs->rsi
752     Выходит из ближайшего цикла или switch — break;
753   Ветка SYMS_UnwindPeX64GprReg_RDI
753     Записывает в result значение &regs->rdi
753     Выходит из ближайшего цикла или switch — break;
754   Ветка SYMS_UnwindPeX64GprReg_R8
754     Записывает в result значение &regs->r8
754     Выходит из ближайшего цикла или switch — break;
755   Ветка SYMS_UnwindPeX64GprReg_R9
755     Записывает в result значение &regs->r9
755     Выходит из ближайшего цикла или switch — break;
756   Ветка SYMS_UnwindPeX64GprReg_R10
756     Записывает в result значение &regs->r10
756     Выходит из ближайшего цикла или switch — break;
757   Ветка SYMS_UnwindPeX64GprReg_R11
757     Записывает в result значение &regs->r11
757     Выходит из ближайшего цикла или switch — break;
758   Ветка SYMS_UnwindPeX64GprReg_R12
758     Записывает в result значение &regs->r12
758     Выходит из ближайшего цикла или switch — break;
759   Ветка SYMS_UnwindPeX64GprReg_R13
759     Записывает в result значение &regs->r13
759     Выходит из ближайшего цикла или switch — break;
760   Ветка SYMS_UnwindPeX64GprReg_R14
760     Записывает в result значение &regs->r14
760     Выходит из ближайшего цикла или switch — break;
761   Ветка SYMS_UnwindPeX64GprReg_R15
761     Записывает в result значение &regs->r15
761     Выходит из ближайшего цикла или switch — break;
763 Возвращает (result)
```

<a id="sym-1579528"></a>

## syms_unwind_pe_x64

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.h, строка 84 · prototype

```
SYMS_C_LINKAGE_BEGIN SYMS_API SYMS_UnwindResult syms_unwind_pe_x64(SYMS_String8 bin_data,SYMS_PeBinAccel * bin,SYMS_U64 bin_base,SYMS_MemoryView * memview,SYMS_RegX64 * regs_in_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579529"></a>

## syms_unwind_pe_x64__epilog

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.h, строка 87 · prototype

```
SYMS_API SYMS_UnwindResult syms_unwind_pe_x64__epilog(SYMS_String8 bin_data,SYMS_PeBinAccel * bin,SYMS_U64 base,SYMS_MemoryView * memview,SYMS_RegX64 * regs_in_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579530"></a>

## syms_unwind_pe_x64__slot_count_from_op_code

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.h, строка 94 · prototype

```
SYMS_API SYMS_U32 syms_unwind_pe_x64__slot_count_from_op_code(SYMS_UnwindPeOpCode op_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579531"></a>

## syms_unwind_pe_x64__voff_is_in_epilog

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.h, строка 95 · prototype

```
SYMS_API SYMS_B32 syms_unwind_pe_x64__voff_is_in_epilog(SYMS_String8 bin_data,SYMS_PeBinAccel * bin,SYMS_U64 voff,SYMS_PeIntelPdata * final_pdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579532"></a>

## syms_unwind_pe_x64__gpr_reg

Source/Runtime/SymsLib/syms/core/unwind/syms_unwind_pe_x64.h, строка 98 · prototype

```
SYMS_API SYMS_Reg64 * syms_unwind_pe_x64__gpr_reg(SYMS_RegX64 * regs,SYMS_UnwindPeX64GprReg reg_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579533"></a>

## syms_arena_def_alloc__sized

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 7 · function

```
SYMS_OVERRIDE_FUNC SYMS_DefArena * syms_arena_def_alloc__sized(SYMS_U64 res,SYMS_U64 cmt)
```

AST · строки 7–28

```
8 Вызывает SYMS_ASSERT(SYMS_ARENA_HEADER_SIZE < cmt && cmt <= res)
9 Объявляет — SYMS_Arena *result = 0;
10 Объявляет — void *memory = syms_mem_reserve(res);
11 Если (memory != 0)
12   Если (syms_mem_commit(memory, cmt))
13     Записывает в result значение (SYMS_Arena*)memory
14     Записывает в result->prev значение 0
15     Записывает в result->current значение result
16     Записывает в result->base_pos значение 0
17     Записывает в result->pos значение SYMS_ARENA_HEADER_SIZE
18     Записывает в result->cmt значение cmt
19     Записывает в result->cap значение res
20     Записывает в result->align значение 8
21     Записывает в result->dev значение 0
23   Иначе
24     Вызывает syms_mem_release(memory, res)
27 Возвращает (result)
```

<a id="sym-1579534"></a>

## syms_arena_def_alloc

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 31 · function

```
SYMS_OVERRIDE_FUNC SYMS_DefArena * syms_arena_def_alloc(void)
```

AST · строки 31–34

```
32 Объявляет — SYMS_DefArena *result = syms_arena_def_alloc__sized(SYMS_ARENA_RESERVE_SIZE, SYMS_ARENA_COMMIT_SIZE);
33 Возвращает (result)
```

<a id="sym-1579535"></a>

## syms_arena_def_release

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 37 · function

```
SYMS_OVERRIDE_FUNC void syms_arena_def_release(SYMS_DefArena * arena)
```

AST · строки 37–44

```
38 Цикл — for (SYMS_DefArena *node = arena->current, *prev = 0; node != 0; node = prev)
41   Записывает в prev значение node->prev
42   Вызывает syms_mem_release(node, node->cap)
```

<a id="sym-1579536"></a>

## syms_arena_def_push

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 49 · function

```
SYMS_OVERRIDE_FUNC void * syms_arena_def_push(SYMS_DefArena * arena,SYMS_U64 size)
```

AST · строки 49–117

```
50 Объявляет — void *result = 0;
53 Объявляет — SYMS_Arena *current = arena->current;
54 Объявляет — SYMS_U64 pos_aligned = SYMS_AlignPow2(current->pos, arena->align);
55 Объявляет — SYMS_U64 pos_new = pos_aligned + size;
58 Если (current->cap < pos_new)
61   Объявляет — SYMS_Arena *new_block = 0;
62   Если (size < SYMS_ARENA_VERY_LARGE)
63     Записывает в new_block значение syms_arena_def_alloc()
66   Иначе
67     Объявляет — SYMS_U64 size_aligned = SYMS_AlignPow2(size + SYMS_ARENA_HEADER_SIZE, (4 << 10));
68     Записывает в new_block значение syms_arena_def_alloc__sized(size_aligned, size_aligned)
72   Если (new_block != 0)
73     Записывает в new_block->base_pos значение current->base_pos + current->cap
74     Вызывает SYMS_StackPush_N(arena->current, new_block, prev)
77     Записывает в current значение new_block
78     Записывает в pos_aligned значение SYMS_AlignPow2(current->pos, arena->align)
79     Записывает в pos_new значение pos_aligned + size
84 Если (current->cap >= pos_new)
87   Если (current->cmt < pos_new)
90     Объявляет — SYMS_U64 cmt_new_unclamped = SYMS_AlignPow2(pos_new, SYMS_ARENA_COMMIT_SIZE);
91     Объявляет — SYMS_U64 cmt_new = SYMS_ClampTop(cmt_new_unclamped, current->cap);
92     Объявляет — SYMS_U64 cmt_size = cmt_new - current->cmt;
95     Если (syms_mem_commit((SYMS_U8*)current + current->cmt, cmt_size))
96       Записывает в current->cmt значение cmt_new
101   Если (current->cmt >= pos_new)
104     Записывает в result значение (SYMS_U8*)current + pos_aligned
105     Записывает в current->pos значение pos_new
109 Вызывает SYMS_ASSERT(arena->current != 0)
112 Ветка препроцессора — #if SYMS_ENABLE_DEV_ARENA
113   Вызывает syms_arena_dev_push__impl(arena, size, result)
116 Возвращает (result)
```

<a id="sym-1579537"></a>

## syms_arena_def_pos

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 120 · function

```
SYMS_OVERRIDE_FUNC SYMS_U64 syms_arena_def_pos(SYMS_Arena * arena)
```

AST · строки 120–124

```
121 Объявляет — SYMS_Arena *current = arena->current;
122 Объявляет — SYMS_U64 result = current->base_pos + current->pos;
123 Возвращает (result)
```

<a id="sym-1579538"></a>

## syms_arena_def_pop_to

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 127 · function

```
SYMS_OVERRIDE_FUNC void syms_arena_def_pop_to(SYMS_DefArena * arena,SYMS_U64 pos_unclamped)
```

AST · строки 127–155

```
128 Объявляет — SYMS_U64 big_pos = SYMS_ClampBot(SYMS_ARENA_HEADER_SIZE, pos_unclamped);
131 Объявляет — SYMS_Arena *current = arena->current;
132 Цикл — for (SYMS_Arena *prev = 0; current->base_pos >= big_pos; current = prev)
135   Записывает в prev значение current->prev
136   Вызывает syms_mem_release(current, current->cap)
138 Записывает в arena->current значение current
142 Объявляет — SYMS_U64 pos_unclamped = big_pos - current->base_pos;
143 Объявляет — SYMS_U64 pos = SYMS_ClampBot(SYMS_ARENA_HEADER_SIZE, pos_unclamped);
144 Если (pos < current->pos)
145   Записывает в current->pos значение pos
149 Вызывает SYMS_ASSERT(arena->current != 0)
152 Ветка препроцессора — #if SYMS_ENABLE_DEV_ARENA
153   Вызывает syms_arena_dev_pop_to__impl(arena, pos_unclamped)
```

<a id="sym-1579539"></a>

## syms_arena_def_set_auto_align

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 158 · function

```
SYMS_OVERRIDE_FUNC void syms_arena_def_set_auto_align(SYMS_DefArena * arena,SYMS_U64 pow2_align)
```

Выполняет присваивание arena->align из pow2_align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–160

```
159 Записывает в arena->align значение pow2_align
```

<a id="sym-1579540"></a>

## syms_arena_def_absorb

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.c, строка 163 · function

```
SYMS_OVERRIDE_FUNC void syms_arena_def_absorb(SYMS_DefArena * arena,SYMS_DefArena * sub)
```

AST · строки 163–182

```
165 Объявляет — SYMS_DefArena *current = arena->current;
166 Объявляет — SYMS_U64 base_adjust = current->base_pos + current->cap;
167 Цикл — for (SYMS_DefArena *node = sub->current; node != 0; node = node->prev)
170   Обновляет node->base_pos операцией += с base_adjust
174 Записывает в sub->prev значение arena->current
175 Записывает в arena->current значение sub->current
176 Записывает в sub->current значение sub
179 Ветка препроцессора — #if SYMS_ENABLE_DEV_ARENA
180   Вызывает syms_arena_dev_absorb__impl(arena, sub)
```

<a id="sym-1579541"></a>

## syms_arena_def_alloc__sized

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 53 · prototype

```
SYMS_OVERRIDE_FUNC SYMS_DefArena * syms_arena_def_alloc__sized(SYMS_U64 init_res,SYMS_U64 init_cmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579542"></a>

## syms_arena_def_alloc

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 54 · prototype

```
SYMS_OVERRIDE_FUNC SYMS_DefArena * syms_arena_def_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579543"></a>

## syms_arena_def_release

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 55 · prototype

```
SYMS_OVERRIDE_FUNC void syms_arena_def_release(SYMS_DefArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579544"></a>

## syms_arena_def_push

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 56 · prototype

```
SYMS_OVERRIDE_FUNC void * syms_arena_def_push(SYMS_DefArena * arena,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579545"></a>

## syms_arena_def_pop_to

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 57 · prototype

```
SYMS_OVERRIDE_FUNC void syms_arena_def_pop_to(SYMS_DefArena * arena,SYMS_U64 pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579546"></a>

## syms_arena_def_set_auto_align

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 58 · prototype

```
SYMS_OVERRIDE_FUNC void syms_arena_def_set_auto_align(SYMS_DefArena * arena,SYMS_U64 pow2_align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579547"></a>

## syms_arena_def_absorb

Source/Runtime/SymsLib/syms/overrides/syms_default_arena.h, строка 59 · prototype

```
SYMS_OVERRIDE_FUNC void syms_arena_def_absorb(SYMS_DefArena * arena,SYMS_DefArena * sub)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579548"></a>

## syms_override_memisnull

Source/Runtime/SymsLib/syms/overrides/syms_default_helpers.c, строка 5 · function

```
SYMS_U32 syms_override_memisnull(void * ptr,SYMS_U64 size)
```

AST · строки 5–34

```
6 Объявляет — SYMS_U32 result = 1;
9 Объявляет — SYMS_U64 extra = (size&0x7);
10 Объявляет — SYMS_U64 count8 = (size >> 3);
12 Объявляет — SYMS_U8 *p8;
15 Объявляет — SYMS_U64 *p64 = (SYMS_U64*)ptr;
16 Цикл — for (SYMS_U64 i = 0; i < count8; i += 1, p64 += 1)
17   Если (*p64 != 0)
18     Записывает в result значение 0
19     Переходит к метке — goto done;
24 Записывает в p8 значение (SYMS_U8*)p64
25 Цикл — for (SYMS_U64 i = 0; i < extra; i += 1, p8 += 1)
26   Если (*p8 != 0)
27     Записывает в result значение 0
28     Переходит к метке — goto done;
32 Операция — done:;
33 Возвращает (result)
```

<a id="sym-1579549"></a>

## syms_override_memisnull

Source/Runtime/SymsLib/syms/overrides/syms_default_helpers.h, строка 9 · prototype

```
SYMS_U32 syms_override_memisnull(void * ptr,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579550"></a>

## syms_default_get_implicit_thread_arena

Source/Runtime/SymsLib/syms/overrides/syms_default_scratch.c, строка 12 · function

```
SYMS_OVERRIDE_FUNC SYMS_Arena * syms_default_get_implicit_thread_arena(SYMS_Arena ** conflicts,SYMS_U64 conflict_count)
```

AST · строки 12–44

```
14 Если (syms_scratch_pool.arenas[0] == 0)
15   Цикл — for (SYMS_U64 i = 0; i < SYMS_ARRAY_SIZE(syms_scratch_pool.arenas); i += 1)
16     Записывает в syms_scratch_pool.arenas[i] значение syms_arena_alloc()
21 Объявляет — SYMS_DefaultScratchPool *tctx = &syms_scratch_pool;
24 Объявляет — SYMS_Arena *result = 0;
26 Объявляет — SYMS_Arena **arena_ptr = tctx->arenas;
27 Цикл — for (SYMS_U64 i = 0; i < SYMS_ARRAY_SIZE(tctx->arenas); i += 1, arena_ptr += 1)
28   Объявляет — SYMS_B32 has_conflict = 0;
29   Объявляет — SYMS_Arena **conflict_ptr = conflicts;
30   Цикл — for (SYMS_U64 j = 0; j < conflict_count; j += 1, conflict_ptr += 1)
31     Если (*conflict_ptr == *arena_ptr)
32       Записывает в has_conflict значение 1
33       Выходит из ближайшего цикла или switch — break;
36   Если (!has_conflict)
37     Записывает в result значение *arena_ptr
38     Выходит из ближайшего цикла или switch — break;
43 Возвращает (result)
```

<a id="sym-1579551"></a>

## syms_default_get_implicit_thread_arena

Source/Runtime/SymsLib/syms/overrides/syms_default_scratch.h, строка 16 · prototype

```
SYMS_OVERRIDE_FUNC SYMS_Arena * syms_default_get_implicit_thread_arena(SYMS_Arena ** conflicts,SYMS_U64 conflict_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1579552"></a>

## EvaluateJuliaFractalAt

Source/Runtime/SynthBenchmark/Private/FractalBenchmark.cpp, строка 9 · function

```
uint32 EvaluateJuliaFractalAt(float X,float Y)
```

AST · строки 9–34

```
11 Объявляет — uint32 Ret = 0;
13 Объявляет — float dist2 = 0;
14 Объявляет — const float maxdist2 = 1600;
15 Объявляет — uint32 MaxIter = 300;
18 Объявляет — float Cx = -0.73f;
19 Объявляет — float Cy = 0.176f;
21 Цикл с условием — while(dist2 <= maxdist2 && Ret < MaxIter)
23   Объявляет — float X2 = X * X - Y * Y + Cx;
24   Объявляет — float Y2 = 2 * X * Y + Cy;
26   Записывает в X значение X2
27   Записывает в Y значение Y2
29   Операция — ++Ret
30   Записывает в dist2 значение X * X + Y * Y
33 Возвращает Ret
```

<a id="sym-1579553"></a>

## FractalBenchmark

Source/Runtime/SynthBenchmark/Private/FractalBenchmark.cpp, строка 37 · function

```
float FractalBenchmark()
```

AST · строки 37–56

```
40 Объявляет — const int32 Extent = 256;
42 Объявляет — int32 Count = 0;
43 Объявляет — float Sum = 0;
45 Цикл — for(int y = 0; y < Extent; ++y)
47   Цикл — for(int x = 0; x < Extent; ++x)
49     Обновляет Sum операцией += с (float)EvaluateJuliaFractalAt((float)x / (float)Extent * 2.0f - 1.0f, (float)y / (float)Extent * 2.0f - 1.0f)
55 Возвращает Sum / (float)(Extent * Extent) + FMath::FRand()
```

<a id="sym-1579554"></a>

## LineCheckWithTriangle

Source/Runtime/SynthBenchmark/Private/RayIntersectBenchmark.cpp, строка 17 · function

```
bool LineCheckWithTriangle(const FVector & V1,const FVector & V2,const FVector & V3,const FVector & Start,const FVector & End)
```

AST · строки 17–50

```
19 Объявляет — const FVector Direction = End - Start;
21 Объявляет — FVector Edge1 = V3 - V1;
22 Объявляет — FVector Edge2 = V2 - V1;
23 Объявляет — FVector P = Direction ^ Edge2;
24 Объявляет — double Determinant = Edge1 | P;
26 Если (Determinant < 0.00001)
28   Возвращает false
31 Объявляет — FVector T = Start - V1;
32 Объявляет — double U = T | P;
34 Если (U < 0.0 || U > Determinant)
36   Возвращает false
39 Объявляет — FVector Q = T ^ Edge1;
40 Объявляет — double V = Direction | Q;
42 Если (V < 0.0 || U + V > Determinant)
44   Возвращает false
47 Объявляет — double Time = (Edge2 | Q) / Determinant;
49 Возвращает Time >= 0.0
```

<a id="sym-1579555"></a>

## RayIntersectBenchmark

Source/Runtime/SynthBenchmark/Private/RayIntersectBenchmark.cpp, строка 53 · function

```
float RayIntersectBenchmark()
```

AST · строки 53–76

```
55 Объявляет — FRandomStream RandomStream(0x1234);
57 Объявляет — const int32 StepCount = 200000;
59 Объявляет — int32 HitCount = 0;
61 Цикл — for(int32 i = 0; i < StepCount; ++i)
63   Объявляет — FVector Tri[3] = { FVector(0.1f, 0.2f, 2.3f), FVector(2.1f, 0.2f, 0.3f), FVector(-2.1f, 0.2f, 0.3f) };
65   Объявляет — FVector Start = RandomStream.GetUnitVector() * 3.0f;
66   Объявляет — FVector End = RandomStream.GetUnitVector() * 3.0f;
68   Если (LineCheckWithTriangle(Tri[0], Tri[1], Tri[2], Start, End))
70     Операция — HitCount++
75 Возвращает (float)HitCount / (float)StepCount
```

<a id="sym-1579556"></a>

## RayIntersectBenchmark

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 36 · prototype

```
float RayIntersectBenchmark()
```

Реализация для этой записи пока не установлена.

<a id="sym-1579557"></a>

## FractalBenchmark

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 37 · prototype

```
float FractalBenchmark()
```

Реализация для этой записи пока не установлена.

<a id="sym-1579558"></a>

## FSynthBenchmark::StartupModule

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 45 · prototype

```
void FSynthBenchmark::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1579559"></a>

## FSynthBenchmark::ShutdownModule

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 46 · prototype

```
void FSynthBenchmark::ShutdownModule()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579564)

<a id="sym-1579560"></a>

## FSynthBenchmark::Run

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 49 · prototype

```
void FSynthBenchmark::Run(FSynthBenchmarkResults & InOut,bool bGPUBenchmark,float WorkScale) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579567)

Комментарий исходника

```
ISynthBenchmark implementation
```

<a id="sym-1579561"></a>

## FSynthBenchmark::GetRHIDisplay

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 51 · prototype

```
void FSynthBenchmark::GetRHIDisplay(FGPUAdpater & Out) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579569)

<a id="sym-1579562"></a>

## FSynthBenchmark::GetRHIInfo

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 52 · prototype

```
void FSynthBenchmark::GetRHIInfo(FGPUAdpater & Out,FString & RHIName) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579570)

<a id="sym-1579563"></a>

## IMPLEMENT_MODULE

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 55 · function

```
IMPLEMENT_MODULE(FSynthBenchmark,SynthBenchmark)
```

Границы Ctags · строки 55–60

```
58 Пустое тело функции.
```

<a id="sym-1579564"></a>

## FSynthBenchmark::ShutdownModule

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 62 · function

```
void FSynthBenchmark::ShutdownModule()
```

AST · строки 62–66

```
63 Пустое тело функции.
```

<a id="sym-1579565"></a>

## RunBenchmark

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 70 · function

```
FTimeSample RunBenchmark(float WorkScale,float (* Function)())
```

AST · строки 70–93

```
72 Объявляет — float Sum = 0;
75 Объявляет — uint32 RunCount = FMath::Max((int32)1, (int32)WorkScale);
77 Цикл — for(uint32 i = 0; i < RunCount; ++i)
79   Вызывает FPlatformMisc::MemoryBarrier()
81   Объявляет — const double StartTime = FPlatformTime::Seconds();
83   Вызывает FPlatformMisc::MemoryBarrier()
85   Обновляет GGlobalStateObject операцией += с Function()
87   Вызывает FPlatformMisc::MemoryBarrier()
88   Обновляет Sum операцией += с (float)(FPlatformTime::Seconds() - StartTime)
89   Вызывает FPlatformMisc::MemoryBarrier()
92 Возвращает FTimeSample(Sum, Sum / (float)RunCount)
```

<a id="sym-1579566"></a>

## PrintGPUStats

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 96 · function

```
void PrintGPUStats(FSynthBenchmarkStat (& GPUStats)[NumMethods],const TCHAR * EndString)
```

AST · строки 96–107

```
98 Цикл — for (uint32 MethodId = 0; MethodId < NumMethods; ++MethodId)
100   Вызывает UE_LOGF(LogSynthBenchmark, Display, "         ... %.3f %ls, Confidence=%.0f%% '%ls'%ls", 1.0f / GPUStats[MethodId].GetNormalizedTime(), GPUStats[MethodId].GetValueType(), GPUStats[MethodId].GetConfidence(), GPUStats[MethodId].GetDesc(), EndString)
```

<a id="sym-1579567"></a>

## FSynthBenchmark::Run

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 109 · function

```
void FSynthBenchmark::Run(FSynthBenchmarkResults & InOut,bool bGPUBenchmark,float WorkScale) const
```

AST с фрагментами · строки 109–242

```
111 Вызывает check(WorkScale > 0)
113 Если (!bGPUBenchmark)
117   Записывает в WorkScale значение 1.0f
120 Объявляет — const double StartTime = FPlatformTime::Seconds();
122 Вызывает UE_LOGF(LogSynthBenchmark, Display, "FSynthBenchmark (V0.95):  requested WorkScale=%.2f", WorkScale)
123 Вызывает UE_LOGF(LogSynthBenchmark, Display, "===============")
125 Ветка препроцессора — #if UE_BUILD_DEBUG
126   Вызывает UE_LOGF(LogSynthBenchmark, Display, "         Note: Values are not trustable because this is a DEBUG build!")
129 Вызывает UE_LOGF(LogSynthBenchmark, Display, "Main Processor:")
135 Записывает в InOut.CPUStats[0] значение FSynthBenchmarkStat(TEXT("RayIntersect"), 0.02561f, TEXT("s/Run"), 1.f)
136 Вызывает InOut.CPUStats[0].SetMeasuredTime(RunBenchmark(WorkScale, RayIntersectBenchmark))
138 Записывает в InOut.CPUStats[1] значение FSynthBenchmarkStat(TEXT("Fractal"), 0.0286f, TEXT("s/Run"), 1.5f)
139 Вызывает InOut.CPUStats[1].SetMeasuredTime(RunBenchmark(WorkScale, FractalBenchmark))
141 Цикл — for(uint32 i = 0; i < UE_ARRAY_COUNT(InOut.CPUStats); ++i)
143   Вызывает UE_LOGF(LogSynthBenchmark, Display, "         ... %f %ls '%ls'", InOut.CPUStats[i].GetNormalizedTime(), InOut.CPUStats[i].GetValueType(), InOut.CPUStats[i].GetDesc())
146 Вызывает UE_LOGF(LogSynthBenchmark, Display, "")
148 Объявляет — bool bAppIs64Bit = (sizeof(void*) == 8);
150 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  CompiledTarget_x_Bits: %ls", bAppIs64Bit ? TEXT("64") : TEXT("32"))
151 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  UE_BUILD_SHIPPING: %d", UE_BUILD_SHIPPING)
152 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  UE_BUILD_TEST: %d", UE_BUILD_TEST)
153 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  UE_BUILD_DEBUG: %d", UE_BUILD_DEBUG)
155 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  TotalPhysicalGBRam: %d", FPlatformMemory::GetPhysicalGBRam())
156 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  NumberOfCores (physical): %d", FPlatformMisc::NumberOfCores())
157 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  NumberOfCores (logical): %d", FPlatformMisc::NumberOfCoresIncludingHyperthreads())
159 Цикл — for (uint32 MethodId = 0; MethodId < UE_ARRAY_COUNT(InOut.CPUStats); ++MethodId)
161   Вызывает UE_LOGF(LogSynthBenchmark, Display, "  CPU Perf Index %d: %.1f (weight %.2f)", MethodId, InOut.CPUStats[MethodId].ComputePerfIndex(), InOut.CPUStats[MethodId].GetWeight())
165 Вызывает UE_LOGF(LogSynthBenchmark, Display, " ")
167 Вызывает UE_LOGF(LogSynthBenchmark, Display, "Graphics:")
169 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  Adapter Name: '%ls'", *GRHIAdapterName)
170 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  (On Optimus the name might be wrong, memory should be ok)")
171 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  Vendor Id: 0x%X", GRHIVendorId)
172 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  Device Id: 0x%X", GRHIDeviceId)
173 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  Device Revision: 0x%X", GRHIDeviceRevision)
175 Если (FApp::CanEverRender())
178   Объявляет — FTextureMemoryStats Stats;
180   Если (GDynamicRHI)
182     Вызывает RHIGetTextureMemoryStats(Stats)
185   Если (Stats.AreHardwareStatsValid())
187     Вызывает UE_LOG(LogSynthBenchmark, Display, TEXT("  GPU Memory: %" INT64_FMT "/%" INT64_FMT "/%" INT64_FMT " MB"), FMath::DivideAndRoundUp(Stats.DedicatedVideoMemory, (int64)(1024 * 1024)), FMath::DivideAndRoundUp(Stats.DedicatedSystemMemory, (int64)(1024 * 1024)), FMath::DivideAndRoundUp(Stats.SharedSystemMemory, (int64)(1024 * 1024)))
194   Объявляет — float GPUTime = 0.0f;
197   Если (bGPUBenchmark && FModuleManager::Get().IsModuleLoaded(TEXT("Renderer")))
199     Объявляет — IRendererModule& RendererModule = FModuleManager::GetModuleChecked<IRendererModule>(TEXT("Renderer"));
202     Цикл — for (int32 Round = 0; Round < GSynthBenchmarkGPUWarmupRounds; ++Round)
204       Вызывает RendererModule.GPUBenchmark(InOut, WorkScale * GSynthBenchmarkGPUWarmupWorkScale)
205       Записывает в GPUTime значение InOut.ComputeTotalGPUTime()
206       Вызывает UE_LOGF(LogSynthBenchmark, Display, "  GPU warmup (round %d) test: %.2fs", Round + 1, GPUTime)
207       Вызывает PrintGPUStats(InOut.GPUStats, TEXT(" (likely to be inaccurate)"))
212     Если (GPUTime < GSynthBenchmarkGPUFullTestThreshold)
214       Вызывает RendererModule.GPUBenchmark(InOut, WorkScale)
215       Записывает в GPUTime значение InOut.ComputeTotalGPUTime()
216       Вызывает UE_LOGF(LogSynthBenchmark, Display, "  GPU final test: %.2fs", GPUTime)
217       Вызывает PrintGPUStats(InOut.GPUStats, TEXT(""))
220     Если (GPUTime > 0.0f)
222       Вызывает UE_LOGF(LogSynthBenchmark, Display, "  GPU Final Results:")
223       Вызывает PrintGPUStats(InOut.GPUStats, TEXT(""))
224       Вызывает UE_LOGF(LogSynthBenchmark, Display, "")
226       Цикл — for (uint32 MethodId = 0; MethodId < UE_ARRAY_COUNT(InOut.GPUStats); ++MethodId)
228         Вызывает UE_LOGF(LogSynthBenchmark, Display, "  GPU Perf Index %d: %.1f (weight %.2f)", MethodId, InOut.GPUStats[MethodId].ComputePerfIndex(), InOut.GPUStats[MethodId].GetWeight())
233   Если (GPUTime > 0.0f)
235     Вызывает UE_LOGF(LogSynthBenchmark, Display, "  GPUIndex: %.1f", InOut.ComputeGPUPerfIndex())
239 Вызывает UE_LOGF(LogSynthBenchmark, Display, "  CPUIndex: %.1f", InOut.ComputeCPUPerfIndex())
240 Вызывает UE_LOGF(LogSynthBenchmark, Display, "")
241 Вызывает UE_LOGF(LogSynthBenchmark, Display, "         ... Total Time: %f sec", (float)(FPlatformTime::Seconds() - StartTime))
```

<a id="sym-1579568"></a>

## WriteFStringToResults

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 245 · function

```
void WriteFStringToResults(TCHAR * OutBuffer,const FString & InString)
```

AST · строки 245–253

```
247 Вызывает FMemory::Memset( OutBuffer, 0, sizeof(TCHAR) * FHardwareSurveyResults::MaxStringLength )
248 Объявляет — TCHAR* Cursor = OutBuffer;
249 Цикл — for (int32 i = 0; i < FMath::Min(InString.Len(), FHardwareSurveyResults::MaxStringLength - 1); i++)
251   Записывает в *Cursor++ значение InString[i]
```

<a id="sym-1579569"></a>

## FSynthBenchmark::GetRHIDisplay

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 255 · function

```
void FSynthBenchmark::GetRHIDisplay(FGPUAdpater & Out) const
```

AST · строки 255–261

```
257 Вызывает WriteFStringToResults(Out.AdapterName, GRHIAdapterName)
258 Вызывает WriteFStringToResults(Out.AdapterInternalDriverVersion, GRHIAdapterInternalDriverVersion)
259 Вызывает WriteFStringToResults(Out.AdapterUserDriverVersion, GRHIAdapterUserDriverVersion)
260 Вызывает WriteFStringToResults(Out.AdapterDriverDate, GRHIAdapterDriverDate)
```

<a id="sym-1579570"></a>

## FSynthBenchmark::GetRHIInfo

Source/Runtime/SynthBenchmark/Private/SynthBenchmarkPrivate.cpp, строка 263 · function

```
void FSynthBenchmark::GetRHIInfo(FGPUAdpater & Out,FString & RHIName) const
```

AST · строки 263–275

```
265 Вызывает GetRHIDisplay(Out)
267 Если (GDynamicRHI)
269   Объявляет — FTextureMemoryStats TextureMemStats;
270   Вызывает RHIGetTextureMemoryStats(TextureMemStats)
271   Вызывает WriteFStringToResults(Out.AdapterDedicatedMemoryMB, FString::FromInt(static_cast<int32>(TextureMemStats.DedicatedVideoMemory / (1024*1024))))
273   Записывает в RHIName значение GDynamicRHI->GetName()
```

<a id="sym-1579571"></a>

## ISynthBenchmark::Run

Source/Runtime/SynthBenchmark/Public/SynthBenchmark.h, строка 21 · prototype

```
void ISynthBenchmark::Run(FSynthBenchmarkResults & Out,bool bGPUBenchmark=true,float WorkScale=10.0f) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579572"></a>

## ISynthBenchmark::GetRHIDisplay

Source/Runtime/SynthBenchmark/Public/SynthBenchmark.h, строка 24 · prototype

```
void ISynthBenchmark::GetRHIDisplay(FGPUAdpater & Out) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579573"></a>

## ISynthBenchmark::GetRHIInfo

Source/Runtime/SynthBenchmark/Public/SynthBenchmark.h, строка 25 · prototype

```
void ISynthBenchmark::GetRHIInfo(FGPUAdpater & Out,FString & RHIName) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579574"></a>

## ISynthBenchmark::Get

Source/Runtime/SynthBenchmark/Public/SynthBenchmark.h, строка 33 · function

```
ISynthBenchmark & ISynthBenchmark::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::LoadModuleChecked< ISynthBenchmark >( "SynthBenchmark" )
```

<a id="sym-1579575"></a>

## ISynthBenchmark::IsAvailable

Source/Runtime/SynthBenchmark/Public/SynthBenchmark.h, строка 43 · function

```
bool ISynthBenchmark::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded( "SynthBenchmark" )
```

<a id="sym-1579576"></a>

## FNormalMapAnalyzer::FNormalMapAnalyzer

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 63 · function

```
FNormalMapAnalyzer::FNormalMapAnalyzer(const FImageView & InMipToAnalyze)
```

AST · строки 63–70

```
64 Инициализирует — : NumSamplesTaken(0) , NumSamplesRejected(0) , NumSamplesThreshold(0) , AverageColor(0.0f,0.0f,0.0f,0.0f) , SourceImage(InMipToAnalyze)
69 Пустое тело функции.
```

<a id="sym-1579577"></a>

## FNormalMapAnalyzer::ConvertToVectorForAnalysis

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 72 · function

```
FVector3f FNormalMapAnalyzer::ConvertToVectorForAnalysis(FLinearColor InColor)
```

AST · строки 72–88

```
75 Объявляет — FVector3f Result;
76 Если (SourceImage.Format == ERawImageFormat::BGRA8 || SourceImage.Format == ERawImageFormat::RGBA16)
79   Записывает в Result.X значение InColor.R * 2.0f - 1.0f
80   Записывает в Result.Y значение InColor.G * 2.0f - 1.0f
81   Записывает в Result.Z значение InColor.B * 2.0f - 1.0f
82   Возвращает Result
84 Записывает в Result.X значение InColor.R
85 Записывает в Result.Y значение InColor.G
86 Записывает в Result.Z значение InColor.B
87 Возвращает Result
```

<a id="sym-1579578"></a>

## FNormalMapAnalyzer::EvaluateSubBlock

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 97 · function

```
void FNormalMapAnalyzer::EvaluateSubBlock(int32 Left,int32 Top,int32 Width,int32 Height)
```

AST · строки 97–139

```
99 Цикл — for ( int32 Y=Top; Y != (Top+Height); Y++ )
101   Цикл — for ( int32 X=Left; X != (Left+Width); X++ )
103     Объявляет — FLinearColor ColorSample = SourceImage.GetOnePixelLinear( X, Y );
106     Если (FMath::IsNearlyZero(ColorSample.A, AlphaComponentNearlyZeroThreshold) || ColorSample.IsAlmostBlack())
109       Переходит к следующей итерации — continue;
113     Объявляет — FVector3f Vector = ConvertToVectorForAnalysis(ColorSample);
114     Объявляет — const float Length = Vector.Length();
115     Если (Length < ColorComponentNearlyZeroThreshold)
118       Переходит к следующей итерации — continue;
122     Если (FMath::Abs(Length - 1.0f) > NormalVectorUnitLengthDeltaThreshold)
124       Операция — NumSamplesRejected++
125       Переходит к следующей итерации — continue;
129     Если (Vector.Z < 0.0f)
131       Операция — NumSamplesRejected++
132       Переходит к следующей итерации — continue;
135     Обновляет AverageColor операцией += с ColorSample
136     Операция — NumSamplesTaken++
```

<a id="sym-1579579"></a>

## FNormalMapAnalyzer::DoesTextureLookLikelyToBeANormalMap

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 166 · function

```
bool FNormalMapAnalyzer::DoesTextureLookLikelyToBeANormalMap()
```

AST · строки 166–232

```
168 Объявляет — int32 TextureSizeX = SourceImage.GetWidth();
169 Объявляет — int32 TextureSizeY = SourceImage.GetHeight();
173 Объявляет — int32 NumTilesX = FMath::Min( TextureSizeX / SampleTileEdgeLength, MaxTilesPerAxis );
174 Объявляет — int32 NumTilesY = FMath::Min( TextureSizeY / SampleTileEdgeLength, MaxTilesPerAxis );
176 Если (( NumTilesX > 0 ) && ( NumTilesY > 0 ))
180   Записывает в NumSamplesThreshold значение (NumTilesX * NumTilesY) * 4
182   Цикл — for ( int32 TileY = 0; TileY < NumTilesY; TileY++ )
184     Объявляет — int Top = (TextureSizeY / NumTilesY) * TileY;
186     Цикл — for ( int32 TileX = 0; TileX < NumTilesX; TileX++ )
188       Объявляет — int Left = (TextureSizeX / NumTilesX) * TileX;
190       Вызывает EvaluateSubBlock( Left, Top, SampleTileEdgeLength, SampleTileEdgeLength )
194 Иначе
196   Записывает в NumSamplesThreshold значение (TextureSizeX * TextureSizeY) / 4
199   Вызывает EvaluateSubBlock( 0, 0, TextureSizeX, TextureSizeY )
203 Если ( NumSamplesTaken >= NumSamplesThreshold )
205   Объявляет — const float RejectedToTakenRatio = static_cast<float>(NumSamplesRejected) / static_cast<float>(NumSamplesTaken);
206   Если ( RejectedToTakenRatio >= RejectedToTakenRatioThreshold )
209     Возвращает false
212   Обновляет AverageColor операцией /= с (float)NumSamplesTaken
215   Объявляет — FVector3f Vector = ConvertToVectorForAnalysis(AverageColor);
217   Объявляет — float Magnitude = Vector.Length();
220   Объявляет — float NormalizedZ = Vector.Z / Magnitude;
225   Возвращает ((Magnitude >= NormalMapMinLengthConfidenceThreshold) && (Magnitude < NormalMapMaxLengthConfidenceThreshold) && (NormalizedZ >= NormalMapDeviationThreshold))
231 Возвращает false
```

<a id="sym-1579580"></a>

## IsImageANormalMap

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 249 · function

```
bool IsImageANormalMap(const FImageView & Image,FStringView TextureDebugName)
```

AST · строки 249–290

```
251 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IsImageANormalMap)
253 Ветка препроцессора — #if NORMALMAP_IDENTIFICATION_TIMING
254   Объявляет — double StartSeconds = FPlatformTime::Seconds();
260 Объявляет — bool bIsNormalMap = false;
261 Если (Image.Format == ERawImageFormat::BGRA8 || Image.Format == ERawImageFormat::RGBA16 || Image.Format == ERawImageFormat::RGBA16F || Image.Format == ERawImageFormat::RGBA32F)
269   Объявляет — FImageView LinearImage = Image;
270   Если ( LinearImage.GetGammaSpace() != EGammaSpace::Linear )
274     Записывает в LinearImage.GammaSpace значение EGammaSpace::Linear
277   Объявляет — FNormalMapAnalyzer Analyzer(LinearImage);
278   Записывает в bIsNormalMap значение Analyzer.DoesTextureLookLikelyToBeANormalMap()
281 Ветка препроцессора — #if NORMALMAP_IDENTIFICATION_TIMING
282   Объявляет — double EndSeconds = FPlatformTime::Seconds();
284   Объявляет — FString Msg = FString::Printf( TEXT("NormalMapIdentification took %f seconds to analyze %.*s"), (EndSeconds-StartSeconds), TextureDebugName.Len(), TextureDebugName.GetData() );
286   Вызывает GLog->Log(Msg)
289 Возвращает bIsNormalMap
```

<a id="sym-1579581"></a>

## NormalMapImportNotificationHandler::NormalMapImportNotificationHandler

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 296 · function

```
NormalMapImportNotificationHandler::NormalMapImportNotificationHandler()
```

AST · строки 296–299

```
296 Инициализирует — : Texture(NULL)
298 Пустое тело функции.
```

<a id="sym-1579582"></a>

## NormalMapImportNotificationHandler::~NormalMapImportNotificationHandler

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 300 · function

```
NormalMapImportNotificationHandler::~NormalMapImportNotificationHandler()
```

AST · строки 300–302

```
301 Пустое тело функции.
```

<a id="sym-1579583"></a>

## NormalMapImportNotificationHandler::OKSetting

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 305 · function

```
void NormalMapImportNotificationHandler::OKSetting(TSharedPtr<NormalMapImportNotificationHandler>)
```

AST · строки 305–312

```
307 Если ( Notification.IsValid() )
309   Вызывает Notification.Pin()->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
310   Вызывает Notification.Pin()->Fadeout()
```

<a id="sym-1579584"></a>

## NormalMapImportNotificationHandler::RevertSetting

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 315 · function

```
void NormalMapImportNotificationHandler::RevertSetting(TSharedPtr<NormalMapImportNotificationHandler>)
```

AST · строки 315–338

```
317 Объявляет — UTexture2D* Texture2D = Texture.IsValid() ? Cast<UTexture2D>(Texture.Get()) : NULL;
318 Если ( Texture2D )
320   Если ( Texture2D->CompressionSettings == TC_Normalmap )
322     Вызывает Texture2D->PreEditChange(nullptr)
323     Вызывает Texture2D->SetFlags(RF_Transactional)
325     Записывает в Texture2D->CompressionSettings значение TC_Default
326     Записывает в Texture2D->LODGroup значение TEXTUREGROUP_World
327     Записывает в Texture2D->SRGB значение true
329     Вызывает Texture2D->PostEditChange()
333 Если ( Notification.IsValid() )
335   Вызывает Notification.Pin()->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
336   Вызывает Notification.Pin()->Fadeout()
```

<a id="sym-1579585"></a>

## UE::NormalMapIdentification::HandleAssetPostImport

Source/Runtime/TextureUtilitiesCommon/Private/NormalMapIdentification.cpp, строка 344 · function

```
bool UE::NormalMapIdentification::HandleAssetPostImport(UTexture * Texture,const FImageView & InMipToAnalyze)
```

Границы Ctags · строки 344–396

```
346 Если ( Texture != NULL)
350   Если ( IsImageANormalMap( InMipToAnalyze, Texture->GetPathName()) )
354     Вызывает Texture->SetFlags(RF_Transactional)
355     Записывает в Texture->CompressionSettings значение TC_Normalmap
356     Записывает в Texture->SRGB значение false
357     Записывает в Texture->LODGroup значение TEXTUREGROUP_WorldNormalMap
363     Объявляет — TSharedPtr<NormalMapImportNotificationHandler> NormalMapNotificationDelegate(new NormalMapImportNotificationHandler);
365     Записывает в NormalMapNotificationDelegate->Texture значение Texture
368     Объявляет — FText OKText = LOCTEXT("ImportTexture_OKNormalMapSettings", "OK");
369     Объявляет — FText OKTooltipText = LOCTEXT("ImportTexture_OKTooltip", "Accept normal map settings");
370     Объявляет — FText RevertText = LOCTEXT("ImportTexture_RevertNormalMapSettings", "Revert");
371     Объявляет — FText RevertTooltipText = LOCTEXT("ImportTexture_RevertTooltip", "Revert to diffuse map settings");
373     Объявляет — FFormatNamedArguments Args;
374     Вызывает Args.Add( TEXT("TextureName"), FText::FromName(Texture->GetFName()) )
375     Объявляет — FNotificationInfo NormalMapNotification( FText::Format(LOCTEXT("ImportTexture_IsNormalMap", "Texture {TextureName} was imported as a normal map"), Args ) );
376     Вызывает NormalMapNotification.ButtonDetails.Add(FNotificationButtonInfo(OKText, OKTooltipText, FSimpleDelegate::CreateSP(NormalMapNotificationDelegate.Get(), &NormalMapImportNotificationHandler::OKSetting, NormalMapNotificationDelegate)))
377     Вызывает NormalMapNotification.ButtonDetails.Add(FNotificationButtonInfo(RevertText, RevertTooltipText, FSimpleDelegate::CreateSP(NormalMapNotificationDelegate.Get(), &NormalMapImportNotificationHandler::RevertSetting, NormalMapNotificationDelegate)))
378     Записывает в NormalMapNotification.bFireAndForget значение true
379     Записывает в NormalMapNotification.bUseLargeFont значение false
380     Записывает в NormalMapNotification.bUseSuccessFailIcons значение false
381     Записывает в NormalMapNotification.bUseThrobber значение false
382     Записывает в NormalMapNotification.ExpireDuration значение 10.0f
384     Записывает в NormalMapNotificationDelegate->Notification значение FSlateNotificationManager::Get().AddNotification(NormalMapNotification)
385     Если ( NormalMapNotificationDelegate->Notification.IsValid() )
387       Вызывает NormalMapNotificationDelegate->Notification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
391     Возвращает true
395 Возвращает false
```

<a id="sym-1579586"></a>

## UTextureImportSettings::UTextureImportSettings

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 13 · function

```
UTextureImportSettings::UTextureImportSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SectionName значение TEXT("Importing")
```

<a id="sym-1579587"></a>

## UTextureImportSettings::PostInitProperties

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 19 · function

```
void UTextureImportSettings::PostInitProperties()
```

AST · строки 19–28

```
21 Вызывает Super::PostInitProperties()
22 Ветка препроцессора — #if WITH_EDITOR
23   Если (IsTemplate())
25     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1579588"></a>

## UTextureImportSettings::GetPNGInfillMapDefault

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 31 · function

```
ETextureImportPNGInfill UTextureImportSettings::GetPNGInfillMapDefault() const
```

AST · строки 31–50

```
33 Если ( PNGInfill == ETextureImportPNGInfill::Default )
38   Объявляет — bool bFillPNGZeroAlpha = true;
39   Если ( GConfig )
41     Вызывает GConfig->GetBool(TEXT("TextureImporter"), TEXT("FillPNGZeroAlpha"), bFillPNGZeroAlpha, GEditorIni)
44   Возвращает bFillPNGZeroAlpha ? ETextureImportPNGInfill::OnlyOnBinaryTransparency : ETextureImportPNGInfill::Never
46 Иначе
48   Возвращает PNGInfill
```

<a id="sym-1579589"></a>

## UTextureImportSettings::IsImportAutoVTEnabled

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 52 · function

```
bool UTextureImportSettings::IsImportAutoVTEnabled() const
```

AST · строки 52–68

```
54 Если ( AutoVTSize <= 0 )
56   Возвращает false
59 Если ( ! UTexture::IsVirtualTexturingEnabled() )
61   Возвращает false
64 Объявляет — static const auto CVarVirtualTexturesAutoImportEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VT.EnableAutoImport"));
65 Вызывает check(CVarVirtualTexturesAutoImportEnabled)
67 Возвращает !! CVarVirtualTexturesAutoImportEnabled->GetValueOnAnyThread()
```

<a id="sym-1579590"></a>

## UTextureImportSettings::GetAutoLimitPixelCount

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 70 · function

```
int64 UTextureImportSettings::GetAutoLimitPixelCount() const
```

AST · строки 70–99

```
72 Если ( AutoLimitDimension <= 0 )
75   Возвращает 0
78 Объявляет — int64 UseAutoLimitDimension = AutoLimitDimension;
80 Записывает в UseAutoLimitDimension значение FMath::Min<int64>(UseAutoLimitDimension, UTexture::GetMaximumDimensionOfNonVT())
82 Если ( IsImportAutoVTEnabled() )
84   Если ( AutoVTSize != AutoLimitDimension )
88     Вызывает UE_CALL_ONCE( [&](){ UE_LOGF(LogCore, Warning, "VT is enabled with AutoVTSize (%d) not equal AutoLimitDimension (%d); they must be equal or zero, fix config!  Ignoring AutoLimitDimension and using AutoVTSize.", AutoVTSize,AutoLimitDimension ); } )
94     Записывает в UseAutoLimitDimension значение AutoVTSize
98 Возвращает UseAutoLimitDimension*UseAutoLimitDimension
```

<a id="sym-1579591"></a>

## UTextureImportSettings::GetAutoLimitPixelCount::__anon25f88b350102

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 88 · function

```
UTextureImportSettings::GetAutoLimitPixelCount::__anon25f88b350102()
```

Лямбда AST · строки 88–92

```
88 Захват лямбды — [&]
89 Вызывает UE_LOGF(LogCore, Warning, "VT is enabled with AutoVTSize (%d) not equal AutoLimitDimension (%d); they must be equal or zero, fix config!  Ignoring AutoLimitDimension and using AutoVTSize.", AutoVTSize,AutoLimitDimension )
```

<a id="sym-1579592"></a>

## UTextureImportSettings::PostEditChangeProperty

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 102 · function

```
void UTextureImportSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 102–109

```
104 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
105 Если (PropertyChangedEvent.Property)
107   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1579593"></a>

## UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 120 · function

```
void UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures(UTexture * Texture,bool bIsReimport)
```

AST · строки 120–253

```
125 Если ( bIsReimport )
127   Вызывает Texture->UpdateOodleTextureSdkVersionToLatest()
135   Если ( Texture->GetTextureClass() == ETextureClass::TwoD && Texture->MipGenSettings == TMGS_NoMipmaps && ( Texture->CompressionSettings == TC_EditorIcon || Texture->CompressionSettings == TC_Default ) && Texture->Source.IsValid() && Texture->LODGroup != TEXTUREGROUP_UI )
142     Объявляет — bool bIsPowerOfTwo = Texture->Source.AreAllBlocksPowerOfTwo() || ( Texture->PowerOfTwoMode != ETexturePowerOfTwoSetting::None );
144     Если ( bIsPowerOfTwo )
146       Вызывает UE_LOGF(LogCore, Display, "Texture [%ls] settings changed by reimport; was NoMips UI, is now pow2 Default", *Texture->GetName() )
150       Записывает в Texture->MipGenSettings значение TMGS_FromTextureGroup
151       Записывает в Texture->CompressionSettings значение TC_Default
152       Записывает в Texture->NeverStream значение false
156   Завершает вызов без значения
162 Вызывает Texture->SetModernSettingsForNewOrChangedTexture()
164 Объявляет — const UTextureImportSettings* Settings = GetDefault<UTextureImportSettings>();
173 Записывает в Texture->bNormalizeNormals значение Settings->bEnableNormalizeNormals
176 Записывает в Texture->bUseNewMipFilter значение Settings->bEnableFastMipFilter
180 Если ( Texture->CompressionSettings == TC_HDR )
182   Если ( Settings->CompressedFormatForFloatTextures == ETextureImportFloatingPointFormat::HDRCompressed_BC6 )
185     Записывает в Texture->CompressionSettings значение TC_HDR_Compressed
187   Иначе
187     Если ( Settings->CompressedFormatForFloatTextures == ETextureImportFloatingPointFormat::HDR_F32_or_F16 )
190       Объявляет — ETextureSourceFormat TSF = Texture->Source.GetFormat();
191       Если ( TSF == TSF_RGBA32F )
193         Записывает в Texture->CompressionSettings значение TC_HDR_F32
195       Иначе
195         Если ( TSF == TSF_R32F )
197           Записывает в Texture->CompressionSettings значение TC_SingleFloat
199         Иначе
199           Если ( TSF == TSF_R16F )
201             Записывает в Texture->CompressionSettings значение TC_HalfFloat
203           Иначе
206             Вызывает check( Texture->CompressionSettings == TC_HDR )
209     Иначе
209       Если ( Settings->CompressedFormatForFloatTextures == ETextureImportFloatingPointFormat::HDR_F16 )
213         Вызывает check( Texture->CompressionSettings == TC_HDR )
215       Иначе
218         Вызывает checkNoEntry()
222 Если ( Settings->bDoAutomaticTextureSettingsForNonPow2Textures )
224   Если ( Texture->Source.GetNumBlocks() == 1 && ! Texture->Source.IsBlockPowerOfTwo(0) )
231     Если ( Texture->MipGenSettings == TMGS_FromTextureGroup && Texture->GetTextureClass() == ETextureClass::TwoD )
233       Записывает в Texture->MipGenSettings значение TMGS_NoMipmaps
236     Если ( ! Texture->Source.IsLongLatCubemap() )
241       Объявляет — int32 SizeX = Texture->Source.GetSizeX();
242       Объявляет — int32 SizeY = Texture->Source.GetSizeY();
243       Если ( (SizeX&3) != 0 || (SizeY&3) != 0 )
245         Если ( Texture->CompressionSettings == TC_Default )
247           Записывает в Texture->CompressionSettings значение TC_EditorIcon
```

<a id="sym-1579594"></a>

## UE::TextureUtilitiesCommon::ShouldTextureBeVirtualByAutoImportSize

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 255 · function

```
bool UE::TextureUtilitiesCommon::ShouldTextureBeVirtualByAutoImportSize(const UTexture * Texture)
```

AST · строки 255–290

```
261 Если ( ! GetDefault<UTextureImportSettings>()->IsImportAutoVTEnabled() )
263   Возвращает false
266 Объявляет — const int64 VirtualTextureAutoEnableThreshold = GetDefault<UTextureImportSettings>()->AutoVTSize;
268 Если ( VirtualTextureAutoEnableThreshold <= 0 )
270   Возвращает false
273 Объявляет — const int64 VirtualTextureAutoEnableThresholdPixels = VirtualTextureAutoEnableThreshold * VirtualTextureAutoEnableThreshold;
281 Если (Texture->Source.GetNumBlocks() > 1 || ( (int64) Texture->Source.GetSizeX() * Texture->Source.GetSizeY() ) >= VirtualTextureAutoEnableThresholdPixels || Texture->Source.GetSizeX() > UTexture::GetMaximumDimensionOfNonVT() || Texture->Source.GetSizeY() > UTexture::GetMaximumDimensionOfNonVT() )
286   Возвращает true
289 Возвращает false
```

<a id="sym-1579595"></a>

## UE::TextureUtilitiesCommon::GetDefaultSRGB

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportSettings.cpp, строка 296 · function

```
bool UE::TextureUtilitiesCommon::GetDefaultSRGB(TextureCompressionSettings TC,ETextureSourceFormat ImportImageFormat,bool ImportImageSRGB)
```

AST · строки 296–334

```
301 Если ( TC == TC_Default || TC == TC_EditorIcon )
310   Если ( ERawImageFormat::GetFormatNeedsGammaSpace( FImageCoreUtils::ConvertToRawImageFormat(ImportImageFormat) ) )
315     Возвращает ImportImageSRGB
317   Иначе
322     Возвращает true
325 Иначе
332   Возвращает false
```

<a id="sym-1579596"></a>

## UTextureImportUserSettings::UTextureImportUserSettings

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUserSettings.cpp, строка 7 · function

```
UTextureImportUserSettings::UTextureImportUserSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в SectionName значение TEXT("Importing")
```

<a id="sym-1579597"></a>

## UE::TextureUtilitiesCommon::GetPNGInfillSetting

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUserSettings.cpp, строка 14 · function

```
ETextureImportPNGInfill UE::TextureUtilitiesCommon::GetPNGInfillSetting()
```

AST · строки 14–27

```
17 Объявляет — ETextureImportPNGInfill PNGInfill = GetDefault<UTextureImportUserSettings>()->PNGInfill;
18 Если (PNGInfill == ETextureImportPNGInfill::Default)
21   Записывает в PNGInfill значение GetDefault<UTextureImportSettings>()->GetPNGInfillMapDefault()
25 Вызывает check(PNGInfill != ETextureImportPNGInfill::Default)
26 Возвращает PNGInfill
```

<a id="sym-1579598"></a>

## UE::TextureUtilitiesCommon::AutoDetectAndChangeGrayScale

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 16 · function

```
bool UE::TextureUtilitiesCommon::AutoDetectAndChangeGrayScale(ImageClassType & Image)
```

AST · строки 16–42

```
18 Если (Image.Format != ERawImageFormat::BGRA8)
20   Возвращает false
25 Объявляет — const FColor* Colors = (const FColor*)Image.RawData.GetData();
26 Объявляет — int64 NumPixels = Image.GetNumPixels();
28 Цикл — for (int64 i = 0; i < NumPixels; i++)
30   Если (Colors[i].A != 255 || Colors[i].R != Colors[i].B || Colors[i].G != Colors[i].B)
34     Возвращает false
39 Вызывает Image.ChangeFormat(ERawImageFormat::G8, Image.GammaSpace)
41 Возвращает true
```

<a id="sym-1579599"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::TPNGDataFill

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 62 · function

```
UE::TextureUtilitiesCommon::TPNGDataFill::TPNGDataFill(int32 SizeX,int32 SizeY,uint8 * SourceTextureData)
```

AST · строки 62–98

```
63 Инициализирует — : SourceData( reinterpret_cast<PixelDataType*>(SourceTextureData) ) , TextureWidth(SizeX) , TextureHeight(SizeY)
69 Если ( sizeof(ColorDataType) == 4 )
71   Записывает в WhiteWithZeroAlpha значение FColor(255, 255, 255, 0).DWColor()
73 Иначе
75   Объявляет — uint16 RGBA[4] = { 0xFFFF,0xFFFF,0xFFFF, 0 };
76   Вызывает checkSlow( sizeof(ColorDataType) == 8 )
77   Вызывает checkSlow( sizeof(RGBA) == 8 )
78   Вызывает memcpy(&WhiteWithZeroAlpha,RGBA, sizeof(ColorDataType))
84 Цикл — for(int r1=0;r1<=NearNeighborRadius;r1++)
86   Цикл — for(int r2=0;r2<=NearNeighborRadius;r2++)
88     Объявляет — int rsqr = r1*r1 + r2*r2;
89     Если ( rsqr == 0 )
91       Записывает в NearNeighborWeights[0][0] значение 0.f
92       Переходит к следующей итерации — continue;
94     Объявляет — float W = expf( - 1.1f * sqrtf((float)rsqr) );
95     Записывает в NearNeighborWeights[r1][r2] значение W
```

<a id="sym-1579600"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::ProcessData

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 100 · function

```
void UE::TextureUtilitiesCommon::TPNGDataFill::ProcessData(bool bDoOnComplexAlphaNotJustBinaryTransparency)
```

AST · строки 100–187

```
103 Объявляет — bool HasWhiteWithZeroAlpha=false;
104 Объявляет — bool HasComplexAlpha=false;
105 Цикл — for (int64 Y = 0; Y < TextureHeight; ++Y)
107   Объявляет — const ColorDataType* RowData = (const ColorDataType *)SourceData + Y * TextureWidth;
109   Цикл — for(int64 X = 0; X < TextureWidth; ++X)
111     Если ( IsOpaque(RowData[X]) )
114     Иначе
114       Если ( RowData[X] == WhiteWithZeroAlpha )
116         Записывает в HasWhiteWithZeroAlpha значение true
118       Иначе
120         Записывает в HasComplexAlpha значение true
122         Если ( ! bDoOnComplexAlphaNotJustBinaryTransparency )
124           Вызывает UE_LOGF(LogCore, Log, "PNG has complex alpha channel, will not fill RGB in transparent background, due to setting PNGInfill == OnlyOnBinaryTransparency")
126           Завершает вызов без значения
132 Если ( ! HasWhiteWithZeroAlpha )
135   Завершает вызов без значения
138 Если ( HasComplexAlpha )
140   Вызывает UE_LOGF(LogCore, Log, "PNG has alpha channel, doing fill of RGB in transparent background, due to setting PNGInfill == Always")
142 Иначе
144   Вызывает UE_LOGF(LogCore, Log, "PNG has binary transparency, doing fill of RGB in transparent background, due to setting PNGInfill != Never")
150 Вызывает FillFromNearNeighbors()
157 Объявляет — int64 NumZeroedTopRowsToProcess = 0;
158 Объявляет — int64 FillColorRow = -1;
159 Цикл — for (int64 Y = 0; Y < TextureHeight; ++Y)
161   Если (!ProcessHorizontalRow(Y))
163     Если (FillColorRow != -1)
165       Вызывает FillRowColorPixels(FillColorRow, Y)
167     Иначе
169       Записывает в NumZeroedTopRowsToProcess значение Y+1
172   Иначе
174     Записывает в FillColorRow значение Y
179 Если (NumZeroedTopRowsToProcess > 0 && NumZeroedTopRowsToProcess < TextureHeight)
181   Цикл — for (int64 Y = 0; Y < NumZeroedTopRowsToProcess; ++Y)
184     Вызывает FillRowColorPixels(NumZeroedTopRowsToProcess, Y)
```

<a id="sym-1579601"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::IsOpaque

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 189 · function

```
bool UE::TextureUtilitiesCommon::TPNGDataFill::IsOpaque(const ColorDataType InColor)
```

AST · строки 189–204

```
191 Если (sizeof(ColorDataType) == 4)
193   Возвращает InColor >= 0xFF000000U
195 Иначе
195   Если (sizeof(ColorDataType) == 8)
197     Возвращает InColor >= 0xFFFF000000000000ULL
199   Иначе
201     Операция — static_assert(sizeof(ColorDataType) == 0);
202     Возвращает false
```

<a id="sym-1579602"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::MakeColorWithZeroAlpha

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 206 · function

```
ColorDataType UE::TextureUtilitiesCommon::TPNGDataFill::MakeColorWithZeroAlpha(const ColorDataType InColor)
```

AST · строки 206–224

```
212 Если ( sizeof(ColorDataType) == 4 )
214   Возвращает InColor & 0xFFFFFFU
216 Иначе
216   Если ( sizeof(ColorDataType) == 8 )
218     Возвращает InColor & 0xFFFFFFFFFFFFULL
220   Иначе
222     Вызывает check(false)
```

<a id="sym-1579603"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::MakeColorOpaque

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 226 · function

```
ColorDataType UE::TextureUtilitiesCommon::TPNGDataFill::MakeColorOpaque(const ColorDataType InColor)
```

AST · строки 226–244

```
232 Если ( sizeof(ColorDataType) == 4 )
234   Возвращает InColor | 0xFF000000U
236 Иначе
236   Если ( sizeof(ColorDataType) == 8 )
238     Возвращает InColor | 0xFFFF000000000000ULL
240   Иначе
242     Вызывает check(false)
```

<a id="sym-1579604"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::ProcessHorizontalRow

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 248 · function

```
bool UE::TextureUtilitiesCommon::TPNGDataFill::ProcessHorizontalRow(int64 Y)
```

AST · строки 248–353

```
250 Объявляет — ColorDataType* RowData = (ColorDataType *)SourceData + Y * TextureWidth;
251 Объявляет — int64 X = 0;
257 Если ( RowData[0] == WhiteWithZeroAlpha )
263   Цикл — for(;;)
265     Если ( RowData[X] != WhiteWithZeroAlpha )
267       Выходит из ближайшего цикла или switch — break;
270     Операция — X++
272     Если ( X == TextureWidth )
275       Возвращает false
279   Вызывает check( X < TextureWidth )
280   Вызывает check( RowData[X] != WhiteWithZeroAlpha )
284   Объявляет — ColorDataType FillColor = MakeColorWithZeroAlpha(RowData[X]);
285   Цикл — for(int64 FillX=0;FillX<X;FillX++)
287     Записывает в RowData[FillX] значение FillColor
291 Цикл — for(;;)
294   Вызывает check( RowData[X] != WhiteWithZeroAlpha )
296   Цикл с условием — while( RowData[X] != WhiteWithZeroAlpha )
298     Операция — X++
300     Если ( X == TextureWidth )
303       Возвращает true
308   Вызывает check( X > 0 )
309   Вызывает check( RowData[X] == WhiteWithZeroAlpha )
311   Объявляет — int64 FirstTransparent = X;
312   Цикл с условием — while( RowData[X] == WhiteWithZeroAlpha )
314     Операция — X++
316     Если ( X == TextureWidth )
321       Объявляет — ColorDataType FillColor = MakeColorWithZeroAlpha(RowData[FirstTransparent-1]);
322       Цикл — for(int64 FillX=FirstTransparent;FillX<TextureWidth;FillX++)
324         Записывает в RowData[FillX] значение FillColor
327       Возвращает true
332   Вызывает check( X < TextureWidth )
333   Вызывает check( RowData[X] != WhiteWithZeroAlpha )
337   Объявляет — int64 MidX = (FirstTransparent + X)/2;
338   Объявляет — ColorDataType FillLeft = MakeColorWithZeroAlpha(RowData[FirstTransparent-1]);
339   Объявляет — ColorDataType FillRight = MakeColorWithZeroAlpha(RowData[X]);
341   Цикл — for(int64 FillX=FirstTransparent;FillX<MidX;FillX++)
343     Записывает в RowData[FillX] значение FillLeft
345   Цикл — for(int64 FillX=MidX;FillX<X;FillX++)
347     Записывает в RowData[FillX] значение FillRight
```

<a id="sym-1579605"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::FillRowColorPixels

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 355 · function

```
void UE::TextureUtilitiesCommon::TPNGDataFill::FillRowColorPixels(int64 FillColorRow,int64 Y)
```

AST · строки 355–366

```
358 Цикл — for (int64 X = 0; X < TextureWidth; ++X)
360   Объявляет — const PixelDataType* FillColor = SourceData + (FillColorRow * TextureWidth + X) * 4;
361   Объявляет — PixelDataType* PixelData = SourceData + (Y * TextureWidth + X) * 4;
362   Записывает в PixelData[RIdx] значение FillColor[RIdx]
363   Записывает в PixelData[GIdx] значение FillColor[GIdx]
364   Записывает в PixelData[BIdx] значение FillColor[BIdx]
```

<a id="sym-1579606"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::MakeLinearColor

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 368 · function

```
FLinearColor UE::TextureUtilitiesCommon::TPNGDataFill::MakeLinearColor(const ColorDataType InColor)
```

AST · строки 368–388

```
370 Если ( sizeof(ColorDataType) == 4 )
373   Возвращает FLinearColor( FColor(InColor) )
375 Иначе
377   Объявляет — uint16 RGBA[4];
378   Вызывает checkSlow( sizeof(ColorDataType) == 8 )
379   Вызывает checkSlow( sizeof(RGBA) == 8 )
380   Вызывает memcpy(&RGBA,&InColor,sizeof(ColorDataType))
382   Возвращает FLinearColor( RGBA[0] * (1.f/0xFFFF), RGBA[1] * (1.f/0xFFFF), RGBA[2] * (1.f/0xFFFF), RGBA[3] * (1.f/0xFFFF))
```

<a id="sym-1579607"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::MakeColorFromLinear

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 390 · function

```
ColorDataType UE::TextureUtilitiesCommon::TPNGDataFill::MakeColorFromLinear(const FLinearColor InColor)
```

AST · строки 390–411

```
392 Если ( sizeof(ColorDataType) == 4 )
394   Возвращает InColor.ToFColorSRGB().DWColor()
396 Иначе
398   Объявляет — uint16 RGBA[4];
399   Вызывает checkSlow( sizeof(ColorDataType) == 8 )
400   Вызывает checkSlow( sizeof(RGBA) == 8 )
402   Записывает в RGBA[0] значение FColor::QuantizeUNormFloatTo16( InColor.R )
403   Записывает в RGBA[1] значение FColor::QuantizeUNormFloatTo16( InColor.G )
404   Записывает в RGBA[2] значение FColor::QuantizeUNormFloatTo16( InColor.B )
405   Записывает в RGBA[3] значение FColor::QuantizeUNormFloatTo16( InColor.A )
407   Объявляет — ColorDataType Ret;
408   Вызывает memcpy(&Ret,RGBA,sizeof(ColorDataType))
409   Возвращает Ret
```

<a id="sym-1579608"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::GetFilledFromNearNeighbors

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 413 · function

```
ColorDataType UE::TextureUtilitiesCommon::TPNGDataFill::GetFilledFromNearNeighbors(int64 CenterX,int64 CenterY) const
```

AST · строки 413–483

```
421 Объявляет — int64 LowX = FMath::Max(0,CenterX - NearNeighborRadius);
422 Объявляет — int64 LowY = FMath::Max(0,CenterY - NearNeighborRadius);
423 Объявляет — int64 HighX = FMath::Min(TextureWidth -1,CenterX + NearNeighborRadius);
424 Объявляет — int64 HighY = FMath::Min(TextureHeight-1,CenterY + NearNeighborRadius);
427 Объявляет — const ColorDataType* ImageColors = (const ColorDataType *)SourceData;
428 Объявляет — float TotalWeight = 0.f;
429 Объявляет — FLinearColor TotalColor(0,0,0,0);
431 Вызывает check( ImageColors[ CenterX + CenterY * TextureWidth ] == WhiteWithZeroAlpha )
433 Цикл — for(int64 Y=LowY;Y<=HighY;Y++)
435   Объявляет — const float * RowNearNeighborWeights = NearNeighborWeights[ FMath::Abs(Y - CenterY) ];
437   Цикл — for(int64 X=LowX;X<=HighX;X++)
439     Объявляет — const ColorDataType Color = ImageColors[ X + Y * TextureWidth ];
441     Ветка препроцессора — #if 0
443       Если ( IsOpaque(Color) )
445         Объявляет — float W = RowNearNeighborWeights[ FMath::Abs(X-CenterX) ];
447         Обновляет TotalWeight операцией += с W
448         Обновляет TotalColor операцией += с W * MakeLinearColor(Color)
450       Ветка препроцессора — #else
453         Объявляет — FLinearColor CurColor = MakeLinearColor(Color);
454         Если ( CurColor.A != 0.f )
456           Объявляет — float W = RowNearNeighborWeights[ FMath::Abs(X-CenterX) ];
459           Обновляет W операцией *= с CurColor.A
462           Обновляет TotalWeight операцией += с W
463           Обновляет TotalColor операцией += с W * CurColor
470 Если ( TotalWeight == 0.f )
473   Возвращает WhiteWithZeroAlpha
476 Обновляет TotalColor операцией *= с 1.f / TotalWeight
477 Записывает в TotalColor.A значение 0.f
482 Возвращает MakeColorFromLinear(TotalColor)
```

<a id="sym-1579609"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::FillFromNearNeighbors

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 485 · function

```
void UE::TextureUtilitiesCommon::TPNGDataFill::FillFromNearNeighbors()
```

AST · строки 485–530

```
489 Объявляет — ColorDataType* ImageColors = (ColorDataType *)SourceData;
494 Объявляет — int32 NumRowsEachJob;
495 Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForRows(NumRowsEachJob, TextureWidth, TextureHeight);
497 Вызывает ParallelFor(TEXT("TextureImportUtils.FillFromNearNeighbors.PF"), NumJobs, 1, [&](int32 Index) { int64 StartIndex = Index * NumRowsEachJob; int64 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, TextureHeight); // using a scratch output row is not strictly required, but reduces cache thrashing between threads : // (if single-threaded, no reason to use it, just write ImageRow[x] immediately) TArray<ColorDataType> ScratchRowArray; ScratchRowArray.SetNum(TextureWidth); ColorDataType * ScratchRow = &ScratchRowArray[0]; for (int64 Y = StartIndex; Y < EndIndex; ++Y) { ColorDataType * ImageRow = ImageColors + Y * TextureWidth; for (int64 X = 0; X < TextureWidth; ++X) { //@todo Oodle : we could more quickly detect large areas where no fill within NearNeighborRadius is possible if ( ImageRow[X] == WhiteWithZeroAlpha ) { // could write to ImageRow[X] immediately, but using ScratchRow reduces cache sharing across cores ScratchRow[X] = GetFilledFromNearNeighbors(X,Y); // ScratchRow[X] still has zero alpha, but no longer white } else { ScratchRow[X] = ImageRow[X]; } } memcpy(ImageRow,ScratchRow,TextureWidth*sizeof(ColorDataType)); } })
```

<a id="sym-1579610"></a>

## UE::TextureUtilitiesCommon::TPNGDataFill::FillFromNearNeighbors::__anonc47519f50102

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 498 · function

```
UE::TextureUtilitiesCommon::TPNGDataFill::FillFromNearNeighbors::__anonc47519f50102(int32 Index)
```

Лямбда AST · строки 498–529

```
497 Захват лямбды — [&]
499 Объявляет — int64 StartIndex = Index * NumRowsEachJob;
500 Объявляет — int64 EndIndex = FMath::Min(StartIndex + NumRowsEachJob, TextureHeight);
504 Объявляет — TArray<ColorDataType> ScratchRowArray;
505 Вызывает ScratchRowArray.SetNum(TextureWidth)
506 Объявляет — ColorDataType * ScratchRow = &ScratchRowArray[0];
508 Цикл — for (int64 Y = StartIndex; Y < EndIndex; ++Y)
510   Объявляет — ColorDataType * ImageRow = ImageColors + Y * TextureWidth;
511   Цикл — for (int64 X = 0; X < TextureWidth; ++X)
515     Если ( ImageRow[X] == WhiteWithZeroAlpha )
518       Записывает в ScratchRow[X] значение GetFilledFromNearNeighbors(X,Y)
522     Иначе
524       Записывает в ScratchRow[X] значение ImageRow[X]
527   Вызывает memcpy(ImageRow,ScratchRow,TextureWidth*sizeof(ColorDataType))
```

<a id="sym-1579611"></a>

## UE::TextureUtilitiesCommon::FillZeroAlphaPNGData

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 542 · function

```
void UE::TextureUtilitiesCommon::FillZeroAlphaPNGData(int32 SizeX,int32 SizeY,ETextureSourceFormat SourceFormat,uint8 * SourceData,bool bDoOnComplexAlphaNotJustBinaryTransparency)
```

AST · строки 542–575

```
546 Вызывает check(SizeX > 0 && SizeY > 0)
547 Если (SizeX < 0 || SizeY < 0)
550   Завершает вызов без значения
553 Выбор ветви — switch (SourceFormat)
555   Ветка TSF_BGRA8
557     Объявляет — TPNGDataFill<uint8, uint32, 2, 1, 0, 3> PNGFill(SizeX, SizeY, SourceData);
558     Вызывает PNGFill.ProcessData(bDoOnComplexAlphaNotJustBinaryTransparency)
559     Выходит из ближайшего цикла или switch — break;
562   Ветка TSF_RGBA16
564     Объявляет — TPNGDataFill<uint16, uint64, 0, 1, 2, 3> PNGFill(SizeX, SizeY, SourceData);
565     Вызывает PNGFill.ProcessData(bDoOnComplexAlphaNotJustBinaryTransparency)
566     Выходит из ближайшего цикла или switch — break;
569   Ветка default
572     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1579612"></a>

## UE::TextureUtilitiesCommon::IsImportResolutionValid

Source/Runtime/TextureUtilitiesCommon/Private/TextureImportUtils.cpp, строка 580 · function

```
bool UE::TextureUtilitiesCommon::IsImportResolutionValid(int64 Width,int64 Height,bool bAllowNonPowerOfTwo,FText * OutErrorMessage)
```

Границы Ctags · строки 580–647

```
588 Объявляет — int64 MaximumSupportedResolutionNonVT = (int64)UTexture::GetMaximumDimensionOfNonVT();
595 Если (Width == 0 || Height == 0)
597   Если (OutErrorMessage)
599     Записывает в *OutErrorMessage значение NSLOCTEXT("Interchange", "Warning_TextureSizeZero", "Texture has zero width or height")
602   Возвращает false
607 Если ( ! FImageCoreUtils::IsImageImportPossible(Width,Height) )
609   Если (OutErrorMessage)
611     Записывает в *OutErrorMessage значение NSLOCTEXT("Interchange", "Warning_TextureSizeTooLargeOrInvalid", "Texture is too large to import or it has an invalid resolution.")
614   Возвращает false
617 Если (Width > MaximumSupportedResolutionNonVT || Height > MaximumSupportedResolutionNonVT)
619   Если (! UTexture::IsVirtualTexturingEnabled() )
621     Объявляет — const FText VTMessage = NSLOCTEXT("Interchange", "Warning_LargeTextureVTDisabled", "\nWarning: Virtual Textures are disabled in this project.");
623     Если (EAppReturnType::Yes != FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, FText::Format( NSLOCTEXT("Interchange", "Warning_LargeTextureImport", "Attempting to import {0} x {1} texture, proceed?\nLargest supported non-VT texture size: {2} x {3}{4}"), FText::AsNumber(Width), FText::AsNumber(Height), FText::AsNumber(MaximumSupportedResolutionNonVT), FText::AsNumber(MaximumSupportedResolutionNonVT), VTMessage)))
627       Возвращает false
633 Если (!bAllowNonPowerOfTwo)
635   Объявляет — const bool bIsPowerOfTwo = FMath::IsPowerOfTwo(Width) && FMath::IsPowerOfTwo(Height);
636   Если (!bIsPowerOfTwo)
638     Если ( OutErrorMessage )
640       Записывает в *OutErrorMessage значение NSLOCTEXT("Interchange", "Warning_TextureNotAPowerOfTwo", "Cannot import texture with non-power of two dimensions")
642     Возвращает false
646 Возвращает true
```

<a id="sym-1579613"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::SetResizeImageFilterEdgeModes

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 25 · function

```
FImageCore::EResizeImageFilter UE::TextureUtilitiesCommon::Experimental::Private::SetResizeImageFilterEdgeModes(UTexture * Texture,FImageCore::EResizeImageFilter Filter)
```

AST · строки 25–68

```
27 Объявляет — using namespace FImageCore;
31 Если ( Texture->GetTextureClass() == ETextureClass::Cube || Texture->GetTextureClass() == ETextureClass::CubeArray )
34   Если ( Texture->Source.IsLongLatCubemap() )
37     Возвращает Filter | EResizeImageFilter::Flag_WrapX
39   Иначе
42     Возвращает Filter
45 Иначе
49   Если ( Texture->bPreserveBorder )
52     Возвращает Filter
57   Если ( Texture->GetTextureAddressX() == TA_Wrap )
59     Обновляет Filter операцией |= с EResizeImageFilter::Flag_WrapX
61   Если ( Texture->GetTextureAddressY() == TA_Wrap )
63     Обновляет Filter операцией |= с EResizeImageFilter::Flag_WrapY
66   Возвращает Filter
```

<a id="sym-1579614"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::UseResizeImageInsteadOfTextureSettings

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 71 · function

```
bool UE::TextureUtilitiesCommon::Experimental::Private::UseResizeImageInsteadOfTextureSettings(UTexture * Texture)
```

AST · строки 71–98

```
73 Если ( Texture->Source.IsLongLatCubemap() )
76   Возвращает true
79 Если ( Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::StretchToPowerOfTwo || Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::StretchToSquarePowerOfTwo )
82   Если ( ! Texture->Source.AreAllBlocksPowerOfTwo() )
85     Возвращает true
89 Если ( Texture->MipGenSettings == TMGS_NoMipmaps || Texture->MipGenSettings == TMGS_LeaveExistingMips || Texture->MipGenSettings == TMGS_Angular )
94   Возвращает true
97 Возвращает false
```

<a id="sym-1579615"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::ResizeTexture2D

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 101 · function

```
bool UE::TextureUtilitiesCommon::Experimental::Private::ResizeTexture2D(UTexture * Texture,int32 MaxSize,const ITargetPlatform * TargetPlatform)
```

AST · строки 101–175

```
103 Вызывает check( Texture->Source.GetNumLayers() == 1 )
104 Вызывает check( Texture->Source.GetNumBlocks() == 1 )
105 Объявляет — const int32 LayerIndex = 0;
108 Объявляет — const int32 MipIndex = 0;
109 Объявляет — FImage Image;
110 Если (!Texture->Source.GetMipImage(Image, MipIndex))
112   Вызывает UE_LOGF(LogTexture,Error,"ResizeTexture2D: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
114   Возвращает false
117 Если ( UseResizeImageInsteadOfTextureSettings(Texture) )
119   Объявляет — int32 TargetSizeX = Image.SizeX;
120   Объявляет — int32 TargetSizeY = Image.SizeY;
123   Если ( Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::StretchToPowerOfTwo )
125     Записывает в TargetSizeX значение FMath::RoundUpToPowerOfTwo(Image.SizeX)
126     Записывает в TargetSizeY значение FMath::RoundUpToPowerOfTwo(Image.SizeY)
128   Иначе
128     Если ( Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::StretchToSquarePowerOfTwo )
130       Записывает в TargetSizeX значение TargetSizeY = FMath::RoundUpToPowerOfTwo( FMath::Max(Image.SizeX,Image.SizeY) )
134   Цикл с условием — while( TargetSizeX > MaxSize || TargetSizeY > MaxSize )
136     Записывает в TargetSizeX значение FMath::Max(1,TargetSizeX>>1)
137     Записывает в TargetSizeY значение FMath::Max(1,TargetSizeY>>1)
140   Если ( TargetSizeX >= Image.SizeX && TargetSizeY >= Image.SizeY )
143     Возвращает false
146   Объявляет — FImageCore::EResizeImageFilter Filter = SetResizeImageFilterEdgeModes(Texture,FImageCore::EResizeImageFilter::Default);
148   Вызывает FImageCore::ResizeImageInPlace(Image,TargetSizeX,TargetSizeY,Filter)
150 Иначе
152   Объявляет — bool MadeChanges = false;
153   Если ( ! Texture->DownsizeImageUsingTextureSettings(TargetPlatform, Image, MaxSize, LayerIndex, MadeChanges) )
155     Вызывает UE_LOGF(LogTexture,Error,"ResizeTexture2D: Texture DownsizeImageUsingTextureSettings failed [%ls]", *Texture->GetFullName())
157     Возвращает false
159   Если ( ! MadeChanges )
161     Возвращает false
165 Вызывает Texture->PreEditChange(nullptr)
167 Вызывает Texture->Source.Init(Image)
170 Записывает в Texture->bUseLegacyGamma значение false
174 Возвращает true
```

<a id="sym-1579616"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::RoundToNearestInt32PowerOfTwo

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 177 · function

```
int32 UE::TextureUtilitiesCommon::Experimental::Private::RoundToNearestInt32PowerOfTwo(double X)
```

AST · строки 177–183

```
179 Объявляет — double Log2X = FMath::Log2(X);
180 Объявляет — int32 IntLog2X = FMath::RoundToInt32(Log2X);
182 Возвращает 1 << FMath::Clamp(IntLog2X,0,30)
```

<a id="sym-1579617"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::ResizeTextureToNearestPow2

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 186 · function

```
bool UE::TextureUtilitiesCommon::Experimental::Private::ResizeTextureToNearestPow2(UTexture * Texture)
```

AST · строки 186–235

```
188 Вызывает check( Texture->Source.GetNumLayers() == 1 )
189 Вызывает check( Texture->Source.GetNumBlocks() == 1 )
190 Объявляет — const int32 LayerIndex = 0;
193 Объявляет — const int32 MipIndex = 0;
195 Объявляет — FImage Image;
196 Если (!Texture->Source.GetMipImage(Image, MipIndex))
198   Вызывает UE_LOGF(LogTexture,Error,"ResizeTexture2D: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
200   Возвращает false
203 Вызывает check( Image.SizeX == Texture->Source.GetSizeX() )
204 Вызывает check( Image.SizeY == Texture->Source.GetSizeY() )
206 Объявляет — int32 TargetSizeX,TargetSizeY;
210 Если ( Image.SizeX >= Image.SizeY )
212   Записывает в TargetSizeX значение RoundToNearestInt32PowerOfTwo(Image.SizeX)
213   Записывает в TargetSizeY значение RoundToNearestInt32PowerOfTwo( (double) TargetSizeX * Image.SizeY / Image.SizeX )
215 Иначе
217   Записывает в TargetSizeY значение RoundToNearestInt32PowerOfTwo(Image.SizeY)
218   Записывает в TargetSizeX значение RoundToNearestInt32PowerOfTwo( (double) TargetSizeY * Image.SizeX / Image.SizeY )
221 Объявляет — FImageCore::EResizeImageFilter Filter = SetResizeImageFilterEdgeModes(Texture,FImageCore::EResizeImageFilter::Default);
223 Вызывает FImageCore::ResizeImageInPlace(Image,TargetSizeX,TargetSizeY,Filter)
225 Вызывает Texture->PreEditChange(nullptr)
227 Вызывает Texture->Source.Init(Image)
230 Записывает в Texture->bUseLegacyGamma значение false
234 Возвращает true
```

<a id="sym-1579618"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::MakeSharedBufferForImageDatas

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 238 · function

```
UE::Serialization::FEditorBulkData::FSharedBufferWithID UE::TextureUtilitiesCommon::Experimental::Private::MakeSharedBufferForImageDatas(const TArray<FImage> & InImages)
```

AST · строки 238–256

```
240 Объявляет — int64 SizeNeededInBytes = 0;
241 Перебор — for (const FImage& Im : InImages)
243   Вызывает check( Im.RawData.Num() == Im.GetImageSizeBytes() )
244   Обновляет SizeNeededInBytes операцией += с Im.RawData.Num()
246 Объявляет — FUniqueBuffer WriteImageBuffer = FUniqueBuffer::Alloc(SizeNeededInBytes);
248 Объявляет — uint8* CurrentAddress = static_cast<uint8*>(WriteImageBuffer.GetData());
249 Перебор — for (const FImage& Im : InImages)
251   Вызывает FMemory::Memcpy(CurrentAddress, Im.RawData.GetData(), Im.RawData.Num())
252   Обновляет CurrentAddress операцией += с Im.RawData.Num()
255 Возвращает WriteImageBuffer.MoveToShared()
```

<a id="sym-1579619"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::ResizeTexture2DBlocked

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 258 · function

```
bool UE::TextureUtilitiesCommon::Experimental::Private::ResizeTexture2DBlocked(UTexture * Texture,int32 TotalMaxSize,const ITargetPlatform * TargetPlatform)
```

AST · строки 258–343

```
261 Вызывает check( Texture->Source.GetNumLayers() == 1 )
262 Объявляет — const int32 NumLayers = 1;
263 Объявляет — const int32 LayerIndex = 0;
265 Вызывает check( Texture->Source.GetNumBlocks() > 1 )
269 Объявляет — FIntPoint LogicalSourceSize = Texture->Source.GetLogicalSize();
270 Вызывает check( LogicalSourceSize.X > TotalMaxSize || LogicalSourceSize.Y > TotalMaxSize )
272 Объявляет — double ResizeRatio = double(TotalMaxSize) / FMath::Max(LogicalSourceSize.X,LogicalSourceSize.Y);
273 Вызывает check( ResizeRatio < 1.0 )
275 Объявляет — TArray<FTextureSourceBlock> ResizedSourceBlocks;
276 Вызывает ResizedSourceBlocks.Reserve(Texture->Source.GetNumBlocks())
278 Объявляет — TArray<FImage> ResizedBlocks;
279 Вызывает ResizedBlocks.Reserve(Texture->Source.GetNumBlocks())
281 Объявляет — bool MadeAnyChanges = false;
283 Цикл — for (int32 BlockIndex = 0; BlockIndex < Texture->Source.GetNumBlocks(); ++BlockIndex)
286   Объявляет — FImage SourceMip0;
287   Объявляет — const int32 MipIndex = 0;
288   Если (!Texture->Source.GetMipImage(SourceMip0, BlockIndex, LayerIndex, MipIndex))
290     Вызывает UE_LOGF(LogTexture,Error,"ResizeTexture2DBlocked: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
292     Возвращает false
295   Объявляет — int32 NewSizeX = FMath::RoundToInt32( ResizeRatio * SourceMip0.SizeX );
296   Объявляет — int32 NewSizeY = FMath::RoundToInt32( ResizeRatio * SourceMip0.SizeY );
297   Объявляет — int32 BlockMaxSize = FMath::Max(NewSizeX,NewSizeY);
299   Объявляет — bool MadeChanges;
300   Если ( ! Texture->DownsizeImageUsingTextureSettings(TargetPlatform, SourceMip0, BlockMaxSize, LayerIndex, MadeChanges) )
303     Вызывает UE_LOGF(LogTexture,Error,"ResizeTexture2DBlocked: Texture DownsizeImageUsingTextureSettings failed [%ls]", *Texture->GetFullName())
305     Возвращает false
307   Записывает в MadeAnyChanges значение MadeAnyChanges || MadeChanges
309   Объявляет — FTextureSourceBlock& ResizedSourceBlock = ResizedSourceBlocks.AddDefaulted_GetRef();
310   Вызывает Texture->Source.GetBlock(BlockIndex, ResizedSourceBlock)
312   Объявляет — FImage& ResizedBlock = ResizedBlocks.AddDefaulted_GetRef();
313   Записывает в ResizedBlock значение MoveTemp(SourceMip0)
315   Записывает в ResizedSourceBlock.SizeX значение ResizedBlock.SizeX
316   Записывает в ResizedSourceBlock.SizeY значение ResizedBlock.SizeY
317   Записывает в ResizedSourceBlock.NumMips значение 1
320 Если ( ! MadeAnyChanges )
322   Возвращает false
326 Вызывает Texture->PreEditChange(nullptr)
328 Объявляет — UE::Serialization::FEditorBulkData::FSharedBufferWithID ResizedImageBufferWithID = MakeSharedBufferForImageDatas(ResizedBlocks);
330 Объявляет — const ETextureSourceFormat SourceFormat = Texture->Source.GetFormat();
331 Вызывает Texture->Source.InitBlocked( &SourceFormat, // array of formats per layer ResizedSourceBlocks.GetData(), NumLayers, ResizedSourceBlocks.Num(), MoveTemp(ResizedImageBufferWithID) )
340 Записывает в Texture->bUseLegacyGamma значение false
342 Возвращает true
```

<a id="sym-1579620"></a>

## UE::TextureUtilitiesCommon::Experimental::Private::ResizeTextureToNearestPow2Blocked

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 345 · function

```
bool UE::TextureUtilitiesCommon::Experimental::Private::ResizeTextureToNearestPow2Blocked(UTexture * Texture)
```

AST · строки 345–435

```
348 Вызывает check( Texture->Source.GetNumLayers() == 1 )
349 Объявляет — const int32 NumLayers = 1;
350 Объявляет — const int32 LayerIndex = 0;
352 Объявляет — const int32 NumBlocks = Texture->Source.GetNumBlocks();
353 Вызывает check( NumBlocks > 1 )
357 Объявляет — TArray<FTextureSourceBlock> SourceBlocks;
358 Вызывает SourceBlocks.SetNum(NumBlocks)
360 Объявляет — int32 BlockMaxSizeX = 0;
361 Объявляет — int32 BlockMaxSizeY = 0;
364 Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
366   Вызывает Texture->Source.GetBlock(BlockIndex, SourceBlocks[BlockIndex])
368   Записывает в BlockMaxSizeX значение FMath::Max(BlockMaxSizeX, SourceBlocks[BlockIndex].SizeX )
369   Записывает в BlockMaxSizeY значение FMath::Max(BlockMaxSizeY, SourceBlocks[BlockIndex].SizeY )
372 Объявляет — int32 TargetSizeX,TargetSizeY;
376 Если ( BlockMaxSizeX >= BlockMaxSizeY )
378   Записывает в TargetSizeX значение RoundToNearestInt32PowerOfTwo(BlockMaxSizeX)
379   Записывает в TargetSizeY значение RoundToNearestInt32PowerOfTwo( (double) TargetSizeX * BlockMaxSizeY / BlockMaxSizeX )
381 Иначе
383   Записывает в TargetSizeY значение RoundToNearestInt32PowerOfTwo(BlockMaxSizeY)
384   Записывает в TargetSizeX значение RoundToNearestInt32PowerOfTwo( (double) TargetSizeY * BlockMaxSizeX / BlockMaxSizeY )
387 Объявляет — TArray<FImage> ResizedBlocks;
388 Вызывает ResizedBlocks.SetNum(NumBlocks)
390 Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
392   Объявляет — FImage & SourceMip0 = ResizedBlocks[BlockIndex];
395   Объявляет — const int32 MipIndex = 0;
396   Если (!Texture->Source.GetMipImage(SourceMip0, BlockIndex, LayerIndex, MipIndex))
398     Вызывает UE_LOGF(LogTexture,Error,"ResizeTexture2DBlocked: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
400     Возвращает false
410   Вызывает FImageCore::ResizeImageInPlace(SourceMip0,TargetSizeX,TargetSizeY)
412   Записывает в SourceBlocks[BlockIndex].SizeX значение TargetSizeX
413   Записывает в SourceBlocks[BlockIndex].SizeY значение TargetSizeY
414   Записывает в SourceBlocks[BlockIndex].NumMips значение 1
418 Вызывает Texture->PreEditChange(nullptr)
420 Объявляет — UE::Serialization::FEditorBulkData::FSharedBufferWithID ResizedImageBufferWithID = MakeSharedBufferForImageDatas(ResizedBlocks);
422 Объявляет — const ETextureSourceFormat SourceFormat = Texture->Source.GetFormat();
423 Вызывает Texture->Source.InitBlocked( &SourceFormat, // array of formats per layer SourceBlocks.GetData(), NumLayers, NumBlocks, MoveTemp(ResizedImageBufferWithID) )
432 Записывает в Texture->bUseLegacyGamma значение false
434 Возвращает true
```

<a id="sym-1579621"></a>

## UE::TextureUtilitiesCommon::Experimental::IsTextureResizeSupported

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 439 · function

```
bool UE::TextureUtilitiesCommon::Experimental::IsTextureResizeSupported(UTexture * Texture)
```

AST · строки 439–487

```
441 Если ( ! ensure( Texture->Source.IsValid() ) )
443   Возвращает false
448 Если ( Texture->Source.GetNumMips() > 1 && Texture->MipGenSettings == TMGS_LeaveExistingMips )
455   Вызывает UE_LOGF(LogTexture,Warning,"DownsizeTextureSourceData: Texture has LeaveExistingMips ; they will be discarded! [%ls]", *Texture->GetFullName())
460 Если (Texture->Source.GetNumLayers() != 1)
462   Возвращает false
465 Если (!(Texture->Source.GetTextureClass() == ETextureClass::Cube || Texture->Source.GetTextureClass() == ETextureClass::TwoD))
468   Возвращает false
471 Если (Texture->Source.GetTextureClass() == ETextureClass::Cube)
473   Если (Texture->Source.IsLongLatCubemap())
475     Если (Texture->Source.GetNumSlices() != 1)
477       Возвращает false
480   Иначе
480     Если (Texture->Source.GetNumSlices() != 6)
482       Возвращает false
486 Возвращает true
```

<a id="sym-1579622"></a>

## UE::TextureUtilitiesCommon::Experimental::ResizeTextureSourceDataToNearestPowerOfTwo

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 489 · function

```
bool UE::TextureUtilitiesCommon::Experimental::ResizeTextureSourceDataToNearestPowerOfTwo(UTexture * Texture)
```

AST · строки 489–510

```
491 Если ( ! IsTextureResizeSupported(Texture) )
493   Возвращает false
496 Если ( Texture->Source.AreAllBlocksPowerOfTwo() )
498   Возвращает false
501 Если (Texture->Source.GetNumBlocks() == 1)
503   Возвращает Private::ResizeTextureToNearestPow2(Texture)
505 Иначе
508   Возвращает Private::ResizeTextureToNearestPow2Blocked(Texture)
```

<a id="sym-1579623"></a>

## UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceData

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 512 · function

```
bool UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceData(UTexture * Texture,int32 TargetSourceSize,const ITargetPlatform * TargetPlatform)
```

AST · строки 512–534

```
514 Если ( ! IsTextureResizeSupported(Texture) )
516   Возвращает false
519 Объявляет — FIntPoint SourceSize = Texture->Source.GetLogicalSize();
520 Если (SourceSize.X <= TargetSourceSize && SourceSize.Y <= TargetSourceSize)
522   Возвращает false
525 Если (Texture->Source.GetNumBlocks() == 1)
527   Возвращает Private::ResizeTexture2D(Texture, TargetSourceSize, TargetPlatform)
529 Иначе
532   Возвращает Private::ResizeTexture2DBlocked(Texture, TargetSourceSize, TargetPlatform)
```

<a id="sym-1579624"></a>

## UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceDataNearRenderingSize

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 536 · function

```
bool UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceDataNearRenderingSize(UTexture * Texture,const ITargetPlatform * TargetPlatform,int32 AdditionalSourceSizeLimit)
```

AST · строки 536–588

```
538 Если ( ! Texture->Source.IsValid() )
540   Возвращает false
543 Объявляет — int32 BeforeSizeX;
544 Объявляет — int32 BeforeSizeY;
545 Вызывает Texture->GetBuiltTextureSize(TargetPlatform, BeforeSizeX, BeforeSizeY)
547 Объявляет — int32 TargetSizeInGame = FMath::Max(BeforeSizeX, BeforeSizeY);
549 Объявляет — int32 TargetSourceSize = TargetSizeInGame;
550 Если (Texture->Source.IsLongLatCubemap())
553   Записывает в TargetSourceSize значение UE::TextureBuildUtilities::ComputeLongLatCubemapExtents(TargetSizeInGame,0)
556 Записывает в TargetSourceSize значение FMath::Min(TargetSourceSize,AdditionalSourceSizeLimit)
558 Если (DownsizeTextureSourceData(Texture, TargetSourceSize, TargetPlatform))
560   Записывает в Texture->LODBias значение 0
563   Вызывает UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures(Texture,true)
565   Вызывает Texture->PostEditChange()
568   Объявляет — int32 AfterSizeX;
569   Объявляет — int32 AfterSizeY;
570   Вызывает Texture->GetBuiltTextureSize(TargetPlatform, AfterSizeX, AfterSizeY)
572   Если ( BeforeSizeX != AfterSizeX || BeforeSizeY != AfterSizeY )
575     Вызывает UE_LOGF(LogTexture,Warning,"DownsizeTextureSourceDataNearRenderingSize failed to preserve built size; was: %dx%d now: %dx%d on [%ls]", BeforeSizeX,BeforeSizeY, AfterSizeX,AfterSizeY, *Texture->GetFullName())
581   Возвращает true
587 Возвращает false
```

<a id="sym-1579625"></a>

## UE::TextureUtilitiesCommon::Experimental::ChangeTextureSourceFormat

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 591 · function

```
bool UE::TextureUtilitiesCommon::Experimental::ChangeTextureSourceFormat(UTexture * Texture,ETextureSourceFormat NewFormat)
```

AST · строки 591–696

```
593 Если ( ! Texture->Source.IsValid() )
595   Возвращает false
599 Если (Texture->Source.GetNumLayers() != 1)
601   Возвращает false
604 Объявляет — ETextureSourceFormat OldFormat = Texture->Source.GetFormat(0);
605 Если ( OldFormat == NewFormat )
607   Возвращает false
610 Объявляет — ERawImageFormat::Type NewRIF = FImageCoreUtils::ConvertToRawImageFormat(NewFormat);
611 Объявляет — EGammaSpace NewGamma = ( Texture->SRGB && ERawImageFormat::GetFormatNeedsGammaSpace(NewRIF) ) ? EGammaSpace::sRGB : EGammaSpace::Linear;
613 Если ( Texture->Source.GetNumBlocks() == 1 && Texture->Source.GetNumMips() == 1 )
615   Объявляет — const int32 MipIndex = 0;
617   Объявляет — FImage SourceMip;
618   Если (!Texture->Source.GetMipImage(SourceMip, MipIndex))
620     Вызывает UE_LOGF(LogTexture,Error,"ChangeTextureSourceFormat: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
622     Возвращает false
625   Объявляет — FImage NewMip;
626   Вызывает SourceMip.CopyTo(NewMip,NewRIF,NewGamma)
628   Вызывает Texture->PreEditChange(nullptr)
630   Вызывает Texture->Source.Init(NewMip)
632 Иначе
635   Объявляет — int32 NumLayers = 1;
636   Объявляет — int32 LayerIndex = 0;
638   Объявляет — int32 NumBlocks = Texture->Source.GetNumBlocks();
639   Вызывает check( NumBlocks >= 1 )
641   Объявляет — TArray<FTextureSourceBlock> NewBlocks;
642   Вызывает NewBlocks.Reserve(NumBlocks)
644   Объявляет — TArray<FImage> NewImages;
645   Вызывает NewImages.Reserve(NumBlocks*16)
647   Цикл — for (int32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
649     Объявляет — FTextureSourceBlock Block;
650     Вызывает Texture->Source.GetBlock(BlockIndex,Block)
653     Вызывает NewBlocks.Add(Block)
655     Цикл — for(int32 MipIndex=0; MipIndex < Block.NumMips;MipIndex++)
657       Объявляет — FImage SourceMip;
658       Если ( ! Texture->Source.GetMipImage(SourceMip, BlockIndex, LayerIndex, MipIndex) )
660         Вызывает UE_LOGF(LogTexture,Error,"ChangeTextureSourceFormat: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
663         Возвращает false
666       Объявляет — FImage & NewMip = NewImages.AddDefaulted_GetRef();
668       Вызывает SourceMip.CopyTo(NewMip,NewRIF,NewGamma)
672   Объявляет — UE::Serialization::FEditorBulkData::FSharedBufferWithID ResizedImageBufferWithID = Private::MakeSharedBufferForImageDatas(NewImages);
674   Вызывает Texture->PreEditChange(nullptr)
676   Вызывает Texture->Source.InitBlocked( &NewFormat, // array of formats per layer NewBlocks.GetData(), NumLayers, NewBlocks.Num(), MoveTemp(ResizedImageBufferWithID) )
686 Записывает в Texture->bUseLegacyGamma значение false
689 Вызывает UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures(Texture,true)
691 Вызывает Texture->PostEditChange()
693 Вызывает check( Texture->Source.GetGammaSpace(0) == NewGamma )
695 Возвращает true
```

<a id="sym-1579626"></a>

## UE::TextureUtilitiesCommon::Experimental::CompressTextureSourceWithJPEG

Source/Runtime/TextureUtilitiesCommon/Private/TextureSourceDataUtils.cpp, строка 699 · function

```
bool UE::TextureUtilitiesCommon::Experimental::CompressTextureSourceWithJPEG(UTexture * Texture,int32 Quality)
```

AST · строки 699–770

```
701 Если ( ! Texture->Source.IsValid() )
703   Возвращает false
707 Если (Texture->Source.GetNumLayers() != 1)
709   Возвращает false
712 Если (Texture->Source.GetNumBlocks() != 1 )
715   Возвращает false
718 Если (Texture->Source.GetSourceCompression() == ETextureSourceCompressionFormat::TSCF_JPEG )
721   Возвращает false
724 Если ( Texture->Source.GetNumSlices() != 1 )
727   Возвращает false
730 Объявляет — ETextureSourceFormat Format = Texture->Source.GetFormat(0);
731 Если ( Format != TSF_G8 && Format != TSF_BGRA8 )
734   Возвращает false
741 Объявляет — FImage Image;
742 Если ( ! Texture->Source.GetMipImage(Image,0) )
744   Вызывает UE_LOGF(LogTexture,Error,"CompressTextureSourceWithJPEG: Texture GetMipImage failed [%ls]", *Texture->GetFullName())
746   Возвращает false
751 Объявляет — TArray64<uint8> JPEGData;
752 Если ( ! FImageUtils::CompressImage(JPEGData,TEXT(".jpg"),Image,Quality) )
754   Вызывает UE_LOGF(LogTexture,Error,"CompressTextureSourceWithJPEG: Texture CompressImage failed [%ls]", *Texture->GetFullName())
756   Возвращает false
759 Вызывает Texture->PreEditChange(nullptr)
762 Объявляет — const int32 NumMips = 1;
763 Вызывает Texture->Source.InitWithCompressedSourceData(Image.SizeX,Image.SizeY,NumMips,Format, JPEGData, ETextureSourceCompressionFormat::TSCF_JPEG)
767 Вызывает Texture->PostEditChange()
769 Возвращает true
```

<a id="sym-1579627"></a>

## UE::TextureUtilitiesCommon::ParseUDIMName

Source/Runtime/TextureUtilitiesCommon/Private/UDIMUtilities.cpp, строка 13 · function

```
uint32 UE::TextureUtilitiesCommon::ParseUDIMName(const FString & Name,const FString & UdimRegexPattern,FString & OutPrefixName,FString & OutPostfixName)
```

AST · строки 13–49

```
15 Объявляет — FRegexPattern RegexPattern( UdimRegexPattern );
16 Объявляет — FRegexMatcher RegexMatcher( RegexPattern, Name );
18 Объявляет — int32 UdimValue = INDEX_NONE;
20 Если ( RegexMatcher.FindNext() )
22   Объявляет — const int32 StartOfCaptureGroup1 = RegexMatcher.GetCaptureGroupBeginning(1);
23   Объявляет — const int32 EndOfCaptureGroup1 = RegexMatcher.GetCaptureGroupEnding(1);
24   Объявляет — const int32 StartOfCaptureGroup2 = RegexMatcher.GetCaptureGroupBeginning(2);
25   Объявляет — const int32 EndOfCaptureGroup2 = RegexMatcher.GetCaptureGroupEnding(2);
26   Объявляет — const int32 StartOfCaptureGroup3 = RegexMatcher.GetCaptureGroupBeginning(3);
27   Объявляет — const int32 EndOfCaptureGroup3 = RegexMatcher.GetCaptureGroupEnding(3);
29   Если ( StartOfCaptureGroup1 != INDEX_NONE && StartOfCaptureGroup2 != INDEX_NONE && EndOfCaptureGroup1 != INDEX_NONE && EndOfCaptureGroup2 != INDEX_NONE )
32     Вызывает LexFromString( UdimValue, *Name.Mid( StartOfCaptureGroup2, EndOfCaptureGroup2 - StartOfCaptureGroup2 ) )
34     Записывает в OutPrefixName значение Name.Mid( StartOfCaptureGroup1, EndOfCaptureGroup1 - StartOfCaptureGroup1 )
36     Если ( StartOfCaptureGroup3 != INDEX_NONE && EndOfCaptureGroup3 != INDEX_NONE )
38       Записывает в OutPostfixName значение Name.Mid( StartOfCaptureGroup3, EndOfCaptureGroup3 - StartOfCaptureGroup3 )
43 Если ( UdimValue < UDIM_Min_Index || UdimValue > UDIM_Max_Index )
45   Возвращает INDEX_NONE
48 Возвращает UdimValue
```

<a id="sym-1579628"></a>

## UE::TextureUtilitiesCommon::GetUDIMIndex

Source/Runtime/TextureUtilitiesCommon/Private/UDIMUtilities.cpp, строка 51 · function

```
int32 UE::TextureUtilitiesCommon::GetUDIMIndex(int32 BlockX,int32 BlockY)
```

AST · строки 51–61

```
53 Вызывает check( BlockX >= 0 && BlockX <= UDIM_Max_X )
54 Вызывает check( BlockY >= 0 && BlockY <= UDIM_Max_Y )
56 Объявляет — int32 Ret = BlockY * 10 + BlockX + 1001;
58 Вызывает check( Ret >= 1001 && Ret <= UDIM_Max_Index )
60 Возвращает Ret
```

<a id="sym-1579629"></a>

## UE::TextureUtilitiesCommon::GetUDIMBlocksFromSourceFile

Source/Runtime/TextureUtilitiesCommon/Private/UDIMUtilities.cpp, строка 63 · function

```
TMap<int32,FString> UE::TextureUtilitiesCommon::GetUDIMBlocksFromSourceFile(const FString & File,const FString & UdimRegexPattern,FString * OutFilenameWithoutUdimPatternAndExtension)
```

AST · строки 63–99

```
65 Объявляет — FString PreUDIMNameToMatch;
66 Объявляет — FString PostUDIMName;
67 Объявляет — TMap<int32, FString> UDIMsAndSourcesFile;
69 Если (ParseUDIMName(FPaths::GetBaseFilename(File), UdimRegexPattern, PreUDIMNameToMatch, PostUDIMName) != INDEX_NONE)
71   Объявляет — const FString Path = FPaths::GetPath(File);
72   Объявляет — const FString UDIMFilter = (Path / PreUDIMNameToMatch) + TEXT("*") + PostUDIMName + FPaths::GetExtension(File, true);
74   Объявляет — TArray<FString> UDIMFiles;
75   Вызывает IFileManager::Get().FindFiles(UDIMFiles, *UDIMFilter, true, false)
77   Объявляет — FString PreUDIMNameFound;
78   Перебор — for (FString& UDIMFile : UDIMFiles)
80     Объявляет — const int32 UDIMIndex = ParseUDIMName(FPaths::GetBaseFilename(UDIMFile), UdimRegexPattern, PreUDIMNameFound, PostUDIMName);
82     Если (UDIMIndex == INDEX_NONE || !PreUDIMNameFound.Equals(PreUDIMNameToMatch))
84       Переходит к следующей итерации — continue;
87     Объявляет — const FString UDIMName = PreUDIMNameFound + PostUDIMName;
88     Объявляет — FString UDIMPath = FPaths::Combine(Path, UDIMFile);
89     Вызывает UDIMsAndSourcesFile.Add(UDIMIndex, MoveTemp(UDIMPath))
92   Если (!UDIMsAndSourcesFile.IsEmpty() && OutFilenameWithoutUdimPatternAndExtension)
94     Записывает в *OutFilenameWithoutUdimPatternAndExtension значение PreUDIMNameToMatch + PostUDIMName
98 Возвращает UDIMsAndSourcesFile
```

<a id="sym-1579630"></a>

## UE::TextureUtilitiesCommon::ExtractUDIMCoordinates

Source/Runtime/TextureUtilitiesCommon/Private/UDIMUtilities.cpp, строка 101 · function

```
void UE::TextureUtilitiesCommon::ExtractUDIMCoordinates(int32 UDIMIndex,int32 & OutBlockX,int32 & OutBlockY)
```

AST · строки 101–112

```
103 Вызывает check( UDIMIndex != INDEX_NONE )
104 Вызывает check( UDIMIndex >= UDIM_Min_Index && UDIMIndex <= UDIM_Max_Index )
107 Записывает в OutBlockX значение (UDIMIndex - UDIM_Min_Index) % 10
108 Записывает в OutBlockY значение (UDIMIndex - UDIM_Min_Index) / 10
110 Вызывает check( OutBlockX >= 0 && OutBlockX <= UDIM_Max_X )
111 Вызывает check( OutBlockY >= 0 && OutBlockY <= UDIM_Max_Y )
```

<a id="sym-1579631"></a>

## UE::NormalMapIdentification::HandleAssetPostImport

Source/Runtime/TextureUtilitiesCommon/Public/NormalMapIdentification.h, строка 25 · prototype

```
bool UE::NormalMapIdentification::HandleAssetPostImport(UTexture * InTexture,const FImageView & InMipToAnalyze)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579585)

Комментарий исходника

```
Checks if the given mip view of the given texture looks like if contains normal map data, and if so
updates the texture compression settings to be for a normal map. Additionally fires off a UI
notification with a revert option, as this is a guess and could very well be wrong.

This does not examine the entire mip but instead checks small chunks across the mip.

This should be called when texture properties are safe to edit (i.e. between Pre/PostEditChange).

@return true if the asset was identified as normal
```

<a id="sym-1579632"></a>

## UTextureImportSettings::PostInitProperties

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 94 · prototype

```
void UTextureImportSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579587)

<a id="sym-1579633"></a>

## UTextureImportSettings::GetPNGInfillMapDefault

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 97 · prototype

```
ETextureImportPNGInfill UTextureImportSettings::GetPNGInfillMapDefault() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579588)

Комментарий исходника

```
Get the PNGInfill setting, with Default mapped to a concrete choice
```

<a id="sym-1579634"></a>

## UTextureImportSettings::GetAutoLimitPixelCount

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 101 · prototype

```
int64 UTextureImportSettings::GetAutoLimitPixelCount() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579590)

Комментарий исходника

```
get AutoLimitDimension as a pixel count (squared), and with sanity checks applied
zero means do not limit
```

<a id="sym-1579635"></a>

## UTextureImportSettings::IsImportAutoVTEnabled

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 104 · prototype

```
bool UTextureImportSettings::IsImportAutoVTEnabled() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579589)

Комментарий исходника

```
IsImportAutoVTEnabled checks not just this config but also the project VT settings
```

<a id="sym-1579636"></a>

## UTextureImportSettings::PostEditChangeProperty

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 107 · prototype

```
void UTextureImportSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579592)

<a id="sym-1579637"></a>

## UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 122 · prototype

```
void UE::TextureUtilitiesCommon::ApplyDefaultsForNewlyImportedTextures(UTexture * Texture,bool bIsReimport)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579593)

Комментарий исходника

```
Set default properties on Texture for newly imported textures, or reimports.
 Should be called after all texture properties are set, before PostEditChange()
```

<a id="sym-1579638"></a>

## UE::TextureUtilitiesCommon::ShouldTextureBeVirtualByAutoImportSize

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 128 · prototype

```
bool UE::TextureUtilitiesCommon::ShouldTextureBeVirtualByAutoImportSize(const UTexture * Texture)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579594)

Комментарий исходника

```
Query if texture will be made VT automatically on import due to exceeding AutoVTSize 
or other conditions which require it to be VT
only returns true if VT is enabled and auto-VT is enabled
```

<a id="sym-1579639"></a>

## UE::TextureUtilitiesCommon::GetDefaultSRGB

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportSettings.h, строка 134 · prototype

```
bool UE::TextureUtilitiesCommon::GetDefaultSRGB(TextureCompressionSettings TC,ETextureSourceFormat ImportImageFormat,bool ImportImageSRGB)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579595)

Комментарий исходника

```
Get the default value for Texture->SRGB
ImportImageSRGB is the SRGB setting of the imported image
```

<a id="sym-1579640"></a>

## UE::TextureUtilitiesCommon::GetPNGInfillSetting

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportUserSettings.h, строка 33 · prototype

```
ETextureImportPNGInfill UE::TextureUtilitiesCommon::GetPNGInfillSetting()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579597)

Комментарий исходника

```
Resolves PNG infill setting using, in order of preference, per-project user settings,
project settings, and legacy config settings.
```

<a id="sym-1579641"></a>

## UE::TextureUtilitiesCommon::AutoDetectAndChangeGrayScale

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportUtils.h, строка 16 · prototype

```
bool UE::TextureUtilitiesCommon::AutoDetectAndChangeGrayScale(ImageClassType & Image)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579598)

Комментарий исходника

```
Detect the existence of gray scale image in some formats and convert those to a gray scale equivalent image

@return true if the image was converted
```

<a id="sym-1579642"></a>

## UE::TextureUtilitiesCommon::FillZeroAlphaPNGData

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportUtils.h, строка 27 · prototype

```
void UE::TextureUtilitiesCommon::FillZeroAlphaPNGData(int32 SizeX,int32 SizeY,ETextureSourceFormat SourceFormat,uint8 * SourceData,bool bDoOnComplexAlphaNotJustBinaryTransparency)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579611)

Комментарий исходника

```
For PNG texture importing, this ensures that any pixels with an alpha value of zero have an RGB
assigned to them from a neighboring pixel which has non-zero alpha.
This is needed as PNG exporters tend to turn pixels that are RGBA = (x,x,x,0) to (1,1,1,0)
and this produces artifacts when drawing the texture with bilinear filtering. 

@param TextureSource - The source texture
@param SourceData - The source texture data
```

<a id="sym-1579643"></a>

## UE::TextureUtilitiesCommon::IsImportResolutionValid

Source/Runtime/TextureUtilitiesCommon/Public/TextureImportUtils.h, строка 41 · prototype

```
bool UE::TextureUtilitiesCommon::IsImportResolutionValid(int64 Width,int64 Height,bool bAllowNonPowerOfTwo,FText * OutErrorMessage)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579612)

Комментарий исходника

```
Tests if the given height and width specify a supported texture resolution to import; Can optionally check if the height/width are powers of two

@param Width The width of an imported texture whose validity should be checked
@param Height The height of an imported texture whose validity should be checked
@param bAllowNonPowerOfTwo Whether or not non-power-of-two textures are allowed
@param OutErrorMessage Optional output for an error message

@return bool true if the given height/width represent a supported texture resolution, false if not

NOTE: may open a dialog box to ask user if large non-VT import is wanted!
```

<a id="sym-1579644"></a>

## UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceData

Source/Runtime/TextureUtilitiesCommon/Public/TextureSourceDataUtils.h, строка 19 · prototype

```
bool UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceData(UTexture * Texture,int32 TargetSourceSize,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579623)

Комментарий исходника

```
resize texture source to be <= TargetSourceSize x TargetSourceSize
Halving (mip) steps are done
(only Texture2D and TextureCube are supported at the moment)
Note it does not trigger the post edit change after modifying the source texture
```

<a id="sym-1579645"></a>

## UE::TextureUtilitiesCommon::Experimental::ResizeTextureSourceDataToNearestPowerOfTwo

Source/Runtime/TextureUtilitiesCommon/Public/TextureSourceDataUtils.h, строка 23 · prototype

```
bool UE::TextureUtilitiesCommon::Experimental::ResizeTextureSourceDataToNearestPowerOfTwo(UTexture * Texture)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579622)

Комментарий исходника

```
Try to resize the texture source data to a power of two
Note it does not trigger the post edit change after modifying the source texture
```

<a id="sym-1579646"></a>

## UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceDataNearRenderingSize

Source/Runtime/TextureUtilitiesCommon/Public/TextureSourceDataUtils.h, строка 31 · prototype

```
bool UE::TextureUtilitiesCommon::Experimental::DownsizeTextureSourceDataNearRenderingSize(UTexture * Texture,const ITargetPlatform * TargetPlatform,int32 AdditionalSourceSizeLimit=16384)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579624)

Комментарий исходника

```
Try to resize the texture source data so that it is not larger than what is built for the specified platform
eg. if the output build size is 1024 but the source size is 2048, the source will be reduced to 1024
Texture->LODBias is changed so that the output built size stays the same
(only Texture2D and TextureCube are supported at the moment)
AdditionalSourceSizeLimit can be used to apply an extra size limit on the source
Note: This function DOES trigger the post edit change after modifying the source texture
```

<a id="sym-1579647"></a>

## UE::TextureUtilitiesCommon::Experimental::ChangeTextureSourceFormat

Source/Runtime/TextureUtilitiesCommon/Public/TextureSourceDataUtils.h, строка 36 · prototype

```
bool UE::TextureUtilitiesCommon::Experimental::ChangeTextureSourceFormat(UTexture * Texture,ETextureSourceFormat NewFormat)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579625)

Комментарий исходника

```
ChangeTextureSourceFormat calls Pre/Post edit change
beware that changing format may change the interpretation of the SRGB bool in Texture
ChangeTextureSourceFormat supports mips and blocks (udim) but not layers
```

<a id="sym-1579648"></a>

## UE::TextureUtilitiesCommon::Experimental::CompressTextureSourceWithJPEG

Source/Runtime/TextureUtilitiesCommon/Public/TextureSourceDataUtils.h, строка 42 · prototype

```
bool UE::TextureUtilitiesCommon::Experimental::CompressTextureSourceWithJPEG(UTexture * Texture,int32 Quality=0)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579626)

Комментарий исходника

```
Replace TextureSource with JPEG compressed data
returns true if change was made
calls Pre/PostEditChange :
Quality == 0 for default (85)
```

<a id="sym-1579649"></a>

## UE::TextureUtilitiesCommon::ParseUDIMName

Source/Runtime/TextureUtilitiesCommon/Public/UDIMUtilities.h, строка 27 · prototype

```
uint32 UE::TextureUtilitiesCommon::ParseUDIMName(const FString & Name,const FString & UdimRegexPattern,FString & OutPrefixName,FString & OutPostfixName)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579627)

<a id="sym-1579650"></a>

## UE::TextureUtilitiesCommon::GetUDIMIndex

Source/Runtime/TextureUtilitiesCommon/Public/UDIMUtilities.h, строка 29 · prototype

```
int32 UE::TextureUtilitiesCommon::GetUDIMIndex(int32 BlockX,int32 BlockY)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579628)

<a id="sym-1579651"></a>

## UE::TextureUtilitiesCommon::GetUDIMBlocksFromSourceFile

Source/Runtime/TextureUtilitiesCommon/Public/UDIMUtilities.h, строка 35 · prototype

```
TMap<int32,FString> UE::TextureUtilitiesCommon::GetUDIMBlocksFromSourceFile(const FString & File,const FString & UdimRegexPattern,FString * OutFilenameWithoutUdimPatternAndExtension=nullptr)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579629)

Комментарий исходника

```
Parse the file for the UDIM pattern
If the pattern is found search in the folder of the file for the others blocks
```

<a id="sym-1579652"></a>

## UE::TextureUtilitiesCommon::ExtractUDIMCoordinates

Source/Runtime/TextureUtilitiesCommon/Public/UDIMUtilities.h, строка 37 · prototype

```
void UE::TextureUtilitiesCommon::ExtractUDIMCoordinates(int32 UDIMIndex,int32 & OutBlockX,int32 & OutBlockY)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579630)

<a id="sym-1579653"></a>

## UCatchupFixedRateCustomTimeStep::UCatchupFixedRateCustomTimeStep

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 10 · function

```
UCatchupFixedRateCustomTimeStep::UCatchupFixedRateCustomTimeStep(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer) , FrameRate(24,1)
13 Пустое тело функции.
```

<a id="sym-1579654"></a>

## UCatchupFixedRateCustomTimeStep::Initialize

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 16 · function

```
bool UCatchupFixedRateCustomTimeStep::Initialize(UEngine * InEngine)
```

AST · строки 16–26

```
19 Записывает в SimulationSeconds значение FPlatformTime::Seconds()
22 Объявляет — const double DefaultDeltaSeconds = GetFixedFrameRate().AsInterval();
23 Записывает в SimulationSeconds значение FMath::RoundToDouble(SimulationSeconds / DefaultDeltaSeconds) * DefaultDeltaSeconds
25 Возвращает true
```

<a id="sym-1579655"></a>

## UCatchupFixedRateCustomTimeStep::Shutdown

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 28 · function

```
void UCatchupFixedRateCustomTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-1579656"></a>

## UCatchupFixedRateCustomTimeStep::UpdateTimeStep

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 33 · function

```
bool UCatchupFixedRateCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

AST · строки 33–68

```
36 Вызывает UpdateApplicationLastTime()
39 Объявляет — const double CurrentPlatformSeconds = FPlatformTime::Seconds();
42 Объявляет — const double DeltaSeconds = CalculateDeltaSeconds(SimulationSeconds, CurrentPlatformSeconds);
45 Обновляет SimulationSeconds операцией += с DeltaSeconds
48 Объявляет — const double DefaultDeltaSeconds = GetFixedFrameRate().AsInterval();
49 Записывает в SimulationSeconds значение FMath::RoundToDouble(SimulationSeconds / DefaultDeltaSeconds) * DefaultDeltaSeconds
52 Вызывает FApp::SetIdleTime(FMath::Max(0.0, SimulationSeconds - CurrentPlatformSeconds))
57 Вызывает BlockUntilPlatformSeconds(SimulationSeconds)
60 Вызывает FApp::SetIdleTimeOvershoot(FMath::Max(0.0, FPlatformTime::Seconds() - SimulationSeconds))
63 Вызывает FApp::SetCurrentTime(SimulationSeconds)
66 Вызывает FApp::SetDeltaTime(DeltaSeconds)
67 Возвращает false
```

<a id="sym-1579657"></a>

## UCatchupFixedRateCustomTimeStep::GetSynchronizationState

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 70 · function

```
ECustomTimeStepSynchronizationState UCatchupFixedRateCustomTimeStep::GetSynchronizationState() const
```

AST · строки 70–79

```
73 Если (FMath::Abs(FPlatformTime::Seconds() - SimulationSeconds) > MaxCatchupSeconds / 2)
75   Возвращает ECustomTimeStepSynchronizationState::Synchronizing
78 Возвращает ECustomTimeStepSynchronizationState::Synchronized
```

<a id="sym-1579658"></a>

## UCatchupFixedRateCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 81 · function

```
FFrameRate UCatchupFixedRateCustomTimeStep::GetFixedFrameRate() const
```

AST · строки 81–84

```
83 Возвращает FrameRate
```

<a id="sym-1579659"></a>

## UCatchupFixedRateCustomTimeStep::GetUnderlyingClockTime_AnyThread

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 86 · function

```
TOptional<double> UCatchupFixedRateCustomTimeStep::GetUnderlyingClockTime_AnyThread()
```

Возвращает результат FPlatformTime::Seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1579660"></a>

## UCatchupFixedRateCustomTimeStep::BlockUntilPlatformSeconds

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 91 · function

```
void UCatchupFixedRateCustomTimeStep::BlockUntilPlatformSeconds(const double TargetPlatformSeconds) const
```

AST · строки 91–116

```
93 Объявляет — const double IdleSeconds = TargetPlatformSeconds - FPlatformTime::Seconds();
96 Если (IdleSeconds <= 0.0)
98   Завершает вызов без значения
103 Объявляет — constexpr double EnoughTimeToWaitSleeping = 4e-3;
105 Если (IdleSeconds > EnoughTimeToWaitSleeping)
107   Объявляет — constexpr double MarginToSpinSeconds = 2e-3;
108   Вызывает FPlatformProcess::SleepNoStats(IdleSeconds - MarginToSpinSeconds)
112 Цикл с условием — while (FPlatformTime::Seconds() < TargetPlatformSeconds)
114   Вызывает FPlatformProcess::SleepNoStats(0)
```

<a id="sym-1579661"></a>

## UCatchupFixedRateCustomTimeStep::CalculateDeltaSeconds

Source/Runtime/TimeManagement/Private/CatchupFixedRateCustomTimeStep.cpp, строка 118 · function

```
double UCatchupFixedRateCustomTimeStep::CalculateDeltaSeconds(const double CurrentSimulationSeconds,const double CurrentPlatformSeconds) const
```

AST · строки 118–162

```
126 Объявляет — const double DefaultDeltaSeconds = GetFixedFrameRate().AsInterval();
128 Объявляет — const double CatchupSeconds = CurrentPlatformSeconds - CurrentSimulationSeconds;
130 Если (CatchupSeconds >= MaxCatchupSeconds)
133   Объявляет — const int32 CatchupDeltas = CatchupSeconds / DefaultDeltaSeconds;
135   Объявляет — const double ImmediateCatchupDeltaSeconds = CatchupDeltas * DefaultDeltaSeconds;
138   Вызывает UE_LOGF(LogTimeManagement, Warning, "CatchupFixedRateCustomTimeStep: Because the simulation fell behind the limit of %.1f seconds from platform time," " used a game delta time of %.1f to immediately catch up.", MaxCatchupSeconds, ImmediateCatchupDeltaSeconds)
142   Возвращает ImmediateCatchupDeltaSeconds
145 Объявляет — const double GradualCatchupThresholdSeconds = MaxCatchupSeconds / 2;
147 Если (CatchupSeconds >= GradualCatchupThresholdSeconds)
150   Объявляет — constexpr double MaxScaleFactor = 4.0;
153   Объявляет — const double Dy = MaxScaleFactor - 1.0;
154   Объявляет — const double Dx = MaxCatchupSeconds - GradualCatchupThresholdSeconds;
155   Объявляет — const double ScaleFactor = 1.0 + (CatchupSeconds - GradualCatchupThresholdSeconds) * (Dy / Dx);
158   Возвращает FMath::RoundToDouble(ScaleFactor) * DefaultDeltaSeconds
161 Возвращает DefaultDeltaSeconds
```

<a id="sym-1579662"></a>

## FCommonFrameRates::GetAll

Source/Runtime/TimeManagement/Private/CommonFrameRates.cpp, строка 26 · function

```
TArrayView<const FCommonFrameRateInfo> FCommonFrameRates::GetAll()
```

AST · строки 26–29

```
28 Возвращает AllFrameRates
```

<a id="sym-1579663"></a>

## FCommonFrameRates::Find

Source/Runtime/TimeManagement/Private/CommonFrameRates.cpp, строка 31 · function

```
const FCommonFrameRateInfo * FCommonFrameRates::Find(FFrameRate InFrameRate)
```

Возвращает результат Algo::FindBy с аргументами AllFrameRates, InFrameRate, &FCommonFrameRateInfo::FrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Algo::FindBy(AllFrameRates, InFrameRate, &FCommonFrameRateInfo::FrameRate)
```

<a id="sym-1579664"></a>

## FCommonFrameRates::Find

Source/Runtime/TimeManagement/Private/CommonFrameRates.cpp, строка 36 · function

```
const FCommonFrameRateInfo * FCommonFrameRates::Find(const double InFrameRateAsDecimal,const double Tolerance)
```

AST · строки 36–43

```
38 Возвращает Algo::FindByPredicate(AllFrameRates, [InFrameRateAsDecimal, Tolerance](const FCommonFrameRateInfo& CommonFrameRateInfo) -> bool { return FMath::IsNearlyEqual(CommonFrameRateInfo.FrameRate.AsDecimal(), InFrameRateAsDecimal, Tolerance); })
```

<a id="sym-1579665"></a>

## FCommonFrameRates::Find::__anon026f47a10102

Source/Runtime/TimeManagement/Private/CommonFrameRates.cpp, строка 40 · function

```
bool FCommonFrameRates::Find::__anon026f47a10102(const FCommonFrameRateInfo& CommonFrameRateInfo)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [InFrameRateAsDecimal, Tolerance]
41 Возвращает FMath::IsNearlyEqual(CommonFrameRateInfo.FrameRate.AsDecimal(), InFrameRateAsDecimal, Tolerance)
```

<a id="sym-1579666"></a>

## UE::TimeManagement::TimecodeEstimation::LogEstimatedTime

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 24 · function

```
void UE::TimeManagement::TimecodeEstimation::LogEstimatedTime(double InRelativeTime,IClockedTimeStep & Clock,UTimecodeProvider & TimecodeProvider,const FFrameTime & InEstimatedTime,const FFrameTime & InUnroundedEstimatedTime,const FFrameRate & InFrameRate)
```

AST · строки 24–75

```
29 Объявляет — const auto ToString = [](const FTimecode& InTime) { constexpr bool bForceSignDisplay = false, bDisplaySubframe = true; return InTime.ToString(bForceSignDisplay, bDisplaySubframe); };
35 Объявляет — const TOptional<double> ClockTime = Clock.GetUnderlyingClockTime_AnyThread();
36 Объявляет — const double AppTime = FApp::GetCurrentTime();
37 Вызывает UE_CLOGF(CVarLogEstimation.GetValueOnAnyThread(), LogTimeManagement, Log, "Estimate %f at %ls \t\t(Unrounded: %ls \tClock %ls, \tApp: %f)", InRelativeTime, *ToString(FQualifiedFrameTime(InEstimatedTime, InFrameRate).ToTimecode()), *ToString(FQualifiedFrameTime(InUnroundedEstimatedTime, InFrameRate).ToTimecode()), ClockTime ? *FString::SanitizeFloat(*ClockTime) : TEXT("unset"), AppTime )
45 Если (CVarLogTimecodeDifference.GetValueOnAnyThread())
47   Объявляет — const FQualifiedFrameTime ActualFrameTime = TimecodeProvider.GetQualifiedFrameTime();
49   Объявляет — FTimecode ActualTC = ActualFrameTime.ToTimecode();
50   Объявляет — FTimecode EstimatedTC = FQualifiedFrameTime(InEstimatedTime, InFrameRate).ToTimecode();
51   Объявляет — FTimecode EstimatedRoundedTC = FQualifiedFrameTime(InUnroundedEstimatedTime, InFrameRate).ToTimecode();
52   Объявляет — const bool bIsTimeEqual = EstimatedTC == ActualTC;
53   Если (bIsTimeEqual)
55     Завершает вызов без значения
58   Если (InEstimatedTime > ActualFrameTime.Time)
60     Объявляет — const FTimecode AbsDeltaTC = FQualifiedFrameTime(InEstimatedTime - ActualFrameTime.Time, InFrameRate).ToTimecode();
61     Вызывает UE_CLOGF(!bIsTimeEqual && InEstimatedTime > ActualFrameTime.Time, LogTimeManagement, Warning, "Leading timecode \tDelta: +%ls \tActual: %ls \tEstimate: %ls \tEstimate (unrounded): %ls", *ToString(AbsDeltaTC), *ToString(ActualTC), *ToString(EstimatedTC), *ToString(EstimatedRoundedTC) )
66   Иначе
68     Объявляет — const FTimecode AbsDeltaTC = FQualifiedFrameTime(ActualFrameTime.Time - InEstimatedTime, InFrameRate).ToTimecode();
69     Вызывает UE_CLOG(!bIsTimeEqual && InEstimatedTime < ActualFrameTime.Time, LogTimeManagement, Warning, TEXT("Trailing timecode \tDelta: -%s \tActual: %s \tEstimate: %s \tEstimate (unrounded): %s"), *ToString(AbsDeltaTC), *ToString(ActualTC), *ToString(EstimatedTC), *ToString(EstimatedRoundedTC) )
```

<a id="sym-1579667"></a>

## UE::TimeManagement::TimecodeEstimation::LogEstimatedTime::__anon8b6aaf1c0102

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 30 · function

```
UE::TimeManagement::TimecodeEstimation::LogEstimatedTime::__anon8b6aaf1c0102(const FTimecode& InTime)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — []
31 Объявляет — constexpr bool bForceSignDisplay = false, bDisplaySubframe = true;
32 Возвращает InTime.ToString(bForceSignDisplay, bDisplaySubframe)
```

<a id="sym-1579668"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FTimecodeEstimator

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 77 · function

```
UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FTimecodeEstimator(SIZE_T InNumSamples,UTimecodeProvider & InTimecode,IClockedTimeStep & InEngineCustomTimeStep)
```

AST · строки 77–92

```
84 Инициализирует — : StartClockTime() , TimecodeProvider(InTimecode) , EngineCustomTimeStep(InEngineCustomTimeStep) , ClockToTimecodeSamples(InNumSamples) , LastFrameRate(InTimecode.GetFrameRate())
91 Вызывает ensure(InNumSamples > 0)
```

<a id="sym-1579669"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FetchAndUpdate

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 94 · function

```
TOptional<FFetchAndUpdateStats> UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FetchAndUpdate()
```

AST · строки 94–136

```
96 Объявляет — const TOptional<double> ClockTime = EngineCustomTimeStep.GetUnderlyingClockTime_AnyThread();
97 Если (!ClockTime)
99   Возвращает {}
102 Если (!StartClockTime)
104   Записывает в StartClockTime значение ClockTime
107 Вызывает TimecodeProvider.FetchAndUpdate()
108 Объявляет — const FQualifiedFrameTime CurrentFrameTime = TimecodeProvider.GetQualifiedFrameTime();
109 Объявляет — const FFrameRate CurrentFrameRate = CurrentFrameTime.Rate;
112 Если (CurrentFrameRate != LastFrameRate)
114   Записывает в ClockToTimecodeSamples значение FCachedLinearRegressionSums(ClockToTimecodeSamples.Samples.Capacity())
115   Записывает в LastFrameRate значение CurrentFrameRate
120 Объявляет — const FFrameTime& FrameTime = CurrentFrameTime.Time;
121 Объявляет — const double FrameTimeAsSeconds = LastFrameRate.AsSeconds(FrameTime);
122 Объявляет — const double RelativeTime = *ClockTime - *StartClockTime;
124 Вызывает AddSampleAndUpdateSums(FVector2d{ RelativeTime, FrameTimeAsSeconds }, ClockToTimecodeSamples)
125 Вызывает ComputeLinearRegressionSlopeAndOffset(ClockToTimecodeSamples.CachedSums, LinearRegressionFunction)
127 Объявляет — constexpr bool bForceSignDisplay = false, bDisplaySubframe = true;
128 Вызывает UE_CLOGF(CVarLogSampling.GetValueOnAnyThread(), LogTimeManagement, Log, "Sampling %f at %ls\t\t(Clock: %f, \tApp: %f)", RelativeTime, *FQualifiedFrameTime(FrameTime, LastFrameRate).ToTimecode().ToString(bForceSignDisplay, bDisplaySubframe), *ClockTime, FApp::GetCurrentTime() )
134 Вызывает CalculateEstimatedFrameTime()
135 Возвращает FFetchAndUpdateStats{ CurrentFrameTime }
```

<a id="sym-1579670"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::EstimateFrameTime

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 139 · function

```
FQualifiedFrameTime UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::EstimateFrameTime() const
```

AST · строки 139–146

```
141 Если (CachedEstimatedFrameTime)
143   Возвращает *CachedEstimatedFrameTime
145 Возвращает TimecodeProvider.GetQualifiedFrameTime()
```

<a id="sym-1579671"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::CalculateEstimatedFrameTime

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 148 · function

```
void UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::CalculateEstimatedFrameTime()
```

AST · строки 148–171

```
150 Если (!ClockToTimecodeSamples.IsEmpty() && ensureMsgf(StartClockTime, TEXT("Invariant: StartClockTime was supposed to have been set when the data was sampled!")))
153   Записывает в PreviousEstimatedFrameTime значение CachedEstimatedFrameTime
155   Объявляет — const double RelativeTime = FApp::GetCurrentTime() - *StartClockTime;
156   Объявляет — const double EstimatedSeconds = LinearRegressionFunction.Evaluate(RelativeTime);
157   Объявляет — const FFrameTime UnroundedEstimatedTime = EstimatedSeconds * LastFrameRate;
159   Объявляет — const FTimecode UnroundedTimecode = FQualifiedFrameTime(UnroundedEstimatedTime, LastFrameRate).ToTimecode();
160   Объявляет — const FFrameTime RoundedEstimatedTime = RoundFrameOrResetEstimator(UnroundedEstimatedTime);
162   Вызывает LogEstimatedTime(RelativeTime, EngineCustomTimeStep, TimecodeProvider, RoundedEstimatedTime, UnroundedEstimatedTime, LastFrameRate)
164   Записывает в CachedEstimatedFrameTime значение FQualifiedFrameTime(RoundedEstimatedTime, LastFrameRate)
165   Завершает вызов без значения
169 Вызывает UE_LOGF(LogTimeManagement, Log, "No data sampled, yet. This frame will fall back to actual timecode without estimation.")
170 Записывает в CachedEstimatedFrameTime значение TimecodeProvider.GetQualifiedFrameTime()
```

<a id="sym-1579672"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::RoundFrameOrResetEstimator

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 173 · function

```
FFrameTime UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::RoundFrameOrResetEstimator(const FFrameTime & UnroundedEstimatedTime)
```

AST · строки 173–213

```
175 Если (!PreviousEstimatedFrameTime)
177   Возвращает UnroundedEstimatedTime.RoundToFrame()
180 Объявляет — const FFrameNumber BaseFrame = UnroundedEstimatedTime.GetFrame();
181 Объявляет — const FFrameNumber PreviousFrame = PreviousEstimatedFrameTime->Time.GetFrame();
183 Если (BaseFrame == PreviousFrame + 1)
187   Возвращает FFrameTime(BaseFrame)
189 Иначе
189   Если (BaseFrame == PreviousFrame)
193     Возвращает UnroundedEstimatedTime.RoundToFrame()
201 Объявляет — const FTimecode BaseTimecode = FQualifiedFrameTime(UnroundedEstimatedTime, LastFrameRate).ToTimecode();
202 Объявляет — const FTimecode PreviousTimecode = PreviousEstimatedFrameTime->ToTimecode();
203 Если (BaseFrame < PreviousFrame)
205   Вызывает UE_LOGF(LogTimeManagement, Warning, "We have calculated new timecode value (%ls) that is before our current timecode (%ls). This could be because of timecode rollover. This will reset our estimator to the start state. ", *BaseTimecode.ToString(false, true), *PreviousTimecode.ToString(false, true))
207   Вызывает Reset()
208   Возвращает UnroundedEstimatedTime.RoundToFrame()
211 Вызывает UE_LOGF(LogTimeManagement, Warning, "FTimecodeEstimator has calculated a new timecode (%ls) more than one frame greater than previous (%ls). Likely because your game thread cannot keep up with desired rated.", *BaseTimecode.ToString(false, true), *PreviousTimecode.ToString(false,true))
212 Возвращает FFrameTime(BaseFrame)
```

<a id="sym-1579673"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::Reset

Source/Runtime/TimeManagement/Private/Estimation/TimecodeEstimator.cpp, строка 215 · function

```
void UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::Reset()
```

AST · строки 215–221

```
217 Записывает в LinearRegressionFunction значение FLinearFunction()
218 Вызывает PreviousEstimatedFrameTime.Reset()
219 Записывает в ClockToTimecodeSamples значение FCachedLinearRegressionSums(ClockToTimecodeSamples.Samples.Capacity())
220 Вызывает StartClockTime.Reset()
```

<a id="sym-1579674"></a>

## UTimecodeRegressionProvider::SupportsTimestep

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 13 · function

```
bool UTimecodeRegressionProvider::SupportsTimestep(UEngineCustomTimeStep * InTimestep)
```

AST · строки 13–16

```
15 Возвращает InTimestep && InTimestep->Implements<UClockedTimeStep>()
```

<a id="sym-1579675"></a>

## UTimecodeRegressionProvider::SetTimecodeImplementation

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 18 · function

```
void UTimecodeRegressionProvider::SetTimecodeImplementation(UTimecodeProvider * InTimecodeImpl)
```

AST · строки 18–24

```
20 Если (InTimecodeImpl && ensureMsgf(!IsInitialized(), TEXT("Invalid to call while in use by engine (i.e. Initialize has been called already)")))
22   Записывает в TimecodeImpl значение InTimecodeImpl
```

<a id="sym-1579676"></a>

## UTimecodeRegressionProvider::GetLastSampledFrameTime

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 26 · function

```
TOptional<FQualifiedFrameTime> UTimecodeRegressionProvider::GetLastSampledFrameTime() const
```

AST · строки 26–31

```
28 Возвращает EstimationState && EstimationState->LastUpdateStats ? EstimationState->LastUpdateStats->UnderlyingFrameTime : TOptional<FQualifiedFrameTime>()
```

<a id="sym-1579677"></a>

## UTimecodeRegressionProvider::FetchAndUpdate

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 33 · function

```
void UTimecodeRegressionProvider::FetchAndUpdate()
```

AST · строки 33–44

```
35 Если (EstimationState)
37   Записывает в EstimationState->LastUpdateStats значение EstimationState->TimecodeEstimator.FetchAndUpdate()
40 Иначе
40   Если (TimecodeImpl)
42     Вызывает TimecodeImpl->FetchAndUpdate()
```

<a id="sym-1579678"></a>

## UTimecodeRegressionProvider::GetQualifiedFrameTime

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 46 · function

```
FQualifiedFrameTime UTimecodeRegressionProvider::GetQualifiedFrameTime() const
```

AST · строки 46–53

```
48 Объявляет — const FQualifiedFrameTime Time = EstimationState ? EstimationState->TimecodeEstimator.EstimateFrameTime() // This is just a sensible fallback if ReinitRegressionBuffer failed due to unsupported timestep class or missing call to SetTimecodeImplementation. : TimecodeImpl ? TimecodeImpl->GetQualifiedFrameTime() : FQualifiedFrameTime();
52 Возвращает Time
```

<a id="sym-1579679"></a>

## UTimecodeRegressionProvider::GetSynchronizationState

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 55 · function

```
ETimecodeProviderSynchronizationState UTimecodeRegressionProvider::GetSynchronizationState() const
```

AST · строки 55–69

```
57 Если (!IsInitialized())
59   Возвращает ETimecodeProviderSynchronizationState::Closed
63 Если (!OwningEngine->GetCustomTimeStep())
65   Возвращает ETimecodeProviderSynchronizationState::Error
68 Возвращает TimecodeImpl->GetSynchronizationState()
```

<a id="sym-1579680"></a>

## UTimecodeRegressionProvider::Initialize

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 71 · function

```
bool UTimecodeRegressionProvider::Initialize(UEngine * InEngine)
```

AST · строки 71–82

```
73 Если (ensureMsgf(TimecodeImpl, TEXT("You forgot to call SetTimecodeImplementation before")) && TimecodeImpl->Initialize(InEngine))
76   Записывает в OwningEngine значение InEngine
77   Вызывает OwningEngine->OnCustomTimeStepChanged().AddUObject(this, &UTimecodeRegressionProvider::OnCustomTimeStepChanged)
78   Вызывает ReinitRegressionBuffer()
79   Возвращает true
81 Возвращает false
```

<a id="sym-1579681"></a>

## UTimecodeRegressionProvider::Shutdown

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 84 · function

```
void UTimecodeRegressionProvider::Shutdown(UEngine * InEngine)
```

AST · строки 84–90

```
86 Вызывает TimecodeImpl->Shutdown(InEngine)
88 Вызывает OwningEngine->OnCustomTimeStepChanged().RemoveAll(this)
89 Записывает в OwningEngine значение nullptr
```

<a id="sym-1579682"></a>

## UTimecodeRegressionProvider::ReinitRegressionBuffer

Source/Runtime/TimeManagement/Private/Estimation/TimecodeRegressionProvider.cpp, строка 92 · function

```
void UTimecodeRegressionProvider::ReinitRegressionBuffer()
```

AST · строки 92–111

```
94 Вызывает check(IsInitialized())
96 Объявляет — UEngineCustomTimeStep* Timestep = OwningEngine->GetCustomTimeStep();
97 Объявляет — IClockedTimeStep* ClockedTimeStep = Timestep ? Cast<IClockedTimeStep>(Timestep) : nullptr;
98 Вызывает UE_CLOGF(Timestep && !ClockedTimeStep, LogTimeManagement, Error, "Current timestep %ls must implement the IClockedTimeStep in order to be used with UTimecodeRegressionProvider", *Timestep->GetName() )
103 Если (ClockedTimeStep)
105   Вызывает EstimationState.Emplace(FMath::Clamp(NumSampledFrames, 1, 65536), *TimecodeImpl, *ClockedTimeStep)
107 Иначе
109   Вызывает EstimationState.Reset()
```

<a id="sym-1579683"></a>

## UFixedFrameRateCustomTimeStep::UFixedFrameRateCustomTimeStep

Source/Runtime/TimeManagement/Private/FixedFrameRateCustomTimeStep.cpp, строка 12 · function

```
UFixedFrameRateCustomTimeStep::UFixedFrameRateCustomTimeStep(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1579684"></a>

## UFixedFrameRateCustomTimeStep::GetDisplayName

Source/Runtime/TimeManagement/Private/FixedFrameRateCustomTimeStep.cpp, строка 17 · function

```
FString UFixedFrameRateCustomTimeStep::GetDisplayName() const
```

AST · строки 17–24

```
19 Объявляет — const FString PlainName = GetFName().GetPlainNameString();
20 Объявляет — const FText FrameRate = GetFixedFrameRate().ToPrettyText();
21 Объявляет — const int32 NameIndex = GetFName().GetNumber();
23 Возвращает FString::Printf(TEXT("%s %s (%d)"), *PlainName, *FrameRate.ToString(), NameIndex)
```

<a id="sym-1579685"></a>

## UFixedFrameRateCustomTimeStep::WaitForFixedFrameRate

Source/Runtime/TimeManagement/Private/FixedFrameRateCustomTimeStep.cpp, строка 26 · function

```
void UFixedFrameRateCustomTimeStep::WaitForFixedFrameRate() const
```

AST · строки 26–59

```
28 Вызывает UpdateApplicationLastTime()
30 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
32 Объявляет — const FFrameRate FrameRate = GetFixedFrameRate();
35 Объявляет — const double DeltaRealTime = CurrentTime - FApp::GetLastTime();
36 Объявляет — const double WaitTime = FMath::Max(FrameRate.AsInterval() - DeltaRealTime, 0.0);
38 Объявляет — double ActualWaitTime = 0.0;
40 Объявляет — FSimpleScopeSecondsCounter ActualWaitTimeCounter(ActualWaitTime);
42 Если (WaitTime > 5.f / 1000.f)
44   Вызывает FPlatformProcess::SleepNoStats((float)WaitTime - 0.002f)
48 Объявляет — const double WaitEndTime = FApp::GetLastTime() + FApp::GetDeltaTime();
49 Цикл с условием — while (FPlatformTime::Seconds() < WaitEndTime)
51   Вызывает FPlatformProcess::SleepNoStats(0.f)
56 Вызывает FApp::SetDeltaTime(FrameRate.AsInterval())
57 Вызывает FApp::SetIdleTime(ActualWaitTime)
58 Вызывает FApp::SetCurrentTime(FApp::GetLastTime() + FApp::GetDeltaTime())
```

<a id="sym-1579686"></a>

## UFixedFrameRateCustomTimeStep::GetFixedFrameRate_PureVirtual

Source/Runtime/TimeManagement/Private/FixedFrameRateCustomTimeStep.cpp, строка 61 · function

```
FFrameRate UFixedFrameRateCustomTimeStep::GetFixedFrameRate_PureVirtual() const
```

Возвращает результат FFrameRate с аргументами 24, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FFrameRate(24, 1)
```

<a id="sym-1579687"></a>

## FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator

Source/Runtime/TimeManagement/Private/FrameNumberTimeEvaluator.cpp, строка 24 · function

```
FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator()
```

AST · строки 24–62

```
26 Объявляет — using namespace ExpressionParser;
28 Вызывает TimecodeTokenDefinitions.IgnoreWhitespace()
29 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeSymbol<FTimecodeDelimiter>)
30 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeSymbol<FDropcodeDelimiter>)
31 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeSymbol<FPlus>)
32 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeSymbol<FMinus>)
33 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeSymbol<FBracketStart>)
34 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeSymbol<FBracketEnd>)
35 Вызывает TimecodeTokenDefinitions.DefineToken(&ConsumeLocalizedNumber)
37 Вызывает FrameTokenDefinitions.IgnoreWhitespace()
38 Вызывает FrameTokenDefinitions.DefineToken(&ConsumeSymbol<FFrames>)
39 Вызывает FrameTokenDefinitions.DefineToken(&ConsumeSymbol<FPlus>)
40 Вызывает FrameTokenDefinitions.DefineToken(&ConsumeSymbol<FMinus>)
41 Вызывает FrameTokenDefinitions.DefineToken(&ConsumeSymbol<FStar>)
42 Вызывает FrameTokenDefinitions.DefineToken(&ConsumeLocalizedNumber)
44 Вызывает TimeTokenDefinitions.IgnoreWhitespace()
45 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeSymbol<FPlus>)
46 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeSymbol<FMinus>)
47 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeSymbol<FMillisecond>)
48 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeSymbol<FMinute>)
49 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeSymbol<FSecond>)
50 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeSymbol<FHour>)
51 Вызывает TimeTokenDefinitions.DefineToken(&ConsumeLocalizedNumber)
54 Вызывает TimecodeGrammar.DefineBinaryOperator<FTimecodeDelimiter>(5)
55 Вызывает TimecodeGrammar.DefineBinaryOperator<FDropcodeDelimiter>(5)
57 Вызывает TimeGrammar.DefineBinaryOperator<FPlus>(5)
58 Вызывает TimeGrammar.DefineBinaryOperator<FStar>(4)
60 Вызывает TimeJumpTable.MapBinary<FPlus>([](double A, double B) { return A + B; })
61 Вызывает TimeJumpTable.MapBinary<FStar>([](double A, double B) { return A * B; })
```

<a id="sym-1579688"></a>

## FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator::__anon3b67ed640102

Source/Runtime/TimeManagement/Private/FrameNumberTimeEvaluator.cpp, строка 60 · function

```
FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator::__anon3b67ed640102(double A, double B)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает A + B
```

<a id="sym-1579689"></a>

## FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator::__anon3b67ed640202

Source/Runtime/TimeManagement/Private/FrameNumberTimeEvaluator.cpp, строка 61 · function

```
FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator::__anon3b67ed640202(double A, double B)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает A * B
```

<a id="sym-1579690"></a>

## FFrameNumberTimeEvaluator::EvaluateTimecode

Source/Runtime/TimeManagement/Private/FrameNumberTimeEvaluator.cpp, строка 64 · function

```
TValueOrError<FFrameTime,FExpressionError> FFrameNumberTimeEvaluator::EvaluateTimecode(const TCHAR * InExpression,const FFrameRate & InDisplayFrameRate,const FFrameRate & InTickResolution,bool & OutDirectlyParsed) const
```

AST · строки 64–196

```
66 Записывает в OutDirectlyParsed значение false
69 Объявляет — using namespace ExpressionParser;
71 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TimecodeTokenDefinitions);
72 Если (!LexResult.IsValid())
74   Возвращает MakeError(LexResult.StealError())
77 Объявляет — TArray<FExpressionToken> Tokens = LexResult.StealValue();
82 Объявляет — bool bIsNegative = false;
83 Объявляет — bool bIsDropcode = false;
84 Цикл — for (int32 i = 0; i < Tokens.Num(); i++)
86   Объявляет — const FExpressionNode& Node = Tokens[i].Node;
87   Если (Node.Cast<FDropcodeDelimiter>())
89     Записывает в bIsDropcode значение true
90     Записывает в OutDirectlyParsed значение true
92   Иначе
92     Если (Node.Cast<FTimecodeDelimiter>())
94       Записывает в OutDirectlyParsed значение true
96     Иначе
96       Если (Node.Cast<FBracketStart>() || Node.Cast<FBracketEnd>() || Node.Cast<FPlus>() || Node.Cast<FMinus>() || Node.Cast<FStar>())
98         Если (Node.Cast<FMinus>())
101           Записывает в bIsNegative значение true
104         Вызывает Tokens.RemoveAt(i)
105         Операция — i--
110 Если (Tokens.Num() > 7)
112   Записывает в OutDirectlyParsed значение false
113   Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTimecode", "Format not recognized as Timecode"))
120 Объявляет — int32 Times[4];
121 Вызывает FMemory::Memzero(Times, sizeof(Times))
123 Объявляет — int32 NumTimeValuesParsed = 0;
124 Цикл — for (int32 i = Tokens.Num() - 1; i >= 0; i--)
126   Объявляет — const FExpressionNode& Node = Tokens[i].Node;
127   Если (i % 2 == 0)
130     Если (!Node.Cast<double>())
132       Записывает в OutDirectlyParsed значение false
133       Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTimecode", "Format not recognized as Timecode"))
136     Объявляет — int32 Value = FMath::Abs(FMath::RoundToInt((float)(*Tokens[i].Node.Cast<double>())));
137     Если (NumTimeValuesParsed < sizeof(Times) / sizeof(Times[0]))
139       Записывает в Times[NumTimeValuesParsed] значение Value
142     Операция — NumTimeValuesParsed++
144   Иначе
147     Если (!(Node.Cast<FTimecodeDelimiter>() || Node.Cast<FDropcodeDelimiter>()))
149       Записывает в OutDirectlyParsed значение false
150       Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTimecode", "Format not recognized as Timecode"))
155 Объявляет — int32 Hours = Times[3];
156 Объявляет — int32 Minutes = Times[2];
157 Объявляет — int32 Seconds = Times[1];
158 Объявляет — int32 Frames = Times[0];
161 Объявляет — const int32 MaxFrame = (int32)FMath::RoundToInt(InDisplayFrameRate.AsDecimal());
162 Если (MaxFrame > 0)
164   Цикл с условием — while (Frames >= MaxFrame)
166     Обновляет Seconds операцией += с 1
167     Обновляет Frames операцией -= с MaxFrame
172 Цикл с условием — while (Seconds >= 60)
174   Обновляет Minutes операцией += с 1
175   Обновляет Seconds операцией -= с 60
179 Цикл с условием — while (Minutes >= 60)
181   Обновляет Hours операцией += с 1
182   Обновляет Minutes операцией -= с 60
186 Объявляет — bool bDropFrameSupported = FTimecode::IsDropFormatTimecodeSupported(InDisplayFrameRate);
187 Объявляет — FTimecode Timecode(Hours, Minutes, Seconds, Frames, bIsDropcode && bDropFrameSupported);
189 Объявляет — FFrameNumber TotalFrames = FFrameRate::TransformTime(FFrameTime(Timecode.ToFrameNumber(InDisplayFrameRate)), InDisplayFrameRate, InTickResolution).RoundToFrame();
190 Если (bIsNegative)
192   Записывает в TotalFrames значение -TotalFrames
195 Возвращает MakeValue(TotalFrames)
```

<a id="sym-1579691"></a>

## FFrameNumberTimeEvaluator::EvaluateFrame

Source/Runtime/TimeManagement/Private/FrameNumberTimeEvaluator.cpp, строка 198 · function

```
TValueOrError<FFrameTime,FExpressionError> FFrameNumberTimeEvaluator::EvaluateFrame(const TCHAR * InExpression,const FFrameRate & InDisplayFrameRate,const FFrameRate & InTickResolution,bool & OutDirectlyParsed) const
```

AST · строки 198–251

```
200 Объявляет — using namespace ExpressionParser;
201 Записывает в OutDirectlyParsed значение false
203 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, FrameTokenDefinitions);
204 Если (!LexResult.IsValid())
206   Возвращает MakeError(LexResult.StealError())
209 Объявляет — TArray<FExpressionToken> Tokens = LexResult.StealValue();
210 Объявляет — bool bIsNegative = false;
211 Цикл — for (int32 i = 0; i < Tokens.Num(); i++)
213   Объявляет — const FExpressionNode& Node = Tokens[i].Node;
214   Если (Node.Cast<FFrames>())
220     Записывает в OutDirectlyParsed значение true
221     Вызывает Tokens.RemoveAt(i)
222     Операция — i--
224   Иначе
224     Если (Node.Cast<FMinus>() || Node.Cast<FStar>())
226       Если (Node.Cast<FMinus>())
228         Записывает в bIsNegative значение true
231       Вызывает Tokens.RemoveAt(i)
232       Операция — i--
237 Если (Tokens.Num() != 1)
239   Записывает в OutDirectlyParsed значение false
240   Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedFrame", "Format not recognized as a Frame number"))
243 Объявляет — FFrameNumber Frame = FFrameTime::FromDecimal(*Tokens[0].Node.Cast<double>()).FrameNumber;
244 Если (bIsNegative)
246   Записывает в Frame значение -Frame
249 Объявляет — FFrameTime Result = FFrameRate::TransformTime(Frame, InDisplayFrameRate, InTickResolution);
250 Возвращает MakeValue(Result)
```

<a id="sym-1579692"></a>

## FFrameNumberTimeEvaluator::EvaluateTime

Source/Runtime/TimeManagement/Private/FrameNumberTimeEvaluator.cpp, строка 253 · function

```
TValueOrError<FFrameTime,FExpressionError> FFrameNumberTimeEvaluator::EvaluateTime(const TCHAR * InExpression,FFrameRate InFrameRate,bool & OutDirectlyParsed) const
```

AST · строки 253–408

```
255 Объявляет — using namespace ExpressionParser;
256 Записывает в OutDirectlyParsed значение false
258 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> LexResult = ExpressionParser::Lex(InExpression, TimeTokenDefinitions);
259 Если (!LexResult.IsValid())
261   Возвращает MakeError(LexResult.StealError())
265 Объявляет — TArray<FExpressionToken> Tokens = LexResult.StealValue();
266 Объявляет — bool bIsNegative = false;
267 Цикл — for (int32 i = 0; i < Tokens.Num(); i++)
269   Объявляет — const FExpressionNode& Node = Tokens[i].Node;
271   Если (Node.Cast<FMinus>() || Node.Cast<FPlus>())
273     Если (Node.Cast<FMinus>())
276       Записывает в bIsNegative значение true
279     Вызывает Tokens.RemoveAt(i)
280     Операция — i--
288 Если (Tokens.Num() > 1)
291   Если (Tokens.Num() % 2 != 0)
293     Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTimeMismatch", "Mismatched number of units and numeric tokens"))
296   Цикл — for (int32 i = 1; i < Tokens.Num(); i += 2)
298     Объявляет — FStringToken Context = Tokens[i].Context;
299     Объявляет — const FExpressionNode& Node = Tokens[i].Node;
301     Если (!(Node.Cast<FHour>() || Node.Cast<FMinute>() || Node.Cast<FSecond>() || Node.Cast<FMillisecond>()))
304       Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTime", "Format not recognized as a time"))
308     Объявляет — const FExpressionNode& PrevNode = Tokens[i - 1].Node;
309     Если (!PrevNode.Cast<double>())
312       Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTime", "Format not recognized as a time"))
318     Объявляет — int32 CurrentIndex = i;
319     Если (Node.Cast<FHour>())
321       Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), ++i)
322       Вызывает Tokens.Insert(FExpressionToken(Context, 60.0), ++i)
323       Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), ++i)
324       Вызывает Tokens.Insert(FExpressionToken(Context, 60.0), ++i)
325       Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), ++i)
326       Вызывает Tokens.Insert(FExpressionToken(Context, 1000.0), ++i)
328     Иначе
328       Если (Node.Cast<FMinute>())
330         Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), ++i)
331         Вызывает Tokens.Insert(FExpressionToken(Context, 60.0), ++i)
332         Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), ++i)
333         Вызывает Tokens.Insert(FExpressionToken(Context, 1000.0), ++i)
335       Иначе
335         Если (Node.Cast<FSecond>())
337           Вызывает Tokens.Insert(FExpressionToken(Context, FStar()), ++i)
338           Вызывает Tokens.Insert(FExpressionToken(Context, 1000.0), ++i)
340         Иначе
340           Если (Node.Cast<FMillisecond>())
345     Вызывает Tokens.RemoveAt(CurrentIndex)
346     Операция — i--
348     Если (i != Tokens.Num() - 1)
351       Вызывает Tokens.Insert(FExpressionToken(Context, FPlus()), ++i)
359   Записывает в OutDirectlyParsed значение true
361 Иначе
364   Если (Tokens.Num() > 0)
366     Объявляет — const FExpressionNode& Node = Tokens[0].Node;
367     Если (const auto* Numeric = Node.Cast<double>())
369       Объявляет — double SignedNumeric = bIsNegative ? -(*Numeric) : *Numeric;
370       Объявляет — FFrameTime Result = InFrameRate.AsFrameNumber(SignedNumeric);
371       Возвращает MakeValue(Result)
376   Записывает в OutDirectlyParsed значение false
377   Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTime", "Format not recognized as a time"))
380 Объявляет — TValueOrError<TArray<FCompiledToken>, FExpressionError> CompilationResult = ExpressionParser::Compile(MoveTemp(Tokens), TimeGrammar);
381 Если (!CompilationResult.IsValid())
383   Записывает в OutDirectlyParsed значение false
384   Возвращает MakeError(CompilationResult.StealError())
387 Объявляет — TOperatorEvaluationEnvironment<> Env(TimeJumpTable, nullptr);
388 Объявляет — TValueOrError<FExpressionNode, FExpressionError> MillisecondEvaluationResult = ExpressionParser::Evaluate(CompilationResult.GetValue(), Env);
389 Если (!MillisecondEvaluationResult.IsValid())
391   Записывает в OutDirectlyParsed значение false
392   Возвращает MakeError(MillisecondEvaluationResult.GetError())
395 Объявляет — auto& Node = MillisecondEvaluationResult.GetValue();
397 Если (const auto* Numeric = Node.Cast<double>())
399   Объявляет — double SignedNumeric = bIsNegative ? -(*Numeric) : *Numeric;
401   Объявляет — FFrameTime Result = InFrameRate.AsFrameNumber(SignedNumeric / 1000);
402   Возвращает MakeValue(Result)
405 Записывает в OutDirectlyParsed значение false
406 Возвращает MakeError(NSLOCTEXT("TimeManagement", "UnrecognizedTimeResult", "Unrecognized result returned from expression"))
```

<a id="sym-1579693"></a>

## UGenlockedCustomTimeStep::UpdateAppTimes

Source/Runtime/TimeManagement/Private/GenlockedCustomTimeStep.cpp, строка 14 · function

```
void UGenlockedCustomTimeStep::UpdateAppTimes(const double & TimeBeforeSync,const double & TimeAfterSync) const
```

AST · строки 14–35

```
18 Объявляет — double ActualDeltaTime;
21 Если (IsLastSyncDataValid() && (GetLastSyncCountDelta() > 0))
23   Записывает в ActualDeltaTime значение GetLastSyncCountDelta() * GetSyncRate().AsInterval()
25 Иначе
28   Записывает в ActualDeltaTime значение GetFixedFrameRate().AsInterval()
32 Вызывает FApp::SetCurrentTime(TimeAfterSync)
33 Вызывает FApp::SetIdleTime((TimeAfterSync - TimeBeforeSync) - (ActualDeltaTime - GetFixedFrameRate().AsInterval()))
34 Вызывает FApp::SetDeltaTime(ActualDeltaTime)
```

<a id="sym-1579694"></a>

## UGenlockedCustomTimeStep::GetExpectedSyncCountDelta

Source/Runtime/TimeManagement/Private/GenlockedCustomTimeStep.cpp, строка 37 · function

```
uint32 UGenlockedCustomTimeStep::GetExpectedSyncCountDelta() const
```

AST · строки 37–43

```
41 Объявляет — const FFrameRate DeltaFrameRate = GetSyncRate() / GetFixedFrameRate();
42 Возвращает FMath::RoundToInt32(DeltaFrameRate.AsDecimal())
```

<a id="sym-1579695"></a>

## UGenlockedFixedRateCustomTimeStep::UGenlockedFixedRateCustomTimeStep

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 8 · function

```
UGenlockedFixedRateCustomTimeStep::UGenlockedFixedRateCustomTimeStep(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–16

```
9 Инициализирует — : Super(ObjectInitializer) , FrameRate(24,1) , bShouldBlock(true) , bForceSingleFrameDeltaTime(false) , LastSyncCountDelta(0) , QuantizedCurrentTime(0.0)
15 Пустое тело функции.
```

<a id="sym-1579696"></a>

## UGenlockedFixedRateCustomTimeStep::Initialize

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 18 · function

```
bool UGenlockedFixedRateCustomTimeStep::Initialize(UEngine * InEngine)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-1579697"></a>

## UGenlockedFixedRateCustomTimeStep::Shutdown

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 23 · function

```
void UGenlockedFixedRateCustomTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-1579698"></a>

## UGenlockedFixedRateCustomTimeStep::UpdateTimeStep

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 28 · function

```
bool UGenlockedFixedRateCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

AST · строки 28–35

```
30 Вызывает UpdateApplicationLastTime()
31 Вызывает WaitForSync()
32 Вызывает UpdateAppTimes(QuantizedCurrentTime-LastIdleTime, QuantizedCurrentTime)
34 Возвращает false
```

<a id="sym-1579699"></a>

## UGenlockedFixedRateCustomTimeStep::GetSynchronizationState

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 37 · function

```
ECustomTimeStepSynchronizationState UGenlockedFixedRateCustomTimeStep::GetSynchronizationState() const
```

AST · строки 37–40

```
39 Возвращает ECustomTimeStepSynchronizationState::Synchronized
```

<a id="sym-1579700"></a>

## UGenlockedFixedRateCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 42 · function

```
FFrameRate UGenlockedFixedRateCustomTimeStep::GetFixedFrameRate() const
```

AST · строки 42–45

```
44 Возвращает FrameRate
```

<a id="sym-1579701"></a>

## UGenlockedFixedRateCustomTimeStep::GetLastSyncCountDelta

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 47 · function

```
uint32 UGenlockedFixedRateCustomTimeStep::GetLastSyncCountDelta() const
```

AST · строки 47–50

```
49 Возвращает LastSyncCountDelta
```

<a id="sym-1579702"></a>

## UGenlockedFixedRateCustomTimeStep::IsLastSyncDataValid

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 52 · function

```
bool UGenlockedFixedRateCustomTimeStep::IsLastSyncDataValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-1579703"></a>

## UGenlockedFixedRateCustomTimeStep::WaitForSync

Source/Runtime/TimeManagement/Private/GenlockedFixedRateCustomTimeStep.cpp, строка 57 · function

```
bool UGenlockedFixedRateCustomTimeStep::WaitForSync()
```

AST · строки 57–128

```
59 Объявляет — const double FramePeriod = GetFixedFrameRate().AsInterval();
60 Объявляет — double CurrentPlatformTime = FPlatformTime::Seconds();
61 Объявляет — double DeltaRealTime = CurrentPlatformTime - FApp::GetLastTime();
64 Если (DeltaRealTime < 0)
66   Вызывает FApp::SetCurrentTime(CurrentPlatformTime)
67   Вызывает FApp::UpdateLastTime()
68   Записывает в DeltaRealTime значение CurrentPlatformTime - FApp::GetLastTime()
71 Вызывает checkSlow(DeltaRealTime >= 0)
73 Записывает в LastIdleTime значение FramePeriod - DeltaRealTime
75 Если (bShouldBlock)
78   Если (LastIdleTime > 0.f)
81     Если (LastIdleTime > 5.f / 1000.f)
83       Вызывает FPlatformProcess::SleepNoStats((float)LastIdleTime - 0.002f)
88     Объявляет — const double WaitEndTime = FApp::GetLastTime() + FramePeriod;
90     Цикл с условием — while (FPlatformTime::Seconds() < WaitEndTime)
92       Вызывает FPlatformProcess::SleepNoStats(0.f)
96     Записывает в CurrentPlatformTime значение FPlatformTime::Seconds()
97     Вызывает FApp::SetIdleTimeOvershoot(CurrentPlatformTime - WaitEndTime)
100     Записывает в DeltaRealTime значение CurrentPlatformTime - FApp::GetLastTime()
105 Обновляет DeltaRealTime операцией += с 1e-4
108 Записывает в LastSyncCountDelta значение uint32(FMath::Min(FMath::Floor(DeltaRealTime / FramePeriod), double(MAX_uint32)))
110 Если (bShouldBlock)
112   Вызывает ensure(LastSyncCountDelta > 0)
114 Иначе
114   Если (LastSyncCountDelta < 1)
116     Записывает в LastSyncCountDelta значение 1
119 Если (bForceSingleFrameDeltaTime)
121   Записывает в LastSyncCountDelta значение 1
125 Записывает в QuantizedCurrentTime значение FApp::GetLastTime() + LastSyncCountDelta * FramePeriod
127 Возвращает true
```

<a id="sym-1579704"></a>

## __anon5abd0f4f0111::GetValidGenlock

Source/Runtime/TimeManagement/Private/GenlockedTimecodeProvider.cpp, строка 12 · function

```
const UGenlockedCustomTimeStep * __anon5abd0f4f0111::GetValidGenlock()
```

AST · строки 12–29

```
14 Если (!GEngine)
16   Возвращает nullptr
19 Объявляет — const UGenlockedCustomTimeStep* Genlock = Cast<UGenlockedCustomTimeStep>(GEngine->GetCustomTimeStep());
21 Если (!Genlock || !Genlock->IsLastSyncDataValid() || (Genlock->GetSynchronizationState() == ECustomTimeStepSynchronizationState::Error))
25   Возвращает nullptr
28 Возвращает Genlock
```

<a id="sym-1579705"></a>

## __anon5abd0f4f0111::CalcRoundedRateRatio

Source/Runtime/TimeManagement/Private/GenlockedTimecodeProvider.cpp, строка 31 · function

```
bool __anon5abd0f4f0111::CalcRoundedRateRatio(const FFrameRate & RateA,const FFrameRate & RateB,double & OutRatio)
```

AST · строки 31–50

```
33 Объявляет — const double FpsA = RateA.AsDecimal();
34 Объявляет — const double FpsB = RateB.AsDecimal();
37 Если (FMath::IsNearlyEqual(FpsB, 0.0))
39   Возвращает false
42 Объявляет — const double ExactSyncsPerTcFrame = FpsA / FpsB;
43 Записывает в OutRatio значение FMath::RoundHalfFromZero(ExactSyncsPerTcFrame)
48 Объявляет — constexpr double MaxRoundingError = 0.01;
49 Возвращает FMath::IsNearlyEqual(OutRatio, ExactSyncsPerTcFrame, MaxRoundingError)
```

<a id="sym-1579706"></a>

## UGenlockedTimecodeProvider::CorrectFromGenlock

Source/Runtime/TimeManagement/Private/GenlockedTimecodeProvider.cpp, строка 53 · function

```
FQualifiedFrameTime UGenlockedTimecodeProvider::CorrectFromGenlock(FQualifiedFrameTime & InFrameTime,const UGenlockedCustomTimeStep * Genlock)
```

AST · строки 53–82

```
55 Вызывает check(Genlock)
59 Объявляет — double SyncsPerTcFrame;
60 Объявляет — const FFrameRate GenlockRate = Genlock->GetSyncRate();
62 Если (!CalcRoundedRateRatio(GenlockRate, InFrameTime.Rate, SyncsPerTcFrame))
64   Возвращает InFrameTime
68 Если (FMath::IsNearlyEqual(SyncsPerTcFrame, 0.0))
70   Возвращает InFrameTime
73 Объявляет — const double TcFramesPerSync = 1.0 / SyncsPerTcFrame;
76 Объявляет — const double ExtraTcFrames = TcFramesPerSync * Genlock->GetLastSyncCountDelta();
79 Объявляет — const FFrameTime NewFrameTime = InFrameTime.Time.FromDecimal(ExtraTcFrames + InFrameTime.Time.AsDecimal());
81 Возвращает FQualifiedFrameTime(NewFrameTime, InFrameTime.Rate)
```

<a id="sym-1579707"></a>

## UGenlockedTimecodeProvider::FetchAndUpdate

Source/Runtime/TimeManagement/Private/GenlockedTimecodeProvider.cpp, строка 84 · function

```
void UGenlockedTimecodeProvider::FetchAndUpdate()
```

AST · строки 84–134

```
86 Объявляет — FQualifiedFrameTime FetchedFrameTime;
88 Объявляет — bool bFetchedFrameTimeChanged = false;
91 Если (FetchTimecode(FetchedFrameTime))
93   Записывает в bFetchedFrameTimeChanged значение !FMath::IsNearlyEqual(LastFetchedFrameTime.AsSeconds(), FetchedFrameTime.AsSeconds(), 1e-3)
95   Записывает в LastFetchedFrameTime значение FetchedFrameTime
99   Если (bFetchedFrameTimeChanged)
101     Записывает в LastFrameTime значение FetchedFrameTime
106 Если (bUseGenlockToCount)
109   Если (const UGenlockedCustomTimeStep* Genlock = GetValidGenlock())
112     Если (!bFetchedFrameTimeChanged)
114       Записывает в LastFrameTime значение CorrectFromGenlock(LastFrameTime, Genlock)
121     Если (!FMath::IsNearlyEqual(LastFrameTime.Rate.AsDecimal(), Genlock->GetFixedFrameRate().AsDecimal(), 0.01))
123       Объявляет — double RateRatio;
124       Объявляет — FFrameRate GenlockRate = Genlock->GetFixedFrameRate();
126       Если (CalcRoundedRateRatio(GenlockRate, LastFrameTime.Rate, RateRatio))
128         Записывает в LastFrameTime.Rate.Numerator значение FMath::TruncToInt32(LastFrameTime.Rate.Numerator * RateRatio)
129         Записывает в LastFrameTime.Time значение FFrameTime::FromDecimal(LastFrameTime.Time.AsDecimal() * RateRatio)
```

<a id="sym-1579708"></a>

## UGenlockedTimecodeProvider::GetQualifiedFrameTime

Source/Runtime/TimeManagement/Private/GenlockedTimecodeProvider.cpp, строка 136 · function

```
FQualifiedFrameTime UGenlockedTimecodeProvider::GetQualifiedFrameTime() const
```

AST · строки 136–139

```
138 Возвращает LastFrameTime
```

<a id="sym-1579709"></a>

## ITimedDataInput::ConvertSecondOffsetInFrameOffset

Source/Runtime/TimeManagement/Private/ITimedDataInput.cpp, строка 10 · function

```
double ITimedDataInput::ConvertSecondOffsetInFrameOffset(double Seconds,FFrameRate Rate)
```

AST · строки 10–13

```
12 Возвращает Rate.AsFrameTime(Seconds).AsDecimal()
```

<a id="sym-1579710"></a>

## ITimedDataInput::ConvertFrameOffsetInSecondOffset

Source/Runtime/TimeManagement/Private/ITimedDataInput.cpp, строка 16 · function

```
double ITimedDataInput::ConvertFrameOffsetInSecondOffset(double Frames,FFrameRate Rate)
```

AST · строки 16–19

```
18 Возвращает Rate.AsSeconds(FFrameTime::FromDecimal(Frames))
```

<a id="sym-1579711"></a>

## ITimedDataInput::ConvertSecondOffsetInFrameOffset

Source/Runtime/TimeManagement/Private/ITimedDataInput.cpp, строка 21 · function

```
double ITimedDataInput::ConvertSecondOffsetInFrameOffset(double Seconds) const
```

AST · строки 21–25

```
23 Объявляет — const FFrameRate FrameRate = GetFrameRate();
24 Возвращает ITimedDataInput::ConvertSecondOffsetInFrameOffset(Seconds, FrameRate)
```

<a id="sym-1579712"></a>

## ITimedDataInput::ConvertFrameOffsetInSecondOffset

Source/Runtime/TimeManagement/Private/ITimedDataInput.cpp, строка 27 · function

```
double ITimedDataInput::ConvertFrameOffsetInSecondOffset(double Frames) const
```

AST · строки 27–31

```
29 Объявляет — const FFrameRate FrameRate = GetFrameRate();
30 Возвращает ITimedDataInput::ConvertFrameOffsetInSecondOffset(Frames, FrameRate)
```

<a id="sym-1579713"></a>

## UE::TimeManagement::AddSampleAndUpdateSums

Source/Runtime/TimeManagement/Private/Misc/CachedLinearRegressionSums.cpp, строка 7 · function

```
void UE::TimeManagement::AddSampleAndUpdateSums(const FVector2d & InSample,TModuloCircularBuffer<FVector2d> & InSamples,FLinearRegressionArgs & InCachedArguments)
```

AST · строки 7–28

```
9 Если (const FVector2d* OldestSample = InSamples.GetNextReplacedItem())
11   Обновляет InCachedArguments.SumX операцией -= с OldestSample->X
12   Обновляет InCachedArguments.SumY операцией -= с OldestSample->Y
13   Обновляет InCachedArguments.SumXxY операцией -= с OldestSample->X * OldestSample->Y
14   Обновляет InCachedArguments.SumOfSquaredXes операцией -= с FMath::Square(OldestSample->X)
16   Вызывает InSamples.Add(InSample)
18 Иначе
20   Операция — ++InCachedArguments.Num
21   Вызывает InSamples.Add(InSample)
24 Обновляет InCachedArguments.SumX операцией += с InSample.X
25 Обновляет InCachedArguments.SumY операцией += с InSample.Y
26 Обновляет InCachedArguments.SumXxY операцией += с InSample.X * InSample.Y
27 Обновляет InCachedArguments.SumOfSquaredXes операцией += с FMath::Square(InSample.X)
```

<a id="sym-1579714"></a>

## UE::TimeManagement::ComputeLinearRegressionSlopeAndOffset

Source/Runtime/TimeManagement/Private/Misc/LinearRegression.cpp, строка 7 · function

```
bool UE::TimeManagement::ComputeLinearRegressionSlopeAndOffset(const FLinearRegressionArgs & InArgs,double & OutSlope,double & OutOffset)
```

AST · строки 7–29

```
13 Объявляет — const double Variance = InArgs.Num == 0 ? 0.0 : InArgs.SumOfSquaredXes - (FMath::Square(InArgs.SumX) / InArgs.Num);
14 Если (FMath::IsNearlyZero(Variance))
16   Записывает в OutSlope значение 0.0
19   Записывает в OutOffset значение InArgs.Num == 0 ? 0 : InArgs.SumY / InArgs.Num
20   Возвращает false
24 Объявляет — const double TargetX = InArgs.SumX / InArgs.Num;
25 Объявляет — const double TargetY = InArgs.SumY / InArgs.Num;
26 Записывает в OutSlope значение (InArgs.SumXxY - (InArgs.SumX * InArgs.SumY) / InArgs.Num) / Variance
27 Записывает в OutOffset значение TargetY - OutSlope * TargetX
28 Возвращает true
```

<a id="sym-1579715"></a>

## UE::TimeManagement::ComputeLinearRegressionInputArgs

Source/Runtime/TimeManagement/Private/Misc/LinearRegression.cpp, строка 31 · function

```
FLinearRegressionArgs UE::TimeManagement::ComputeLinearRegressionInputArgs(const TConstArrayView<FVector2d> & InBuffer)
```

AST · строки 31–49

```
33 Объявляет — FLinearRegressionArgs Result;
35 Записывает в Result.Num значение InBuffer.Num()
36 Если (Result.Num <= 0)
38   Возвращает Result
41 Перебор — for (const FVector2d& Sample : InBuffer)
43   Обновляет Result.SumX операцией += с Sample.X
44   Обновляет Result.SumY операцией += с Sample.Y
45   Обновляет Result.SumXxY операцией += с Sample.X * Sample.Y
46   Обновляет Result.SumOfSquaredXes операцией += с FMath::Square(Sample.X)
48 Возвращает Result
```

<a id="sym-1579716"></a>

## UMusicalTimeFunctionLibrary::IsValid

Source/Runtime/TimeManagement/Private/MusicalTimeFunctionLibrary.cpp, строка 8 · function

```
bool UMusicalTimeFunctionLibrary::IsValid(const FMusicalTime & InMusicalTime)
```

Возвращает результат InMusicalTime.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает InMusicalTime.IsValid()
```

<a id="sym-1579717"></a>

## UMusicalTimeFunctionLibrary::FractionalBeatsInBar

Source/Runtime/TimeManagement/Private/MusicalTimeFunctionLibrary.cpp, строка 13 · function

```
float UMusicalTimeFunctionLibrary::FractionalBeatsInBar(const FMusicalTime & InMusicalTime)
```

Возвращает результат InMusicalTime.FractionalBeatInBar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает InMusicalTime.FractionalBeatInBar()
```

<a id="sym-1579718"></a>

## UMusicalTimeFunctionLibrary::FractionalBars

Source/Runtime/TimeManagement/Private/MusicalTimeFunctionLibrary.cpp, строка 18 · function

```
float UMusicalTimeFunctionLibrary::FractionalBars(const FMusicalTime & InMusicalTime)
```

Возвращает результат InMusicalTime.FractionalBar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает InMusicalTime.FractionalBar()
```

<a id="sym-1579719"></a>

## UMusicalTimeFunctionLibrary::BarAndBeat

Source/Runtime/TimeManagement/Private/MusicalTimeFunctionLibrary.cpp, строка 23 · function

```
void UMusicalTimeFunctionLibrary::BarAndBeat(const FMusicalTime & InMusicalTime,int & OutBar,float & OutFractionalBeatInBar)
```

AST · строки 23–27

```
25 Записывает в OutBar значение InMusicalTime.Bar
26 Записывает в OutFractionalBeatInBar значение InMusicalTime.FractionalBeatInBar()
```

<a id="sym-1579720"></a>

## UE::TimeManagement::END_DEFINE_SPEC

Source/Runtime/TimeManagement/Private/Tests/LinearRegressionTests.spec.cpp, строка 13 · prototype

```
UE::TimeManagement::END_DEFINE_SPEC(FLinearRegressionSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-1579721"></a>

## UE::TimeManagement::FLinearRegressionSpec::Define

Source/Runtime/TimeManagement/Private/Tests/LinearRegressionTests.spec.cpp, строка 15 · function

```
void UE::TimeManagement::FLinearRegressionSpec::Define()
```

AST · строки 15–60

```
17 Вызывает BeforeEach([this] { SampleBuffer = TModuloCircularBuffer<FVector2d>(5); })
22 Вызывает It("Simple regression", [this] { SampleBuffer.Add(FVector2d(0.25, 1)); SampleBuffer.Add(FVector2d(0.5, 2)); SampleBuffer.Add(FVector2d(1.0, 4)); FLinearFunction Function; ComputeLinearRegressionSlopeAndOffset( ComputeLinearRegressionInputArgs(SampleBuffer.AsUnorderedView()), Function ); TestEqual(TEXT("(-0.25, -1)"), Function.Evaluate(-0.25), -1.0); TestEqual(TEXT("(0, 0)"), Function.Evaluate(0.0), 0.0); TestEqual(TEXT("(0.75, 3)"), Function.Evaluate(0.75), 3.0); TestEqual(TEXT("(1.25, 5)"), Function.Evaluate(1.25), 5.0); })
40 Вызывает It("Full buffer", [this] { SampleBuffer.Add(FVector2d(0, 0)); // This will be replaced, intentionally does not lie on a line with the other elements SampleBuffer.Add(FVector2d(1, 20)); SampleBuffer.Add(FVector2d(2, 30)); SampleBuffer.Add(FVector2d(3, 40)); SampleBuffer.Add(FVector2d(4, 50)); SampleBuffer.Add(FVector2d(5, 60)); // This should replace (0,0) and make the function y = 10 + 10x. FLinearFunction Function; ComputeLinearRegressionSlopeAndOffset( ComputeLinearRegressionInputArgs(SampleBuffer.AsUnorderedView()), Function ); TestEqual(TEXT("(-1, 0)"), Function.Evaluate(-1.0), 0.0); TestEqual(TEXT("(0, 10)"), Function.Evaluate(0.0), 10.0); TestEqual(TEXT("(0.5, 15)"), Function.Evaluate(0.5), 15.0); TestEqual(TEXT("(6, 70)"), Function.Evaluate(6), 70.0); })
```

<a id="sym-1579722"></a>

## UE::TimeManagement::FLinearRegressionSpec::Define::__anon1aa671380102

Source/Runtime/TimeManagement/Private/Tests/LinearRegressionTests.spec.cpp, строка 18 · function

```
UE::TimeManagement::FLinearRegressionSpec::Define::__anon1aa671380102
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [this]
19 Записывает в SampleBuffer значение TModuloCircularBuffer<FVector2d>(5)
```

<a id="sym-1579723"></a>

## UE::TimeManagement::FLinearRegressionSpec::Define::__anon1aa671380202

Source/Runtime/TimeManagement/Private/Tests/LinearRegressionTests.spec.cpp, строка 23 · function

```
UE::TimeManagement::FLinearRegressionSpec::Define::__anon1aa671380202
```

Лямбда AST · строки 23–38

```
22 Захват лямбды — [this]
24 Вызывает SampleBuffer.Add(FVector2d(0.25, 1))
25 Вызывает SampleBuffer.Add(FVector2d(0.5, 2))
26 Вызывает SampleBuffer.Add(FVector2d(1.0, 4))
28 Объявляет — FLinearFunction Function;
29 Вызывает ComputeLinearRegressionSlopeAndOffset( ComputeLinearRegressionInputArgs(SampleBuffer.AsUnorderedView()), Function )
34 Вызывает TestEqual(TEXT("(-0.25, -1)"), Function.Evaluate(-0.25), -1.0)
35 Вызывает TestEqual(TEXT("(0, 0)"), Function.Evaluate(0.0), 0.0)
36 Вызывает TestEqual(TEXT("(0.75, 3)"), Function.Evaluate(0.75), 3.0)
37 Вызывает TestEqual(TEXT("(1.25, 5)"), Function.Evaluate(1.25), 5.0)
```

<a id="sym-1579724"></a>

## UE::TimeManagement::FLinearRegressionSpec::Define::__anon1aa671380302

Source/Runtime/TimeManagement/Private/Tests/LinearRegressionTests.spec.cpp, строка 41 · function

```
UE::TimeManagement::FLinearRegressionSpec::Define::__anon1aa671380302
```

Лямбда AST · строки 41–59

```
40 Захват лямбды — [this]
42 Вызывает SampleBuffer.Add(FVector2d(0, 0))
43 Вызывает SampleBuffer.Add(FVector2d(1, 20))
44 Вызывает SampleBuffer.Add(FVector2d(2, 30))
45 Вызывает SampleBuffer.Add(FVector2d(3, 40))
46 Вызывает SampleBuffer.Add(FVector2d(4, 50))
47 Вызывает SampleBuffer.Add(FVector2d(5, 60))
49 Объявляет — FLinearFunction Function;
50 Вызывает ComputeLinearRegressionSlopeAndOffset( ComputeLinearRegressionInputArgs(SampleBuffer.AsUnorderedView()), Function )
55 Вызывает TestEqual(TEXT("(-1, 0)"), Function.Evaluate(-1.0), 0.0)
56 Вызывает TestEqual(TEXT("(0, 10)"), Function.Evaluate(0.0), 10.0)
57 Вызывает TestEqual(TEXT("(0.5, 15)"), Function.Evaluate(0.5), 15.0)
58 Вызывает TestEqual(TEXT("(6, 70)"), Function.Evaluate(6), 70.0)
```

<a id="sym-1579725"></a>

## __anon9eb1550f0111::IsNearlyEqual

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 28 · function

```
bool __anon9eb1550f0111::IsNearlyEqual(FFrameTime Actual,FFrameTime Expected)
```

AST · строки 28–31

```
30 Возвращает Actual.FrameNumber == Expected.FrameNumber && FMath::IsNearlyEqual(Actual.GetSubFrame(), Expected.GetSubFrame(), KINDA_SMALL_NUMBER)
```

<a id="sym-1579726"></a>

## FFrameTimeComparisonTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 35 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameTimeComparisonTest,"System.Core.Time.Comparison",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameTimeComparisonTest::RunTest(const FString & Parameters)
```

AST · строки 35–83

```
37 Объявляет — const int32 NumFrames = UE_ARRAY_COUNT(TestTimes);
39 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
41   Объявляет — FFrameTime RHS = TestTimes[Index];
44   Цикл — for (int32 OtherIndex = 0; OtherIndex < Index; ++OtherIndex)
46     Объявляет — FFrameTime LHS = TestTimes[OtherIndex];
48     Вызывает ensureAlwaysMsgf( LHS < RHS, TEXT("  %d (+%0.3f) <   %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
49     Вызывает ensureAlwaysMsgf( LHS <= RHS, TEXT("  %d (+%0.3f) <=  %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
50     Вызывает ensureAlwaysMsgf(!(LHS > RHS), TEXT("!(%d (+%0.3f) >  %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
51     Вызывает ensureAlwaysMsgf(!(LHS >= RHS), TEXT("!(%d (+%0.3f) >= %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
52     Вызывает ensureAlwaysMsgf( LHS != RHS, TEXT("  %d (+%0.3f) != %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
53     Вызывает ensureAlwaysMsgf(!(LHS == RHS), TEXT("!(%d (+%0.3f) == %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
58   Объявляет — FFrameTime LHS = TestTimes[Index];
59   Вызывает ensureAlwaysMsgf(!(LHS < RHS), TEXT("!(%d (+%0.3f) <   %d (+%0.3f))"),LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
60   Вызывает ensureAlwaysMsgf( LHS <= RHS, TEXT("  %d (+%0.3f) <=  %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
61   Вызывает ensureAlwaysMsgf(!(LHS > RHS), TEXT("!(%d (+%0.3f) >  %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
62   Вызывает ensureAlwaysMsgf( LHS >= RHS, TEXT("  %d (+%0.3f) >= %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
63   Вызывает ensureAlwaysMsgf(!(LHS != RHS), TEXT("!(%d (+%0.3f) != %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
64   Вызывает ensureAlwaysMsgf( LHS == RHS, TEXT("  %d (+%0.3f) == %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
68   Цикл — for (int32 OtherIndex = Index + 1; OtherIndex < NumFrames; ++OtherIndex)
70     Объявляет — FFrameTime LHS = TestTimes[OtherIndex];
72     Вызывает ensureAlwaysMsgf(!(LHS < RHS), TEXT("!(%d (+%0.3f) <   %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
73     Вызывает ensureAlwaysMsgf(!(LHS <= RHS), TEXT("!(%d (+%0.3f) <=  %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
74     Вызывает ensureAlwaysMsgf( LHS > RHS, TEXT("  %d (+%0.3f) >  %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
75     Вызывает ensureAlwaysMsgf( LHS >= RHS, TEXT("  %d (+%0.3f) >= %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
76     Вызывает ensureAlwaysMsgf( LHS != RHS, TEXT("  %d (+%0.3f) != %d (+%0.3f)"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
77     Вызывает ensureAlwaysMsgf(!(LHS == RHS), TEXT("!(%d (+%0.3f) == %d (+%0.3f))"), LHS.GetFrame().Value, LHS.GetSubFrame(), RHS.GetFrame().Value, RHS.GetSubFrame())
82 Возвращает true
```

<a id="sym-1579727"></a>

## FFrameTimeToSecondsTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 86 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameTimeToSecondsTest,"System.Core.Time.ToSeconds",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameTimeToSecondsTest::RunTest(const FString & Parameters)
```

AST · строки 86–116

```
88 Объявляет — const int32 NumFrames = UE_ARRAY_COUNT(TestTimes);
90 Объявляет — FFrameRate TestRate = FCommonFrameRates::FPS_60();
91 Объявляет — double ExpectedSeconds[] = { -0.166666666666667 , -0.165 , -0.161333333333333 , -0.156 , -0.150000001 , -0.1 , -0.0983333333333333, -0.0946666666666667, -0.0893333333333333, -0.0833333343333333, -0.0833333333333333, -0.0816666666666667, -0.078 , -0.0726666666666667, -0.0666666676666667, -0.05 , -0.0483333333333333, -0.0446666666666667, -0.0393333333333333, -0.0333333343333333, 0. , 0.0016666666666666, 0.0053333333333333, 0.0106666666666667, 0.0166666656666667, 0.05 , 0.0516666666666667, 0.0553333333333333, 0.0606666666666667, 0.0666666656666667, 0.0833333333333333, 0.085 , 0.0886666666666667, 0.094 , 0.099999999 , 0.1 , 0.101666666666667 , 0.105333333333333 , 0.110666666666667 , 0.116666665666667 , 0.166666666666667 , 0.168333333333333 , 0.172 , 0.177333333333333 , 0.183333332333333 , };
103 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
105   Объявляет — FFrameTime Time = TestTimes[Index];
108   Объявляет — float Actual = float(Time / TestRate);
109   Объявляет — float Expected = float(ExpectedSeconds[Index]);
111   Вызывает ensureAlwaysMsgf(FMath::IsNearlyEqual(Actual, Expected, 6e-6f), TEXT("%d (+%0.3f) @ 60fps: %.9f seconds (actual) == %.9f (expected) seconds"), Time.GetFrame().Value, Time.GetSubFrame(), Actual, Expected)
115 Возвращает true
```

<a id="sym-1579728"></a>

## FFrameNumberInterfaceRelativeFrameMathTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 119 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameNumberInterfaceRelativeFrameMathTest,"System.Core.Time.FrameNumberInterface.RelativeFrameMathPreservesSubframes",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameNumberInterfaceRelativeFrameMathTest::RunTest(const FString & Parameters)
```

AST · строки 119–139

```
121 Объявляет — constexpr EFrameNumberDisplayFormats DisplayFormat = EFrameNumberDisplayFormats::Frames;
122 Объявляет — constexpr uint8 ZeroPadFrames = 0;
123 Объявляет — const FFrameRate TickResolution(24000, 1);
124 Объявляет — const FFrameRate DisplayRate(24, 1);
126 Объявляет — const FFrameNumber ExistingTickFrame = FFrameRate::TransformTime(FFrameTime::FromDecimal(1.5), DisplayRate, TickResolution).RoundToFrame();
127 Объявляет — const FFrameNumber ExpectedTickFrame = FFrameRate::TransformTime(FFrameTime::FromDecimal(2.5), DisplayRate, TickResolution).RoundToFrame();
129 Объявляет — FFrameNumberInterface Interface(DisplayFormat, ZeroPadFrames, TickResolution, DisplayRate);
130 Объявляет — const TOptional<double> Result = Interface.FromString(TEXT("+=1"), ExistingTickFrame.Value);
132 Вызывает TestTrue(TEXT("Relative frame math should parse"), Result.IsSet())
133 Если (Result.IsSet())
135   Вызывает TestEqual(TEXT("Relative frame math should preserve the display-rate subframe"), static_cast<int32>(Result.GetValue()), ExpectedTickFrame.Value)
138 Возвращает true
```

<a id="sym-1579729"></a>

## FFrameTimeAdditionTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 142 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameTimeAdditionTest,"System.Core.Time.Addition",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameTimeAdditionTest::RunTest(const FString & Parameters)
```

AST · строки 142–262

```
144 Объявляет — const int32 NumFrames = UE_ARRAY_COUNT(TestTimes);
148 Объявляет — FFrameTime TimeToAdd(10, 0.1f);
149 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(0, 0.1f), FFrameTime(0, 0.2f), FFrameTime(0, 0.42f), FFrameTime(0, 0.74f), FFrameTime(1, 0.099999905f), FFrameTime(4, 0.1f), FFrameTime(4, 0.2f), FFrameTime(4, 0.42f), FFrameTime(4, 0.74f), FFrameTime(5, 0.099999905f), FFrameTime(5, 0.1f), FFrameTime(5, 0.2f), FFrameTime(5, 0.42f), FFrameTime(5, 0.74f), FFrameTime(6, 0.099999905f), FFrameTime(7, 0.1f), FFrameTime(7, 0.2f), FFrameTime(7, 0.42f), FFrameTime(7, 0.74f), FFrameTime(8, 0.099999905f), FFrameTime(10, 0.1f), FFrameTime(10, 0.2f), FFrameTime(10, 0.42f), FFrameTime(10, 0.74f), FFrameTime(11, 0.099999905f), FFrameTime(13, 0.1f), FFrameTime(13, 0.2f), FFrameTime(13, 0.42f), FFrameTime(13, 0.74f), FFrameTime(14, 0.099999905f), FFrameTime(15, 0.1f), FFrameTime(15, 0.2f), FFrameTime(15, 0.42f), FFrameTime(15, 0.74f), FFrameTime(16, 0.099999905f), FFrameTime(16, 0.1f), FFrameTime(16, 0.2f), FFrameTime(16, 0.42f), FFrameTime(16, 0.74f), FFrameTime(17, 0.099999905f), FFrameTime(20, 0.1f), FFrameTime(20, 0.2f), FFrameTime(20, 0.42f), FFrameTime(20, 0.74f), FFrameTime(21, 0.099999905f), };
161 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
163   Объявляет — FFrameTime Time = TestTimes[Index];
164   Объявляет — FFrameTime Actual = Time + TimeToAdd;
165   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
167   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f + 10.1: %d+%.3f (actual) == %d+%.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
177 Объявляет — FFrameTime TimeToAdd(10, 0.8f);
178 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(0, 0.8f), FFrameTime(0, 0.900000036f), FFrameTime(1, 0.120000005f), FFrameTime(1, 0.440000057f), FFrameTime(1, 0.79999997f), FFrameTime(4, 0.8f), FFrameTime(4, 0.900000036f), FFrameTime(5, 0.120000005f), FFrameTime(5, 0.440000057f), FFrameTime(5, 0.79999997f), FFrameTime(5, 0.8f), FFrameTime(5, 0.900000036f), FFrameTime(6, 0.120000005f), FFrameTime(6, 0.440000057f), FFrameTime(6, 0.79999997f), FFrameTime(7, 0.8f), FFrameTime(7, 0.900000036f), FFrameTime(8, 0.120000005f), FFrameTime(8, 0.440000057f), FFrameTime(8, 0.79999997f), FFrameTime(10, 0.8f), FFrameTime(10, 0.900000036f), FFrameTime(11, 0.120000005f), FFrameTime(11, 0.440000057f), FFrameTime(11, 0.79999997f), FFrameTime(13, 0.8f), FFrameTime(13, 0.900000036f), FFrameTime(14, 0.120000005f), FFrameTime(14, 0.440000057f), FFrameTime(14, 0.79999997f), FFrameTime(15, 0.8f), FFrameTime(15, 0.900000036f), FFrameTime(16, 0.120000005f), FFrameTime(16, 0.440000057f), FFrameTime(16, 0.79999997f), FFrameTime(16, 0.8f), FFrameTime(16, 0.900000036f), FFrameTime(17, 0.120000005f), FFrameTime(17, 0.440000057f), FFrameTime(17, 0.79999997f), FFrameTime(20, 0.8f), FFrameTime(20, 0.900000036f), FFrameTime(21, 0.120000005f), FFrameTime(21, 0.440000057f), FFrameTime(21, 0.79999997f), };
190 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
192   Объявляет — FFrameTime Time = TestTimes[Index];
193   Объявляет — FFrameTime Actual = Time + TimeToAdd;
194   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
196   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f + 10.8: %d+%.3f (actual) == %d+%.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
206 Объявляет — FFrameTime TimeToAdd(-13, 0.01f);
207 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(-23, 0.01f), FFrameTime(-23, 0.11f), FFrameTime(-23, 0.329999983f), FFrameTime(-23, 0.65f), FFrameTime(-22, 0.00999999046f), FFrameTime(-19, 0.01f), FFrameTime(-19, 0.11f), FFrameTime(-19, 0.329999983f), FFrameTime(-19, 0.65f), FFrameTime(-18, 0.00999999046f), FFrameTime(-18, 0.01f), FFrameTime(-18, 0.11f), FFrameTime(-18, 0.329999983f), FFrameTime(-18, 0.65f), FFrameTime(-17, 0.00999999046f), FFrameTime(-16, 0.01f), FFrameTime(-16, 0.11f), FFrameTime(-16, 0.329999983f), FFrameTime(-16, 0.65f), FFrameTime(-15, 0.00999999046f), FFrameTime(-13, 0.01f), FFrameTime(-13, 0.11f), FFrameTime(-13, 0.329999983f), FFrameTime(-13, 0.65f), FFrameTime(-12, 0.00999999046f), FFrameTime(-10, 0.01f), FFrameTime(-10, 0.11f), FFrameTime(-10, 0.329999983f), FFrameTime(-10, 0.65f), FFrameTime(-9, 0.00999999046f), FFrameTime(-8, 0.01f), FFrameTime(-8, 0.11f), FFrameTime(-8, 0.329999983f), FFrameTime(-8, 0.65f), FFrameTime(-7, 0.00999999046f), FFrameTime(-7, 0.01f), FFrameTime(-7, 0.11f), FFrameTime(-7, 0.329999983f), FFrameTime(-7, 0.65f), FFrameTime(-6, 0.00999999046f), FFrameTime(-3, 0.01f), FFrameTime(-3, 0.11f), FFrameTime(-3, 0.329999983f), FFrameTime(-3, 0.65f), FFrameTime(-2, 0.00999999046f), };
219 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
221   Объявляет — FFrameTime Time = TestTimes[Index];
222   Объявляет — FFrameTime Actual = Time + TimeToAdd;
223   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
225   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f + -13.01: %d+%.3f (actual) == %d+%.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
235 Объявляет — FFrameTime TimeToAdd(-13, 0.9f);
236 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(-23, 0.9f), FFrameTime(-22, 0.f), FFrameTime(-22, 0.220000029f), FFrameTime(-22, 0.539999962f), FFrameTime(-22, 0.899999857f), FFrameTime(-19, 0.9f), FFrameTime(-18, 0.f), FFrameTime(-18, 0.220000029f), FFrameTime(-18, 0.539999962f), FFrameTime(-18, 0.899999857f), FFrameTime(-18, 0.9f), FFrameTime(-17, 0.f), FFrameTime(-17, 0.220000029f), FFrameTime(-17, 0.539999962f), FFrameTime(-17, 0.899999857f), FFrameTime(-16, 0.9f), FFrameTime(-15, 0.f), FFrameTime(-15, 0.220000029f), FFrameTime(-15, 0.539999962f), FFrameTime(-15, 0.899999857f), FFrameTime(-13, 0.9f), FFrameTime(-12, 0.f), FFrameTime(-12, 0.220000029f), FFrameTime(-12, 0.539999962f), FFrameTime(-12, 0.899999857f), FFrameTime(-10, 0.9f), FFrameTime(-9, 0.f), FFrameTime(-9, 0.220000029f), FFrameTime(-9, 0.539999962f), FFrameTime(-9, 0.899999857f), FFrameTime(-8, 0.9f), FFrameTime(-7, 0.f), FFrameTime(-7, 0.220000029f), FFrameTime(-7, 0.539999962f), FFrameTime(-7, 0.899999857f), FFrameTime(-7, 0.9f), FFrameTime(-6, 0.f), FFrameTime(-6, 0.220000029f), FFrameTime(-6, 0.539999962f), FFrameTime(-6, 0.899999857f), FFrameTime(-3, 0.9f), FFrameTime(-2, 0.f), FFrameTime(-2, 0.220000029f), FFrameTime(-2, 0.539999962f), FFrameTime(-2, 0.899999857f), };
248 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
250   Объявляет — FFrameTime Time = TestTimes[Index];
251   Объявляет — FFrameTime Actual = Time + TimeToAdd;
252   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
254   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f + -13.9: %d+%.3f (actual) == %d+%.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
261 Возвращает true
```

<a id="sym-1579730"></a>

## FFrameTimeSubtractionTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 265 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameTimeSubtractionTest,"System.Core.Time.Subtraction",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameTimeSubtractionTest::RunTest(const FString & Parameters)
```

AST · строки 265–385

```
267 Объявляет — const int32 NumFrames = UE_ARRAY_COUNT(TestTimes);
271 Объявляет — FFrameTime TimeToSubtract(10, 0.1f);
272 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(-21, 0.9f), FFrameTime(-20, 0.f), FFrameTime(-20, 0.22f), FFrameTime(-20, 0.539999962f), FFrameTime(-20, 0.899999917f), FFrameTime(-17, 0.9f), FFrameTime(-16, 0.f), FFrameTime(-16, 0.22f), FFrameTime(-16, 0.539999962f), FFrameTime(-16, 0.899999917f), FFrameTime(-16, 0.9f), FFrameTime(-15, 0.f), FFrameTime(-15, 0.22f), FFrameTime(-15, 0.539999962f), FFrameTime(-15, 0.899999917f), FFrameTime(-14, 0.9f), FFrameTime(-13, 0.f), FFrameTime(-13, 0.22f), FFrameTime(-13, 0.539999962f), FFrameTime(-13, 0.899999917f), FFrameTime(-11, 0.9f), FFrameTime(-10, 0.f), FFrameTime(-10, 0.22f), FFrameTime(-10, 0.539999962f), FFrameTime(-10, 0.899999917f), FFrameTime(-8, 0.9f), FFrameTime(-7, 0.f), FFrameTime(-7, 0.22f), FFrameTime(-7, 0.539999962f), FFrameTime(-7, 0.899999917f), FFrameTime(-6, 0.9f), FFrameTime(-5, 0.f), FFrameTime(-5, 0.22f), FFrameTime(-5, 0.539999962f), FFrameTime(-5, 0.899999917f), FFrameTime(-5, 0.9f), FFrameTime(-4, 0.f), FFrameTime(-4, 0.22f), FFrameTime(-4, 0.539999962f), FFrameTime(-4, 0.899999917f), FFrameTime(-1, 0.9f), FFrameTime(0, 0.f), FFrameTime(0, 0.22f), FFrameTime(0, 0.539999962f), FFrameTime(0, 0.899999917f), };
284 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
286   Объявляет — FFrameTime Time = TestTimes[Index];
287   Объявляет — FFrameTime Actual = Time - TimeToSubtract;
288   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
290   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f - 10.1: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
300 Объявляет — FFrameTime TimeToSubtract(10, 0.8f);
301 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(-21, 0.199999988f), FFrameTime(-21, 0.3f), FFrameTime(-21, 0.52f), FFrameTime(-21, 0.84f), FFrameTime(-20, 0.19999993f), FFrameTime(-17, 0.199999988f), FFrameTime(-17, 0.3f), FFrameTime(-17, 0.52f), FFrameTime(-17, 0.84f), FFrameTime(-16, 0.19999993f), FFrameTime(-16, 0.199999988f), FFrameTime(-16, 0.3f), FFrameTime(-16, 0.52f), FFrameTime(-16, 0.84f), FFrameTime(-15, 0.19999993f), FFrameTime(-14, 0.199999988f), FFrameTime(-14, 0.3f), FFrameTime(-14, 0.52f), FFrameTime(-14, 0.84f), FFrameTime(-13, 0.19999993f), FFrameTime(-11, 0.199999988f), FFrameTime(-11, 0.3f), FFrameTime(-11, 0.52f), FFrameTime(-11, 0.84f), FFrameTime(-10, 0.19999993f), FFrameTime(-8, 0.199999988f), FFrameTime(-8, 0.3f), FFrameTime(-8, 0.52f), FFrameTime(-8, 0.84f), FFrameTime(-7, 0.19999993f), FFrameTime(-6, 0.199999988f), FFrameTime(-6, 0.3f), FFrameTime(-6, 0.52f), FFrameTime(-6, 0.84f), FFrameTime(-5, 0.19999993f), FFrameTime(-5, 0.199999988f), FFrameTime(-5, 0.3f), FFrameTime(-5, 0.52f), FFrameTime(-5, 0.84f), FFrameTime(-4, 0.19999993f), FFrameTime(-1, 0.199999988f), FFrameTime(-1, 0.3f), FFrameTime(-1, 0.52f), FFrameTime(-1, 0.84f), FFrameTime(0, 0.19999993f), };
313 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
315   Объявляет — FFrameTime Time = TestTimes[Index];
316   Объявляет — FFrameTime Actual = Time - TimeToSubtract;
317   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
319   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f - 10.8: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
329 Объявляет — FFrameTime TimeToSubtract(-13, 0.01f);
330 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(2, 0.99f), FFrameTime(3, 0.09f), FFrameTime(3, 0.31f), FFrameTime(3, 0.63f), FFrameTime(3, 0.98999997f), FFrameTime(6, 0.99f), FFrameTime(7, 0.09f), FFrameTime(7, 0.31f), FFrameTime(7, 0.63f), FFrameTime(7, 0.98999997f), FFrameTime(7, 0.99f), FFrameTime(8, 0.09f), FFrameTime(8, 0.31f), FFrameTime(8, 0.63f), FFrameTime(8, 0.98999997f), FFrameTime(9, 0.99f), FFrameTime(10, 0.09f), FFrameTime(10, 0.31f), FFrameTime(10, 0.63f), FFrameTime(10, 0.98999997f), FFrameTime(12, 0.99f), FFrameTime(13, 0.09f), FFrameTime(13, 0.31f), FFrameTime(13, 0.63f), FFrameTime(13, 0.98999997f), FFrameTime(15, 0.99f), FFrameTime(16, 0.09f), FFrameTime(16, 0.31f), FFrameTime(16, 0.63f), FFrameTime(16, 0.98999997f), FFrameTime(17, 0.99f), FFrameTime(18, 0.09f), FFrameTime(18, 0.31f), FFrameTime(18, 0.63f), FFrameTime(18, 0.98999997f), FFrameTime(18, 0.99f), FFrameTime(19, 0.09f), FFrameTime(19, 0.31f), FFrameTime(19, 0.63f), FFrameTime(19, 0.98999997f), FFrameTime(22, 0.99f), FFrameTime(23, 0.09f), FFrameTime(23, 0.31f), FFrameTime(23, 0.63f), FFrameTime(23, 0.98999997f), };
342 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
344   Объявляет — FFrameTime Time = TestTimes[Index];
345   Объявляет — FFrameTime Actual = Time - TimeToSubtract;
346   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
348   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f - -13.01: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
358 Объявляет — FFrameTime TimeToSubtract(-13, 0.9f);
359 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(2, 0.100000024f), FFrameTime(2, 0.200000048f), FFrameTime(2, 0.420000017f), FFrameTime(2, 0.74f), FFrameTime(3, 0.0999999642f), FFrameTime(6, 0.100000024f), FFrameTime(6, 0.200000048f), FFrameTime(6, 0.420000017f), FFrameTime(6, 0.74f), FFrameTime(7, 0.0999999642f), FFrameTime(7, 0.100000024f), FFrameTime(7, 0.200000048f), FFrameTime(7, 0.420000017f), FFrameTime(7, 0.74f), FFrameTime(8, 0.0999999642f), FFrameTime(9, 0.100000024f), FFrameTime(9, 0.200000048f), FFrameTime(9, 0.420000017f), FFrameTime(9, 0.74f), FFrameTime(10, 0.0999999642f), FFrameTime(12, 0.100000024f), FFrameTime(12, 0.200000048f), FFrameTime(12, 0.420000017f), FFrameTime(12, 0.74f), FFrameTime(13, 0.0999999642f), FFrameTime(15, 0.100000024f), FFrameTime(15, 0.200000048f), FFrameTime(15, 0.420000017f), FFrameTime(15, 0.74f), FFrameTime(16, 0.0999999642f), FFrameTime(17, 0.100000024f), FFrameTime(17, 0.200000048f), FFrameTime(17, 0.420000017f), FFrameTime(17, 0.74f), FFrameTime(18, 0.0999999642f), FFrameTime(18, 0.100000024f), FFrameTime(18, 0.200000048f), FFrameTime(18, 0.420000017f), FFrameTime(18, 0.74f), FFrameTime(19, 0.0999999642f), FFrameTime(22, 0.100000024f), FFrameTime(22, 0.200000048f), FFrameTime(22, 0.420000017f), FFrameTime(22, 0.74f), FFrameTime(23, 0.0999999642f), };
371 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
373   Объявляет — FFrameTime Time = TestTimes[Index];
374   Объявляет — FFrameTime Actual = Time - TimeToSubtract;
375   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
377   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f - -13.9: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
384 Возвращает true
```

<a id="sym-1579731"></a>

## FFrameTimeConversionTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 389 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameTimeConversionTest,"System.Core.Time.Conversion",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameTimeConversionTest::RunTest(const FString & Parameters)
```

AST · строки 389–474

```
391 Объявляет — const int32 NumFrames = UE_ARRAY_COUNT(TestTimes);
394 Объявляет — FFrameRate SrcRate = FCommonFrameRates::FPS_60();
395 Объявляет — FFrameRate DstRate = FCommonFrameRates::FPS_30();
397 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(-5, 0.f), FFrameTime(-5, 0.05f), FFrameTime(-5, 0.16f), FFrameTime(-5, 0.32f), FFrameTime(-5, 0.499999985f), FFrameTime(-3, 0.f), FFrameTime(-3, 0.05f), FFrameTime(-3, 0.16f), FFrameTime(-3, 0.32f), FFrameTime(-3, 0.499999985f), FFrameTime(-3, 0.5f), FFrameTime(-3, 0.55f), FFrameTime(-3, 0.66f), FFrameTime(-3, 0.82f), FFrameTime(-3, FFrameTime::MaxSubframe), FFrameTime(-2, 0.5f), FFrameTime(-2, 0.55f), FFrameTime(-2, 0.66f), FFrameTime(-2, 0.82f), FFrameTime(-2, FFrameTime::MaxSubframe), FFrameTime(0, 0.f), FFrameTime(0, 0.05f), FFrameTime(0, 0.16f), FFrameTime(0, 0.32f), FFrameTime(0, 0.499999985f), FFrameTime(1, 0.5f), FFrameTime(1, 0.55f), FFrameTime(1, 0.66f), FFrameTime(1, 0.82f), FFrameTime(1, FFrameTime::MaxSubframe), FFrameTime(2, 0.5f), FFrameTime(2, 0.55f), FFrameTime(2, 0.66f), FFrameTime(2, 0.82f), FFrameTime(2, FFrameTime::MaxSubframe), FFrameTime(3, 0.f), FFrameTime(3, 0.05f), FFrameTime(3, 0.16f), FFrameTime(3, 0.32f), FFrameTime(3, 0.499999985f), FFrameTime(5, 0.f), FFrameTime(5, 0.05f), FFrameTime(5, 0.16f), FFrameTime(5, 0.32f), FFrameTime(5, 0.499999985f), };
409 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
411   Объявляет — FFrameTime Time = TestTimes[Index];
412   Объявляет — FFrameTime Actual = FFrameRate::TransformTime(Time, SrcRate, DstRate);
413   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
415   Вызывает ensureAlwaysMsgf(Actual.GetFrame() == Expected.GetFrame() && FMath::IsNearlyEqual(Actual.GetSubFrame(), Expected.GetSubFrame(), KINDA_SMALL_NUMBER), TEXT("%d+%.3f 60fps -> 30fps: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
425 Объявляет — FFrameRate SrcRate = FCommonFrameRates::FPS_60();
426 Объявляет — FFrameRate DstRate = FCommonFrameRates::NTSC_30();
428 Объявляет — FFrameTime ExpectedTimes[] = { FFrameTime(-5, 0.004995004995f), FFrameTime(-5, 0.05494505495f), FFrameTime(-5, 0.1648351648f), FFrameTime(-5, 0.3246753247f), FFrameTime(-5, 0.5044954895f), FFrameTime(-3, 0.002997002997f), FFrameTime(-3, 0.05294705295f), FFrameTime(-3, 0.1628371628f), FFrameTime(-3, 0.3226773227f), FFrameTime(-3, 0.5024974875f), FFrameTime(-3, 0.5024975025f), FFrameTime(-3, 0.5524475524f), FFrameTime(-3, 0.6623376623f), FFrameTime(-3, 0.8221778222f), FFrameTime(-2, 0.001997987013f), FFrameTime(-2, 0.5014985015f), FFrameTime(-2, 0.5514485514f), FFrameTime(-2, 0.6613386613f), FFrameTime(-2, 0.8211788212f), FFrameTime(-1, 0.000998986014f), FFrameTime(0, 0.f), FFrameTime(0, 0.04995004995f), FFrameTime(0, 0.1598401598f), FFrameTime(0, 0.3196803197f), FFrameTime(0, 0.4995004845f), FFrameTime(1, 0.4985014985f), FFrameTime(1, 0.5484515485f), FFrameTime(1, 0.6583416583f), FFrameTime(1, 0.8181818182f), FFrameTime(1, 0.998001983f), FFrameTime(2, 0.4975024975f), FFrameTime(2, 0.5474525475f), FFrameTime(2, 0.6573426573f), FFrameTime(2, 0.8171828172f), FFrameTime(2, 0.997002982f), FFrameTime(2, 0.997002997f), FFrameTime(3, 0.04695304695f), FFrameTime(3, 0.1568431568f), FFrameTime(3, 0.3166833167f), FFrameTime(3, 0.4965034815f), FFrameTime(4, 0.995004995f), FFrameTime(5, 0.04495504496f), FFrameTime(5, 0.1548451548f), FFrameTime(5, 0.3146853147f), FFrameTime(5, 0.4945054795f), };
440 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
442   Объявляет — FFrameTime Time = TestTimes[Index];
443   Объявляет — FFrameTime Actual = FFrameRate::TransformTime(Time, SrcRate, DstRate);
444   Объявляет — FFrameTime Expected = ExpectedTimes[Index];
446   Вызывает ensureAlwaysMsgf(Actual.GetFrame() == Expected.GetFrame() && FMath::IsNearlyEqual(Actual.GetSubFrame(), Expected.GetSubFrame(), KINDA_SMALL_NUMBER), TEXT("%d+%.3f 60fps -> 29.97fps: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
456 Объявляет — FFrameRate SrcRate = FCommonFrameRates::FPS_60();
457 Объявляет — FFrameRate DstRate = FCommonFrameRates::FPS_60();
459 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
461   Объявляет — FFrameTime Time = TestTimes[Index];
462   Объявляет — FFrameTime Actual = FFrameRate::TransformTime(Time, SrcRate, DstRate);
463   Объявляет — FFrameTime Expected = TestTimes[Index];
465   Вызывает ensureAlwaysMsgf(IsNearlyEqual(Actual, Expected), TEXT("%d+%.3f 60fps -> 60fps: %d+%.3f (actual) == %d+%0.3f (expected)"), Time.GetFrame().Value, Time.GetSubFrame(), Actual.GetFrame().Value, Actual.GetSubFrame(), Expected.GetFrame().Value, Expected.GetSubFrame() )
473 Возвращает true
```

<a id="sym-1579732"></a>

## FFrameRateMultiplesTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 477 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameRateMultiplesTest,"System.Core.Time.FrameRateMultiples",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter|EAutomationTestFlags::HighPriority)bool FFrameRateMultiplesTest::RunTest(const FString & Parameters)
```

AST · строки 477–585

```
479 Объявляет — FFrameRate TestRates[] = { FCommonFrameRates::FPS_12(), FCommonFrameRates::FPS_15(), FCommonFrameRates::FPS_24(), FCommonFrameRates::FPS_25(), FCommonFrameRates::FPS_30(), FCommonFrameRates::FPS_48(), FCommonFrameRates::FPS_50(), FCommonFrameRates::FPS_60(), FCommonFrameRates::FPS_100(), FCommonFrameRates::FPS_120(), FCommonFrameRates::FPS_240(), FCommonFrameRates::NTSC_24(), FCommonFrameRates::NTSC_30(), FCommonFrameRates::NTSC_60(), FFrameRate(24000,1) };
497 Объявляет — const int32 NumRates = UE_ARRAY_COUNT(TestRates);
500 Объявляет — bool IsMultipleOf[] = { true, false, true, false, false, true, false, true, false, true, true, false, false, false, true, false, true, false, false, true, false, false, true, false, true, true, false, false, false, true, false, false, true, false, false, true, false, false, false, true, true, false, false, false, true, false, false, false, true, false, false, true, false, true, false, false, false, false, false, true, false, false, false, false, true, false, false, true, false, true, true, false, false, false, true, false, false, false, false, false, true, false, false, false, false, true, false, false, false, true, false, false, false, false, false, false, true, false, true, false, false, false, false, false, true, false, false, false, false, false, false, false, true, false, true, true, false, false, false, true, false, false, false, false, false, false, false, false, true, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, true, true, false, false, false, true, false, false, false, false, false, false, false, false, false, false, true, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, true, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, true, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, };
519 Объявляет — bool IsFactorOf[] = { true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, true, false, false, false, false, false, false, false, false, false, false, true, false, true, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, true, false, false, false, false, false, false, false, false, true, true, false, false, true, false, false, true, false, false, false, false, false, false, false, false, false, false, true, false, false, true, false, true, false, false, false, false, false, false, true, true, true, false, true, false, false, true, false, true, false, false, false, false, false, true, true, true, false, true, true, false, true, false, true, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, false, false, true, };
537 Цикл — for (int32 Index = 0; Index < NumRates; ++Index)
539   Объявляет — FFrameRate SrcRate = TestRates[Index];
541   Цикл — for (int32 OtherIndex = 0; OtherIndex < NumRates; ++OtherIndex)
543     Объявляет — FFrameRate OtherRate = TestRates[OtherIndex];
545     Объявляет — int32 TestResult = Index*NumRates + OtherIndex;
547     Если (IsMultipleOf[TestResult])
549       Вызывает ensureAlwaysMsgf(SrcRate.IsMultipleOf(OtherRate), TEXT("Expected %d/%d to be a multiple of %d/%d."), SrcRate.Numerator, SrcRate.Denominator, OtherRate.Numerator, OtherRate.Denominator )
555     Иначе
557       Вызывает ensureAlwaysMsgf(!SrcRate.IsMultipleOf(OtherRate), TEXT("Did not expect %d/%d be a multiple of %d/%d."), SrcRate.Numerator, SrcRate.Denominator, OtherRate.Numerator, OtherRate.Denominator )
564     Если (IsFactorOf[TestResult])
566       Вызывает ensureAlwaysMsgf(SrcRate.IsFactorOf(OtherRate), TEXT("Expected %d/%d to be a factor of %d/%d."), SrcRate.Numerator, SrcRate.Denominator, OtherRate.Numerator, OtherRate.Denominator )
572     Иначе
574       Вызывает ensureAlwaysMsgf(!SrcRate.IsFactorOf(OtherRate), TEXT("Did not expect %d/%d to be a factor of %d/%d."), SrcRate.Numerator, SrcRate.Denominator, OtherRate.Numerator, OtherRate.Denominator )
584 Возвращает true
```

<a id="sym-1579733"></a>

## FFrameTimeToSecondsConversionTest::RunTest

Source/Runtime/TimeManagement/Private/Tests/TimeManagementTests.cpp, строка 588 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFrameTimeToSecondsConversionTest,"System.Core.Time.FrameConversion",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::HighPriority)bool FFrameTimeToSecondsConversionTest::RunTest(const FString & Parameters)
```

AST · строки 588–651

```
590 Объявляет — FFrameRate TestRates[] = { FCommonFrameRates::FPS_12(), FCommonFrameRates::FPS_15(), FCommonFrameRates::FPS_24(), FCommonFrameRates::FPS_25(), FCommonFrameRates::FPS_30(), FCommonFrameRates::FPS_48(), FCommonFrameRates::FPS_50(), FCommonFrameRates::FPS_60(), FCommonFrameRates::FPS_100(), FCommonFrameRates::FPS_120(), FCommonFrameRates::FPS_240(), FCommonFrameRates::NTSC_24(), FCommonFrameRates::NTSC_30(), FCommonFrameRates::NTSC_60(), FFrameRate(24000,1) };
608 Объявляет — const int32 NumberOfSecondsToTest = 60;
609 Перебор — for (const FFrameRate& FrameRate : TestRates)
611   Объявляет — const int32 NumberOfFrames = FrameRate.AsFrameNumber(static_cast<double>(NumberOfSecondsToTest)).Value;
612   Объявляет — const double Interval = FrameRate.AsInterval();
614   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumberOfFrames; ++FrameIndex)
617     Объявляет — const double FrameAsSeconds = FrameRate.AsSeconds(FrameIndex);
618     Объявляет — const double IntervalSeconds = static_cast<double>(FrameIndex) * Interval;
621     Вызывает ensureAlwaysMsgf(FMath::IsNearlyEqual(IntervalSeconds, FrameAsSeconds), TEXT("Did not expect value %f ::AsSeconds for input %i (%f)."), FrameAsSeconds, FrameIndex, IntervalSeconds )
627     Объявляет — const FFrameTime FrameTime = FrameRate.AsFrameTime(FrameAsSeconds);
628     Объявляет — const FFrameNumber FrameNumber = FrameRate.AsFrameNumber(FrameAsSeconds);
631     Вызывает ensureAlwaysMsgf(FrameTime.GetFrame() == FrameIndex, TEXT("Did not expect frame number %i ::AsFrameTime for input %i (%f)."), FrameNumber.Value, FrameIndex, FrameAsSeconds )
636     Вызывает ensureAlwaysMsgf(FrameNumber.Value == FrameIndex, TEXT("Did not expect frame number %i ::AsFrameNumber for input %i (%f)."), FrameNumber.Value, FrameIndex, FrameAsSeconds )
642     Объявляет — const double ConvertedSeconds = FrameRate.AsSeconds(FrameTime);
643     Вызывает ensureAlwaysMsgf(FMath::IsNearlyEqual(ConvertedSeconds, FrameAsSeconds), TEXT("Did not expect value %f ::AsSeconds for input %i (%f) - %s."), ConvertedSeconds, FrameIndex, FrameAsSeconds, *LexToString(FrameTime) )
650 Возвращает true
```

<a id="sym-1579734"></a>

## UE::TimeManagement::END_DEFINE_SPEC

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 15 · prototype

```
UE::TimeManagement::END_DEFINE_SPEC(FTimecodeEstimationSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-1579735"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 17 · function

```
void UE::TimeManagement::FTimecodeEstimationSpec::Define()
```

AST · строки 17–63

```
19 Вызывает BeforeEach([this] { Environment.Emplace(*this, FTimecodeEnvironmentArgs{ .StartTime = StartTime }); })
23 Вызывает AfterEach([this] { Environment.Reset(); })
28 Вызывает It("5 frames w/o hitch", [this] { Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 1, 0.0), FTimecode(12, 15, 30, 1, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 2, 0.0), FTimecode(12, 15, 30, 2, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 3, 0.0), FTimecode(12, 15, 30, 3, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 4, 0.0), FTimecode(12, 15, 30, 4, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 5, 0.0), FTimecode(12, 15, 30, 5, 0.0), DeltaTime30Fps, DeltaTime30Fps); })
37 Вызывает Describe("5 frames with hitch on frame 3", [this] { const auto HitchOnFrame3 = [this](int32 TotalFrameDurationInNumFrames) { Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 1, 0.0), FTimecode(12, 15, 30, 1, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 2, 0.0), FTimecode(12, 15, 30, 2, 0.0), DeltaTime30Fps, DeltaTime30Fps); // On frame 3, we'll take longer in physical time. Simulated time advance by a single DeltaTime. const double PhysicalTimeElapsed = DeltaTime30Fps * TotalFrameDurationInNumFrames; const int32 PhysicalFrame = 2 + TotalFrameDurationInNumFrames; Environment->SimulateTickAndTest( FTimecode(12, 15, 30, PhysicalFrame, 0.0), // Real-world timecode FTimecode(12, 15, 30, 3, 0.0), // What it should estimate PhysicalTimeElapsed, // Physical delta time. We hitched DeltaTime30Fps // Simulation delta Time ); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, PhysicalFrame + 1, 0.0), FTimecode(12, 15, 30, 4, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, PhysicalFrame + 2, 0.0), FTimecode(12, 15, 30, 5, 0.0), DeltaTime30Fps, DeltaTime30Fps); }; // No matter how long the hitch, the estimator should correctly correlate the game time with physical time. It("Hitch 2 frames worth", [this, HitchOnFrame3]{ HitchOnFrame3(2); }); It("Hitch 10 frames worth", [this, HitchOnFrame3]{ HitchOnFrame3(10); }); It("Hitch 20 frames worth", [this, HitchOnFrame3]{ HitchOnFrame3(20); }); })
```

<a id="sym-1579736"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700102

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 20 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700102
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this]
21 Вызывает Environment.Emplace(*this, FTimecodeEnvironmentArgs{ .StartTime = StartTime })
```

<a id="sym-1579737"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700202

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 24 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700202
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [this]
25 Вызывает Environment.Reset()
```

<a id="sym-1579738"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700302

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 29 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700302
```

Лямбда AST · строки 29–35

```
28 Захват лямбды — [this]
30 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 1, 0.0), FTimecode(12, 15, 30, 1, 0.0), DeltaTime30Fps, DeltaTime30Fps)
31 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 2, 0.0), FTimecode(12, 15, 30, 2, 0.0), DeltaTime30Fps, DeltaTime30Fps)
32 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 3, 0.0), FTimecode(12, 15, 30, 3, 0.0), DeltaTime30Fps, DeltaTime30Fps)
33 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 4, 0.0), FTimecode(12, 15, 30, 4, 0.0), DeltaTime30Fps, DeltaTime30Fps)
34 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 5, 0.0), FTimecode(12, 15, 30, 5, 0.0), DeltaTime30Fps, DeltaTime30Fps)
```

<a id="sym-1579739"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 38 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402
```

Лямбда AST · строки 38–62

```
37 Захват лямбды — [this]
39 Объявляет — const auto HitchOnFrame3 = [this](int32 TotalFrameDurationInNumFrames) { Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 1, 0.0), FTimecode(12, 15, 30, 1, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 2, 0.0), FTimecode(12, 15, 30, 2, 0.0), DeltaTime30Fps, DeltaTime30Fps); // On frame 3, we'll take longer in physical time. Simulated time advance by a single DeltaTime. const double PhysicalTimeElapsed = DeltaTime30Fps * TotalFrameDurationInNumFrames; const int32 PhysicalFrame = 2 + TotalFrameDurationInNumFrames; Environment->SimulateTickAndTest( FTimecode(12, 15, 30, PhysicalFrame, 0.0), // Real-world timecode FTimecode(12, 15, 30, 3, 0.0), // What it should estimate PhysicalTimeElapsed, // Physical delta time. We hitched DeltaTime30Fps // Simulation delta Time ); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, PhysicalFrame + 1, 0.0), FTimecode(12, 15, 30, 4, 0.0), DeltaTime30Fps, DeltaTime30Fps); Environment->SimulateTickAndTest(FTimecode(12, 15, 30, PhysicalFrame + 2, 0.0), FTimecode(12, 15, 30, 5, 0.0), DeltaTime30Fps, DeltaTime30Fps); };
59 Вызывает It("Hitch 2 frames worth", [this, HitchOnFrame3]{ HitchOnFrame3(2); })
60 Вызывает It("Hitch 10 frames worth", [this, HitchOnFrame3]{ HitchOnFrame3(10); })
61 Вызывает It("Hitch 20 frames worth", [this, HitchOnFrame3]{ HitchOnFrame3(20); })
```

<a id="sym-1579740"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700502

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 40 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700502(int32 TotalFrameDurationInNumFrames)
```

Лямбда AST · строки 40–56

```
39 Захват лямбды — [this]
41 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 1, 0.0), FTimecode(12, 15, 30, 1, 0.0), DeltaTime30Fps, DeltaTime30Fps)
42 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, 2, 0.0), FTimecode(12, 15, 30, 2, 0.0), DeltaTime30Fps, DeltaTime30Fps)
45 Объявляет — const double PhysicalTimeElapsed = DeltaTime30Fps * TotalFrameDurationInNumFrames;
46 Объявляет — const int32 PhysicalFrame = 2 + TotalFrameDurationInNumFrames;
47 Вызывает Environment->SimulateTickAndTest( FTimecode(12, 15, 30, PhysicalFrame, 0.0), // Real-world timecode FTimecode(12, 15, 30, 3, 0.0), // What it should estimate PhysicalTimeElapsed, // Physical delta time. We hitched DeltaTime30Fps // Simulation delta Time )
54 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, PhysicalFrame + 1, 0.0), FTimecode(12, 15, 30, 4, 0.0), DeltaTime30Fps, DeltaTime30Fps)
55 Вызывает Environment->SimulateTickAndTest(FTimecode(12, 15, 30, PhysicalFrame + 2, 0.0), FTimecode(12, 15, 30, 5, 0.0), DeltaTime30Fps, DeltaTime30Fps)
```

<a id="sym-1579741"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700602

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 59 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700602
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this, HitchOnFrame3]
59 Вызывает HitchOnFrame3(2)
```

<a id="sym-1579742"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700702

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 60 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700702
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this, HitchOnFrame3]
60 Вызывает HitchOnFrame3(10)
```

<a id="sym-1579743"></a>

## UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700802

Source/Runtime/TimeManagement/Private/Tests/TimecodeEstimation.spec.cpp, строка 61 · function

```
UE::TimeManagement::FTimecodeEstimationSpec::Define::__anon5ee4a3700402::__anon5ee4a3700802
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this, HitchOnFrame3]
61 Вызывает HitchOnFrame3(20)
```

<a id="sym-1579744"></a>

## UMockTimecodeProvider::FetchTimecode

Source/Runtime/TimeManagement/Private/Tests/Utils/MockTimecodeProvider.h, строка 22 · function

```
bool UMockTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

AST · строки 22–30

```
24 Объявляет — const bool bHasAttr = FetchTimecodeAttr.IsSet() || FetchTimecodeAttr.IsBound();
25 Если (bHasAttr)
27   Записывает в OutFrameTime значение FQualifiedFrameTime(FetchTimecodeAttr.Get(), TargetFrameRate.Get())
29 Возвращает bHasAttr
```

<a id="sym-1579745"></a>

## UMockTimecodeProvider::FetchAndUpdate

Source/Runtime/TimeManagement/Private/Tests/Utils/MockTimecodeProvider.h, строка 32 · function

```
void UMockTimecodeProvider::FetchAndUpdate()
```

Передаёт управление FetchTimecode с аргументами LatestTimecode. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает FetchTimecode(LatestTimecode)
```

<a id="sym-1579746"></a>

## UMockTimecodeProvider::GetQualifiedFrameTime

Source/Runtime/TimeManagement/Private/Tests/Utils/MockTimecodeProvider.h, строка 33 · function

```
FQualifiedFrameTime UMockTimecodeProvider::GetQualifiedFrameTime() const
```

AST · строки 33–33

```
33 Возвращает LatestTimecode
```

<a id="sym-1579747"></a>

## UMockTimecodeProvider::GetSynchronizationState

Source/Runtime/TimeManagement/Private/Tests/Utils/MockTimecodeProvider.h, строка 34 · function

```
ETimecodeProviderSynchronizationState UMockTimecodeProvider::GetSynchronizationState() const
```

AST · строки 34–34

```
34 Возвращает ETimecodeProviderSynchronizationState::Synchronized
```

<a id="sym-1579748"></a>

## UMockTimecodeProvider::Initialize

Source/Runtime/TimeManagement/Private/Tests/Utils/MockTimecodeProvider.h, строка 35 · function

```
bool UMockTimecodeProvider::Initialize(UEngine * InEngine)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1579749"></a>

## UMockTimecodeProvider::Shutdown

Source/Runtime/TimeManagement/Private/Tests/Utils/MockTimecodeProvider.h, строка 36 · function

```
void UMockTimecodeProvider::Shutdown(UEngine * InEngine)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1579750"></a>

## UE::TimeManagement::FGuardAppTime::FGuardAppTime

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 15 · function

```
UE::TimeManagement::FGuardAppTime::FGuardAppTime(double InNewTime)
```

Передаёт управление FApp::SetCurrentTime с аргументами InNewTime. Сам вызов записан как отдельная инструкция.

AST · строки 15–15

```
15 Вызывает FApp::SetCurrentTime(InNewTime)
```

<a id="sym-1579751"></a>

## UE::TimeManagement::FGuardAppTime::~FGuardAppTime

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 16 · function

```
UE::TimeManagement::FGuardAppTime::~FGuardAppTime()
```

Передаёт управление FApp::SetCurrentTime с аргументами RestoreTime. Сам вызов записан как отдельная инструкция.

AST · строки 16–16

```
16 Вызывает FApp::SetCurrentTime(RestoreTime)
```

<a id="sym-1579752"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::FTimecodeEnvironmentMock

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 19 · function

```
UE::TimeManagement::FTimecodeEnvironmentMock::FTimecodeEnvironmentMock(const FTimecodeEnvironmentArgs & InArgs)
```

AST · строки 19–27

```
20 Инициализирует — : MockTimecodeProvider(NewObject<UMockTimecodeProvider>(GetTransientPackage())) , Estimator(InArgs.NumSamples, *MockTimecodeProvider, *this) , CurrentClockTime(InArgs.StartTime) , AccumulatedTestAppCurrentTime(InArgs.StartTime)
25 Записывает в MockTimecodeProvider->TargetFrameRate значение InArgs.TimecodeProviderFrameRate
26 Записывает в MockTimecodeProvider->FetchTimecodeAttr значение TAttribute<FTimecode>::CreateLambda([this]{ return CurrentTimecode; })
```

<a id="sym-1579753"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::FTimecodeEnvironmentMock::__anon653010990102

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 26 · function

```
UE::TimeManagement::FTimecodeEnvironmentMock::FTimecodeEnvironmentMock::__anon653010990102
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Возвращает CurrentTimecode
```

<a id="sym-1579754"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::SimulateTick

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 29 · function

```
void UE::TimeManagement::FTimecodeEnvironmentMock::SimulateTick(const FTimecode & InReportedTimecode,double InDeltaClockTime,double InGameDeltaTime)
```

AST · строки 29–44

```
31 Вызывает check(InDeltaClockTime > 0.0)
32 Вызывает check(InGameDeltaTime > 0.0)
34 Объявляет — const int32 MaxAllowedFrames = MockTimecodeProvider->TargetFrameRate.Get().Numerator;
35 Вызывает check(MaxAllowedFrames > InReportedTimecode.Frames)
37 Записывает в CurrentTimecode значение InReportedTimecode
38 Обновляет CurrentClockTime операцией += с InDeltaClockTime
39 Обновляет AccumulatedTestAppCurrentTime операцией += с InGameDeltaTime
42 Объявляет — const FGuardAppTime GuardTime(AccumulatedTestAppCurrentTime);
43 Вызывает Estimator.FetchAndUpdate()
```

<a id="sym-1579755"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::EstimateFrameTime

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 46 · function

```
FTimecode UE::TimeManagement::FTimecodeEnvironmentMock::EstimateFrameTime() const
```

AST · строки 46–50

```
48 Объявляет — const FGuardAppTime GuardTime(AccumulatedTestAppCurrentTime);
49 Возвращает Estimator.EstimateFrameTime().ToTimecode()
```

<a id="sym-1579756"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::AddReferencedObjects

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 52 · function

```
void UE::TimeManagement::FTimecodeEnvironmentMock::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами MockTimecodeProvider. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Collector.AddReferencedObject(MockTimecodeProvider)
```

<a id="sym-1579757"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::GetUnderlyingClockTime_AnyThread

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.cpp, строка 57 · function

```
TOptional<double> UE::TimeManagement::FTimecodeEnvironmentMock::GetUnderlyingClockTime_AnyThread()
```

AST · строки 57–60

```
59 Возвращает CurrentClockTime
```

<a id="sym-1579758"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::FTimecodeEnvironmentMock

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.h, строка 43 · prototype

```
UE::TimeManagement::FTimecodeEnvironmentMock::FTimecodeEnvironmentMock(const FTimecodeEnvironmentArgs & InArgs=FTimecodeEnvironmentArgs ())
```

[Разбор связанной реализации](symbols-1580.md#sym-1579752)

<a id="sym-1579759"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::SimulateTick

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.h, строка 55 · prototype

```
void UE::TimeManagement::FTimecodeEnvironmentMock::SimulateTick(const FTimecode & InReportedTimecode,double InDeltaClockTime,double InDeltaGameTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579754)

Комментарий исходника

```
Makes a FTimecodeEstimator::FetchAndUpdate call causing it to 'sample' the specified FTimecode from the UTimecodeProvider and associated it 
with the given clock time.

@param InReportedTimecode The timecode that the simulated UTimecodeProvider would return in a real world scenario.
@param InDeltaClockTime The physical clock time that has elapsed since the last frame. Unit is seconds.
If first frame, conceptually this is the time since UEngineCustomTimeStep::Initialize. 
@param InDeltaGameTime The delta time that custom delta time decides to advance the simulation time by. Unit is seconds.
This affects the value final FApp::CurrentTime, which conceptually holds the simulation time.
```

<a id="sym-1579760"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::EstimateFrameTime

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.h, строка 58 · prototype

```
FTimecode UE::TimeManagement::FTimecodeEnvironmentMock::EstimateFrameTime() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579755)

Комментарий исходника

```
@return The timecode that the FTimecodeEstimator estimates.
```

<a id="sym-1579761"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::AddReferencedObjects

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.h, строка 61 · prototype

```
void UE::TimeManagement::FTimecodeEnvironmentMock::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579756)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1579762"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::GetReferencerName

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.h, строка 62 · function

```
FString UE::TimeManagement::FTimecodeEnvironmentMock::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTimecodeEnvironmentMock". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TEXT("FTimecodeEnvironmentMock")
```

<a id="sym-1579763"></a>

## UE::TimeManagement::FTimecodeEnvironmentMock::GetUnderlyingClockTime_AnyThread

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMock.h, строка 87 · prototype

```
TOptional<double> UE::TimeManagement::FTimecodeEnvironmentMock::GetUnderlyingClockTime_AnyThread()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579757)

Комментарий исходника

```
~ Begin IClockedTimeStep Interface
```

<a id="sym-1579764"></a>

## UE::TimeManagement::FTimecodeEnvironmentMockWithTest::FTimecodeEnvironmentMockWithTest

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMockWithTest.cpp, строка 9 · function

```
UE::TimeManagement::FTimecodeEnvironmentMockWithTest::FTimecodeEnvironmentMockWithTest(FAutomationTestBase & InTest,const FTimecodeEnvironmentArgs & InArgs)
```

AST · строки 9–12

```
10 Инициализирует — : FTimecodeEnvironmentMock(InArgs) , TestInstance(InTest)
12 Пустое тело функции.
```

<a id="sym-1579765"></a>

## UE::TimeManagement::FTimecodeEnvironmentMockWithTest::SimulateTickAndTest

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMockWithTest.cpp, строка 14 · function

```
void UE::TimeManagement::FTimecodeEnvironmentMockWithTest::SimulateTickAndTest(const FTimecode & InReportedTimecode,const FTimecode & InExpectedEstimatedTimecode,double InDeltaClockTime,double InGameDeltaTime)
```

AST · строки 14–33

```
19 Вызывает SimulateTick(InReportedTimecode, InDeltaClockTime, InGameDeltaTime)
21 Объявляет — const FTimecode Estimate = EstimateFrameTime();
22 Объявляет — const bool bAreEqual = Estimate == InExpectedEstimatedTimecode;
23 Если (!bAreEqual)
25   Объявляет — const bool bForceSubframe = InExpectedEstimatedTimecode.Subframe != Estimate.Subframe;
26   Объявляет — const FString Message = FString::Printf( TEXT("Expected %s, but estimate is %s."), *InExpectedEstimatedTimecode.ToString(false, bForceSubframe), *Estimate.ToString(false, bForceSubframe) );
31   Вызывает TestInstance.AddError(*Message)
```

<a id="sym-1579766"></a>

## UE::TimeManagement::FTimecodeEnvironmentMockWithTest::FTimecodeEnvironmentMockWithTest

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMockWithTest.h, строка 17 · prototype

```
UE::TimeManagement::FTimecodeEnvironmentMockWithTest::FTimecodeEnvironmentMockWithTest(FAutomationTestBase & InTest UE_LIFETIMEBOUND,const FTimecodeEnvironmentArgs & InArgs={} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1579767"></a>

## UE::TimeManagement::FTimecodeEnvironmentMockWithTest::SimulateTickAndTest

Source/Runtime/TimeManagement/Private/Tests/Utils/TimecodeEnvironmentMockWithTest.h, строка 33 · prototype

```
void UE::TimeManagement::FTimecodeEnvironmentMockWithTest::SimulateTickAndTest(const FTimecode & InReportedTimecode,const FTimecode & InExpectedEstimatedTimecode,double InDeltaClockTime,double InDeltaGameTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579765)

Комментарий исходника

```
Makes a FTimecodeEstimator::FetchAndUpdate call and immediately tests the result of FTimecodeEstimator::EstimateFrameTime against the expected
value.

@param InReportedTimecode The timecode that the simulated UTimecodeProvider would return in a real world scenario.
@param InExpectedEstimatedTimecode The timecode value that you expect the FTimecodeEstimator to estimate.
@param InDeltaClockTime The physical clock time that has elapsed since the last frame. Unit is seconds.
If first frame, conceptually this is the time since UEngineCustomTimeStep::Initialize. 
@param InDeltaGameTime The delta time that custom delta time decides to advance the simulation time by. Unit is seconds.
This affects the value final FApp::CurrentTime, which conceptually holds the simulation time.
```

<a id="sym-1579768"></a>

## UTimeManagementBlueprintLibrary::Conv_FrameRateToSeconds

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 12 · function

```
float UTimeManagementBlueprintLibrary::Conv_FrameRateToSeconds(const FFrameRate & InFrameRate)
```

AST · строки 12–17

```
16 Возвращает (float)InFrameRate.AsDecimal()
```

<a id="sym-1579769"></a>

## UTimeManagementBlueprintLibrary::Conv_FrameRateToInterval

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 19 · function

```
float UTimeManagementBlueprintLibrary::Conv_FrameRateToInterval(const FFrameRate InFrameRate)
```

AST · строки 19–23

```
22 Возвращает (float)InFrameRate.AsInterval()
```

<a id="sym-1579770"></a>

## UTimeManagementBlueprintLibrary::Conv_QualifiedFrameTimeToSeconds

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 25 · function

```
float UTimeManagementBlueprintLibrary::Conv_QualifiedFrameTimeToSeconds(const FQualifiedFrameTime & InFrameTime)
```

AST · строки 25–29

```
28 Возвращает (float)InFrameTime.AsSeconds()
```

<a id="sym-1579771"></a>

## UTimeManagementBlueprintLibrary::Multiply_SecondsFrameRate

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 31 · function

```
FFrameTime UTimeManagementBlueprintLibrary::Multiply_SecondsFrameRate(float TimeInSeconds,const FFrameRate & FrameRate)
```

Возвращает результат FrameRate.AsFrameTime с аргументами TimeInSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FrameRate.AsFrameTime(TimeInSeconds)
```

<a id="sym-1579772"></a>

## UTimeManagementBlueprintLibrary::Conv_TimecodeToString

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 36 · function

```
FString UTimeManagementBlueprintLibrary::Conv_TimecodeToString(const FTimecode & InTimecode,bool bForceSignDisplay)
```

Возвращает результат InTimecode.ToString с аргументами bForceSignDisplay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает InTimecode.ToString(bForceSignDisplay)
```

<a id="sym-1579773"></a>

## UTimeManagementBlueprintLibrary::GetTimecode

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 41 · function

```
FTimecode UTimeManagementBlueprintLibrary::GetTimecode()
```

Возвращает результат FApp::GetTimecode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FApp::GetTimecode()
```

<a id="sym-1579774"></a>

## UTimeManagementBlueprintLibrary::GetTimecodeFrameRate

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 46 · function

```
FFrameRate UTimeManagementBlueprintLibrary::GetTimecodeFrameRate()
```

Возвращает результат FApp::GetTimecodeFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FApp::GetTimecodeFrameRate()
```

<a id="sym-1579775"></a>

## UTimeManagementBlueprintLibrary::GetEngineCustomTimeStep

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 51 · function

```
UEngineCustomTimeStep * UTimeManagementBlueprintLibrary::GetEngineCustomTimeStep()
```

AST · строки 51–54

```
53 Возвращает GEngine ? GEngine->GetCustomTimeStep() : nullptr
```

<a id="sym-1579776"></a>

## UTimeManagementBlueprintLibrary::GetCustomTimeStepFrameRate

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 56 · function

```
FFrameRate UTimeManagementBlueprintLibrary::GetCustomTimeStepFrameRate()
```

AST · строки 56–66

```
58 Если (GEngine)
60   Если (const UFixedFrameRateCustomTimeStep* TimeStep = Cast<UFixedFrameRateCustomTimeStep>(GEngine->GetCustomTimeStep()))
62     Возвращает TimeStep->GetFixedFrameRate()
65 Возвращает FFrameRate()
```

<a id="sym-1579777"></a>

## UTimeManagementBlueprintLibrary::IsValid_Framerate

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 68 · function

```
bool UTimeManagementBlueprintLibrary::IsValid_Framerate(const FFrameRate & InFrameRate)
```

Возвращает результат InFrameRate.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает InFrameRate.IsValid()
```

<a id="sym-1579778"></a>

## UTimeManagementBlueprintLibrary::IsValid_MultipleOf

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 73 · function

```
bool UTimeManagementBlueprintLibrary::IsValid_MultipleOf(const FFrameRate & InFrameRate,const FFrameRate & OtherFramerate)
```

Возвращает результат InFrameRate.IsMultipleOf с аргументами OtherFramerate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает InFrameRate.IsMultipleOf(OtherFramerate)
```

<a id="sym-1579779"></a>

## UTimeManagementBlueprintLibrary::TransformTime

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 78 · function

```
FFrameTime UTimeManagementBlueprintLibrary::TransformTime(const FFrameTime & SourceTime,const FFrameRate & SourceRate,const FFrameRate & DestinationRate)
```

Возвращает результат FFrameRate::TransformTime с аргументами SourceTime, SourceRate, DestinationRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FFrameRate::TransformTime(SourceTime, SourceRate, DestinationRate)
```

<a id="sym-1579780"></a>

## UTimeManagementBlueprintLibrary::SnapFrameTimeToRate

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 83 · function

```
FFrameTime UTimeManagementBlueprintLibrary::SnapFrameTimeToRate(const FFrameTime & SourceTime,const FFrameRate & SourceRate,const FFrameRate & SnapToRate)
```

Возвращает результат FFrameRate::Snap с аргументами SourceTime, SourceRate, SnapToRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FFrameRate::Snap(SourceTime, SourceRate, SnapToRate)
```

<a id="sym-1579781"></a>

## UTimeManagementBlueprintLibrary::Add_FrameNumberFrameNumber

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 88 · function

```
FFrameNumber UTimeManagementBlueprintLibrary::Add_FrameNumberFrameNumber(FFrameNumber A,FFrameNumber B)
```

AST · строки 88–93

```
90 Объявляет — FFrameNumber Result = A;
91 Обновляет Result.Value операцией += с B.Value
92 Возвращает Result
```

<a id="sym-1579782"></a>

## UTimeManagementBlueprintLibrary::Subtract_FrameNumberFrameNumber

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 95 · function

```
FFrameNumber UTimeManagementBlueprintLibrary::Subtract_FrameNumberFrameNumber(FFrameNumber A,FFrameNumber B)
```

AST · строки 95–100

```
97 Объявляет — FFrameNumber Result = A;
98 Обновляет Result.Value операцией -= с B.Value
99 Возвращает Result
```

<a id="sym-1579783"></a>

## UTimeManagementBlueprintLibrary::Add_FrameNumberInteger

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 102 · function

```
FFrameNumber UTimeManagementBlueprintLibrary::Add_FrameNumberInteger(FFrameNumber A,int32 B)
```

AST · строки 102–107

```
104 Объявляет — FFrameNumber Result = A;
105 Обновляет Result.Value операцией += с B
106 Возвращает Result
```

<a id="sym-1579784"></a>

## UTimeManagementBlueprintLibrary::Subtract_FrameNumberInteger

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 109 · function

```
FFrameNumber UTimeManagementBlueprintLibrary::Subtract_FrameNumberInteger(FFrameNumber A,int32 B)
```

AST · строки 109–114

```
111 Объявляет — FFrameNumber Result = A;
112 Обновляет Result.Value операцией -= с B
113 Возвращает Result
```

<a id="sym-1579785"></a>

## UTimeManagementBlueprintLibrary::Multiply_FrameNumberInteger

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 116 · function

```
FFrameNumber UTimeManagementBlueprintLibrary::Multiply_FrameNumberInteger(FFrameNumber A,int32 B)
```

AST · строки 116–121

```
118 Объявляет — FFrameNumber Result = A;
119 Обновляет Result.Value операцией *= с B
120 Возвращает Result
```

<a id="sym-1579786"></a>

## UTimeManagementBlueprintLibrary::Divide_FrameNumberInteger

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 123 · function

```
FFrameNumber UTimeManagementBlueprintLibrary::Divide_FrameNumberInteger(FFrameNumber A,int32 B)
```

AST · строки 123–128

```
125 Объявляет — FFrameNumber Result = A;
126 Обновляет Result.Value операцией /= с B
127 Возвращает Result
```

<a id="sym-1579787"></a>

## UTimeManagementBlueprintLibrary::Conv_FrameNumberToInteger

Source/Runtime/TimeManagement/Private/TimeManagementBlueprintLibrary.cpp, строка 130 · function

```
int32 UTimeManagementBlueprintLibrary::Conv_FrameNumberToInteger(const FFrameNumber & InFrameNumber)
```

AST · строки 130–133

```
132 Возвращает InFrameNumber.Value
```

<a id="sym-1579788"></a>

## FTimeManagementModule::GetTimedDataInputCollection

Source/Runtime/TimeManagement/Private/TimeManagementModule.cpp, строка 14 · function

```
FTimedDataInputCollection & FTimeManagementModule::GetTimedDataInputCollection()
```

Границы Ctags · строки 14–14

```
14 Возвращает Collection
```

<a id="sym-1579789"></a>

## FTimeManagementModule::GetAllCommonFrameRates

Source/Runtime/TimeManagement/Private/TimeManagementModule.cpp, строка 15 · function

```
TArrayView<const struct FCommonFrameRateInfo> FTimeManagementModule::GetAllCommonFrameRates()
```

Возвращает результат FCommonFrameRates::GetAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FCommonFrameRates::GetAll()
```

<a id="sym-1579790"></a>

## FTimeManagementModule::CreateFrameRatePicker

Source/Runtime/TimeManagement/Private/TimeManagementModule.cpp, строка 17 · function

```
TSharedRef<SFrameRatePicker> FTimeManagementModule::CreateFrameRatePicker(SFrameRatePicker::FArguments Arguments)
```

Возвращает результат SArgumentNew с аргументами Arguments, SFrameRatePicker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает SArgumentNew(Arguments, SFrameRatePicker)
```

<a id="sym-1579791"></a>

## IMPLEMENT_MODULE

Source/Runtime/TimeManagement/Private/TimeManagementModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FTimeManagementModule,TimeManagement)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1579792"></a>

## UTimeSynchronizationSource::UTimeSynchronizationSource

Source/Runtime/TimeManagement/Private/TimeSynchronizationSource.cpp, строка 12 · function

```
UTimeSynchronizationSource::UTimeSynchronizationSource(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer) , bUseForSynchronization(true)
15 Пустое тело функции.
```

<a id="sym-1579793"></a>

## UTimeSynchronizationSource::GetVisualWidget

Source/Runtime/TimeManagement/Private/TimeSynchronizationSource.cpp, строка 20 · function

```
TSharedRef<SWidget> UTimeSynchronizationSource::GetVisualWidget() const
```

AST · строки 20–23

```
22 Возвращает SNullWidget::NullWidget
```

<a id="sym-1579794"></a>

## UTimecodeCustomTimeStep::Initialize

Source/Runtime/TimeManagement/Private/TimecodeCustomTimeStep.cpp, строка 16 · function

```
bool UTimecodeCustomTimeStep::Initialize(UEngine * InEngine)
```

AST · строки 16–25

```
18 Вызывает check(InEngine)
21 Записывает в InitializedSeconds значение FApp::GetCurrentTime()
22 Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
24 Возвращает true
```

<a id="sym-1579795"></a>

## UTimecodeCustomTimeStep::Shutdown

Source/Runtime/TimeManagement/Private/TimecodeCustomTimeStep.cpp, строка 28 · function

```
void UTimecodeCustomTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 28–35

```
30 Вызывает check(InEngine)
32 Вызывает InEngine->OnTimecodeProviderChanged().RemoveAll(this)
34 Записывает в State значение ECustomTimeStepSynchronizationState::Closed
```

<a id="sym-1579796"></a>

## UTimecodeCustomTimeStep::UpdateTimeStep

Source/Runtime/TimeManagement/Private/TimecodeCustomTimeStep.cpp, строка 38 · function

```
bool UTimecodeCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

AST · строки 38–137

```
40 Вызывает check(InEngine)
43 Объявляет — bool bFirstFrame = false;
44 Если (State == ECustomTimeStepSynchronizationState::Synchronizing)
46   Записывает в bFirstFrame значение InitializeFirstStep(InEngine)
49 Если (State != ECustomTimeStepSynchronizationState::Synchronized || bFirstFrame)
51   Возвращает true
55 Вызывает UpdateApplicationLastTime()
58 Записывает в MaxDeltaTime значение FMath::Max(0.f, MaxDeltaTime)
60 Объявляет — double ActualWaitTime = 0.0;
61 Объявляет — bool bSucceed = false;
62 Объявляет — FTimecode NewTimecode;
64 Объявляет — FSimpleScopeSecondsCounter ActualWaitTimeCounter(ActualWaitTime);
66 Объявляет — double BeforeSeconds = FPlatformTime::Seconds();
67 Цикл с условием — while(FPlatformTime::Seconds() - BeforeSeconds < MaxDeltaTime)
69   Объявляет — UTimecodeProvider* TimecodeProvider = InEngine->GetTimecodeProvider();
71   Если (TimecodeProvider == nullptr)
73     Вызывает UE_LOGF(LogTimeManagement, Error, "There is no Timecode Provider for '%ls'.", *GetName())
74     Записывает в State значение ECustomTimeStepSynchronizationState::Error
75     Возвращает true
78   Если (TimecodeProvider->GetSynchronizationState() != ETimecodeProviderSynchronizationState::Synchronized)
80     Вызывает UE_LOGF(LogTimeManagement, Error, "Timecode Provider '%ls' became invalid for '%ls'.", *TimecodeProvider->GetName(), *GetName())
81     Записывает в State значение ECustomTimeStepSynchronizationState::Error
82     Возвращает true
85   Вызывает TimecodeProvider->FetchAndUpdate()
86   Записывает в NewTimecode значение TimecodeProvider->GetTimecode()
87   Если (bIgnoreSubframes)
89     Записывает в NewTimecode.Subframe значение 0.f
92   Если (NewTimecode == PreviousTimecode)
94     Вызывает FPlatformProcess::SleepNoStats(0.f)
96   Иначе
98     Записывает в bSucceed значение true
99     Выходит из ближайшего цикла или switch — break;
104 Объявляет — FFrameRate FrameRate = GetFixedFrameRate();
107 Если (bSucceed && bErrorIfFrameAreNotConsecutive)
109   Объявляет — FFrameNumber PreviousFrameNumber = PreviousTimecode.ToFrameNumber(FrameRate);
110   Объявляет — FFrameNumber NewFrameNumber = NewTimecode.ToFrameNumber(FrameRate);
112   Если (NewFrameNumber != PreviousFrameNumber + 1)
114     Вызывает UE_LOGF(LogTimeManagement, Error, "The timecode is not consecutive for '%ls'. Previous: '%ls'. Current '%ls'." , *GetName() , *PreviousTimecode.ToString() , *NewTimecode.ToString())
118     Записывает в State значение ECustomTimeStepSynchronizationState::Error
122 Записывает в PreviousTimecode значение NewTimecode
123 Записывает в PreviousFrameRate значение FrameRate
126 Вызывает FApp::SetDeltaTime(FrameRate.AsInterval())
127 Вызывает FApp::SetIdleTime(ActualWaitTime)
128 Вызывает FApp::SetCurrentTime(FApp::GetLastTime() + FApp::GetDeltaTime())
130 Если (!bSucceed)
132   Вызывает UE_LOGF(LogTimeManagement, Error, "It took more than %f to update '%ls'.", MaxDeltaTime, *GetName())
133   Записывает в State значение ECustomTimeStepSynchronizationState::Error
136 Возвращает false
```

<a id="sym-1579797"></a>

## UTimecodeCustomTimeStep::InitializeFirstStep

Source/Runtime/TimeManagement/Private/TimecodeCustomTimeStep.cpp, строка 140 · function

```
bool UTimecodeCustomTimeStep::InitializeFirstStep(UEngine * InEngine)
```

AST · строки 140–171

```
142 Объявляет — bool bFirstFrame = true;
144 Объявляет — const UTimecodeProvider* TimecodeProvider = InEngine->GetTimecodeProvider();
145 Если (TimecodeProvider == nullptr)
147   Вызывает UE_LOGF(LogTimeManagement, Error, "There is no Timecode Provider for '%ls'.", *GetName())
148   Записывает в State значение ECustomTimeStepSynchronizationState::Error
149   Возвращает false
152 Если (TimecodeProvider->GetSynchronizationState() == ETimecodeProviderSynchronizationState::Synchronized)
154   Записывает в PreviousTimecode значение TimecodeProvider->GetTimecode()
155   Записывает в PreviousFrameRate значение TimecodeProvider->GetFrameRate()
156   Вызывает InEngine->OnTimecodeProviderChanged().AddUObject(this, &UTimecodeCustomTimeStep::OnTimecodeProviderChanged)
157   Записывает в State значение ECustomTimeStepSynchronizationState::Synchronized
158   Записывает в bFirstFrame значение true
160 Иначе
160   Если (!bWarnAboutSynchronizationState)
162     Объявляет — const double NumberOfSecondsBeforeWarning = 10.0;
163     Если ((FApp::GetCurrentTime() - InitializedSeconds) > NumberOfSecondsBeforeWarning)
165       Записывает в bWarnAboutSynchronizationState значение true
166       Вызывает UE_LOGF(LogTimeManagement, Warning, "The TimecodeProvider '%ls' is not Synchronized for '%ls'.", *TimecodeProvider->GetName(), *GetName())
170 Возвращает bFirstFrame
```

<a id="sym-1579798"></a>

## UTimecodeCustomTimeStep::OnTimecodeProviderChanged

Source/Runtime/TimeManagement/Private/TimecodeCustomTimeStep.cpp, строка 173 · function

```
void UTimecodeCustomTimeStep::OnTimecodeProviderChanged()
```

AST · строки 173–181

```
176 Если (bErrorIfTimecodeProviderChanged)
178   Вызывает UE_LOGF(LogTimeManagement, Error, "The Timecode Provider changed for '%ls'.", *GetName())
179   Записывает в State значение ECustomTimeStepSynchronizationState::Error
```

<a id="sym-1579799"></a>

## SFrameRateEntryBox::Construct

Source/Runtime/TimeManagement/Private/Widgets/SFrameRateEntryBox.cpp, строка 14 · function

```
void SFrameRateEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 14–35

```
16 Записывает в ValueAttribute значение InArgs._Value
17 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
18 Записывает в HasMultipleValuesAttribute значение InArgs._HasMultipleValues
20 Вызывает SetToolTipText(LOCTEXT("ToolTip", "Enter a custom framerate in any of the following formats:\n\n64fps\n0.001s\n120000/1001 (e.g. for NTSC 120)"))
22 Записывает в ErrorReporting значение SNew(SErrorHint)
23 Операция — ChildSlot [ SNew(SEditableTextBox) .Text(this, &SFrameRateEntryBox::GetValueText) .OnTextCommitted(this, &SFrameRateEntryBox::ValueTextComitted) .ErrorReporting(ErrorReporting) .ClearKeyboardFocusOnCommit(false) .SelectAllTextWhenFocused(true) .Style(InArgs._Style) .Font(InArgs._Font) .ForegroundColor(InArgs._ForegroundColor) ]
```

<a id="sym-1579800"></a>

## SFrameRateEntryBox::GetValueText

Source/Runtime/TimeManagement/Private/Widgets/SFrameRateEntryBox.cpp, строка 37 · function

```
FText SFrameRateEntryBox::GetValueText() const
```

AST · строки 37–49

```
39 Объявляет — FFrameRate Value = ValueAttribute.Get();
40 Объявляет — FText FrameRateText = Value.ToPrettyText();
42 Объявляет — double DecimalValue = Value.AsDecimal();
43 Если (FMath::RoundToDouble(DecimalValue) != DecimalValue)
45   Возвращает FText::Format(LOCTEXT("ValueTextFormat", "{0} [{1}/{2} fps]"), FrameRateText, Value.Numerator, Value.Denominator)
48 Возвращает FrameRateText
```

<a id="sym-1579801"></a>

## SFrameRateEntryBox::ValueTextComitted

Source/Runtime/TimeManagement/Private/Widgets/SFrameRateEntryBox.cpp, строка 51 · function

```
void SFrameRateEntryBox::ValueTextComitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 51–74

```
53 Если (InTextCommit == ETextCommit::OnEnter)
55   Объявляет — TValueOrError<FFrameRate, FExpressionError> ParseResult = ParseFrameRate(*InNewText.ToString());
56   Если (ParseResult.IsValid())
58     Вызывает ErrorReporting->SetError(FText())
60     Если (OnValueChangedDelegate.IsBound())
62       Вызывает OnValueChangedDelegate.Execute(ParseResult.GetValue())
64     Иначе
64       Если (!ValueAttribute.IsBound())
66         Записывает в ValueAttribute значение ParseResult.GetValue()
69   Иначе
71     Вызывает ErrorReporting->SetError(ParseResult.GetError().Text)
```

<a id="sym-1579802"></a>

## SFrameRatePicker::Construct

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 13 · function

```
void SFrameRatePicker::Construct(const FArguments & InArgs)
```

AST · строки 13–48

```
15 Записывает в PresetValues значение InArgs._PresetValues
17 Записывает в ValueAttribute значение InArgs._Value
18 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
19 Записывает в HasMultipleValuesAttribute значение InArgs._HasMultipleValues
21 Записывает в RecommendedText значение InArgs._RecommendedText
22 Записывает в NotRecommendedText значение InArgs._NotRecommendedText
23 Записывает в NotRecommendedToolTip значение InArgs._NotRecommendedToolTip
25 Записывает в IsPresetRecommendedDelegate значение InArgs._IsPresetRecommended
27 Если (PresetValues.Num() == 0)
29   Объявляет — TArrayView<const FCommonFrameRateInfo> AllFrameRates = FCommonFrameRates::GetAll();
30   Записывает в PresetValues значение TArray<FCommonFrameRateInfo>(AllFrameRates.GetData(), AllFrameRates.Num())
33 Операция — ChildSlot [ SNew(SComboButton) .ComboButtonStyle(InArgs._ComboButtonStyle) .ButtonStyle(InArgs._ButtonStyle) .ForegroundColor(InArgs._ForegroundColor) .ContentPadding(InArgs._ContentPadding) .OnGetMenuContent(this, &SFrameRatePicker::BuildMenu) .ButtonContent() [ SNew(STextBlock) .Font(InArgs._Font) .Text(this, &SFrameRatePicker::GetValueText) ] ]
```

<a id="sym-1579803"></a>

## SFrameRatePicker::GetCurrentValue

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 50 · function

```
FFrameRate SFrameRatePicker::GetCurrentValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает ValueAttribute.Get()
```

<a id="sym-1579804"></a>

## SFrameRatePicker::GetValueText

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 55 · function

```
FText SFrameRatePicker::GetValueText() const
```

AST · строки 55–74

```
57 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
58 Если (bHasMultipleValues)
60   Возвращает LOCTEXT("MultipleValuesText", "<multiple values>")
63 Объявляет — FFrameRate CurrentFrameRate = ValueAttribute.Get();
65 Перебор — for (const FCommonFrameRateInfo& DropDownValue : PresetValues)
67   Если (DropDownValue.FrameRate == CurrentFrameRate)
69     Возвращает DropDownValue.DisplayName
73 Возвращает CurrentFrameRate.ToPrettyText()
```

<a id="sym-1579805"></a>

## SFrameRatePicker::BuildMenu

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 76 · function

```
TSharedRef<SWidget> SFrameRatePicker::BuildMenu()
```

AST · строки 76–159

```
78 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
80 Объявляет — bool bSeparateRecommendedValues = IsPresetRecommendedDelegate.IsBound();
82 Объявляет — TOptional<FFrameRate> CurrentFrameRate = HasMultipleValuesAttribute.Get() ? TOptional<FFrameRate>() : ValueAttribute.Get();
84 Объявляет — TSharedRef<SWidget> CustomEntry = SNew(SBox) .HAlign(HAlign_Right) .MaxDesiredWidth(100.f) [ SNew(SFrameRateEntryBox) .Value(ValueAttribute) .OnValueChanged(this, &SFrameRatePicker::SetValue) .HasMultipleValues(HasMultipleValuesAttribute) ];
94 Объявляет — FText CustomText = LOCTEXT("CustomFramerateDisplayLabel", "Custom");
96 Если (!bSeparateRecommendedValues)
98   Перебор — for (const FCommonFrameRateInfo& Preset : PresetValues)
100     Объявляет — FFrameRate ThisFrameRate = Preset.FrameRate;
102     Объявляет — FUIAction MenuAction( FExecuteAction::CreateSP(this, &SFrameRatePicker::SetValue, ThisFrameRate), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ThisFrameRate]{ return ValueAttribute.IsSet() && ValueAttribute.Get() == ThisFrameRate; }) );
107     Вызывает MenuBuilder.AddMenuEntry(Preset.DisplayName, Preset.Description, FSlateIcon(), MenuAction, NAME_None, EUserInterfaceActionType::RadioButton)
110   Вызывает MenuBuilder.AddWidget(CustomEntry, CustomText)
112 Иначе
114   Объявляет — TArray<FCommonFrameRateInfo> RecommendedRates;
115   Перебор — for (const FCommonFrameRateInfo& Preset : PresetValues)
117     Если (IsPresetRecommendedDelegate.Execute(Preset.FrameRate))
119       Вызывает RecommendedRates.Add(Preset)
122   Вызывает RecommendedRates.Sort( [](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); } )
129   Вызывает MenuBuilder.BeginSection(NAME_None, RecommendedText.Get())
131   Перебор — for (const FCommonFrameRateInfo& Preset : RecommendedRates)
133     Объявляет — FFrameRate ThisFrameRate = Preset.FrameRate;
135     Объявляет — FUIAction MenuAction( FExecuteAction::CreateSP(this, &SFrameRatePicker::SetValue, ThisFrameRate), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ThisFrameRate]{ return ValueAttribute.IsSet() && ValueAttribute.Get() == ThisFrameRate; }) );
140     Вызывает MenuBuilder.AddMenuEntry(Preset.DisplayName, Preset.Description, FSlateIcon(), MenuAction, NAME_None, EUserInterfaceActionType::RadioButton)
143   Вызывает MenuBuilder.AddWidget(CustomEntry, CustomText)
145   Вызывает MenuBuilder.EndSection()
147   Вызывает MenuBuilder.AddMenuSeparator()
148   Если (RecommendedRates.Num() < PresetValues.Num())
150     Вызывает MenuBuilder.AddSubMenu( NotRecommendedText, NotRecommendedToolTip, FNewMenuDelegate::CreateSP(this, &SFrameRatePicker::PopulateNotRecommendedMenu) )
158 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1579806"></a>

## SFrameRatePicker::BuildMenu::__anon3b4fb57c0102

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 105 · function

```
SFrameRatePicker::BuildMenu::__anon3b4fb57c0102
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this, ThisFrameRate]
105 Возвращает ValueAttribute.IsSet() && ValueAttribute.Get() == ThisFrameRate
```

<a id="sym-1579807"></a>

## SFrameRatePicker::BuildMenu::__anon3b4fb57c0202

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 124 · function

```
SFrameRatePicker::BuildMenu::__anon3b4fb57c0202(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-1579808"></a>

## SFrameRatePicker::BuildMenu::__anon3b4fb57c0302

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 138 · function

```
SFrameRatePicker::BuildMenu::__anon3b4fb57c0302
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this, ThisFrameRate]
138 Возвращает ValueAttribute.IsSet() && ValueAttribute.Get() == ThisFrameRate
```

<a id="sym-1579809"></a>

## SFrameRatePicker::PopulateNotRecommendedMenu

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 161 · function

```
void SFrameRatePicker::PopulateNotRecommendedMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 161–192

```
163 Объявляет — TOptional<FFrameRate> CurrentFrameRate = HasMultipleValuesAttribute.Get() ? TOptional<FFrameRate>() : ValueAttribute.Get();
165 Объявляет — TArray<FCommonFrameRateInfo> NotRecommendedRates;
166 Перебор — for (const FCommonFrameRateInfo& Preset : PresetValues)
168   Если (!IsPresetRecommendedDelegate.Execute(Preset.FrameRate))
170     Вызывает NotRecommendedRates.Add(Preset)
173 Вызывает NotRecommendedRates.Sort( [](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); } )
180 Перебор — for (const FCommonFrameRateInfo& Preset : NotRecommendedRates)
182   Объявляет — FFrameRate ThisFrameRate = Preset.FrameRate;
184   Объявляет — FUIAction MenuAction( FExecuteAction::CreateSP(this, &SFrameRatePicker::SetValue, ThisFrameRate), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ThisFrameRate]{ return ValueAttribute.IsSet() && ValueAttribute.Get() == ThisFrameRate; }) );
189   Вызывает MenuBuilder.AddMenuEntry(Preset.DisplayName, Preset.Description, FSlateIcon(), MenuAction, NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-1579810"></a>

## SFrameRatePicker::PopulateNotRecommendedMenu::__anon3b4fb57c0402

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 175 · function

```
SFrameRatePicker::PopulateNotRecommendedMenu::__anon3b4fb57c0402(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-1579811"></a>

## SFrameRatePicker::PopulateNotRecommendedMenu::__anon3b4fb57c0502

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 187 · function

```
SFrameRatePicker::PopulateNotRecommendedMenu::__anon3b4fb57c0502
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [this, ThisFrameRate]
187 Возвращает ValueAttribute.IsSet() && ValueAttribute.Get() == ThisFrameRate
```

<a id="sym-1579812"></a>

## SFrameRatePicker::SetValue

Source/Runtime/TimeManagement/Private/Widgets/SFrameRatePicker.cpp, строка 194 · function

```
void SFrameRatePicker::SetValue(FFrameRate InValue)
```

AST · строки 194–204

```
196 Если (OnValueChangedDelegate.IsBound())
198   Вызывает OnValueChangedDelegate.ExecuteIfBound(InValue)
200 Иначе
200   Если (ValueAttribute.IsBound())
202     Записывает в ValueAttribute значение InValue
```

<a id="sym-1579813"></a>

## STimecode::STimecode

Source/Runtime/TimeManagement/Private/Widgets/STimecode.cpp, строка 28 · function

```
STimecode::STimecode()
```

AST · строки 28–32

```
30 Вызывает SetCanTick(false)
31 Записывает в bCanSupportFocus значение false
```

<a id="sym-1579814"></a>

## STimecode::Construct

Source/Runtime/TimeManagement/Private/Widgets/STimecode.cpp, строка 34 · function

```
void STimecode::Construct(const FArguments & InArgs)
```

AST · строки 34–45

```
36 Записывает в Timecode значение InArgs._Timecode
37 Записывает в TimecodeFont значение InArgs._TimecodeFont
38 Записывает в TimecodeColor значение InArgs._TimecodeColor
39 Записывает в bDisplayLabel значение InArgs._DisplayLabel
40 Записывает в LabelFont значение InArgs._LabelFont
41 Записывает в LabelColor значение InArgs._LabelColor
42 Записывает в bDisplaySubframes значение InArgs._bDisplaySubframes
44 Записывает в TextLayoutCache значение MakeUnique<FSlateTextBlockLayout>(this, FTextBlockStyle::GetDefault(), ETextShapingMethod::Auto, ETextFlowDirection::LeftToRight, FCreateSlateTextLayout(), FPlainTextLayoutMarshaller::Create(), nullptr)
```

<a id="sym-1579815"></a>

## STimecode::OnPaint

Source/Runtime/TimeManagement/Private/Widgets/STimecode.cpp, строка 47 · function

```
int32 STimecode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 47–118

```
49 Объявляет — const ESlateDrawEffect DrawEffects = ESlateDrawEffect::None;
51 Объявляет — const FTimecode TimecodeToPaint = Timecode.Get();
52 Объявляет — const FString TimecodeToPaintString = TimecodeToPaint.ToString(false /* bForceSignDisplay */, bDisplaySubframes);
54 Объявляет — const FSlateFontInfo& TimecodeFontInfo = TimecodeFont.Get();
56 Объявляет — int32 NewLayerId = LayerId+1;
58 Объявляет — const FLinearColor& CurrentTimecodeColor = TimecodeColor.Get().GetColor(InWidgetStyle);
59 Вызывает FSlateDrawElement::MakeText(OutDrawElements, NewLayerId, AllottedGeometry.ToPaintGeometry(), TimecodeToPaintString, TimecodeFontInfo, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * CurrentTimecodeColor)
61 Если (bDisplayLabel.Get())
63   Объявляет — const FLinearColor& LabelLinearColor = LabelColor.Get().GetColor(InWidgetStyle);
64   Объявляет — const FSlateFontInfo& LabelFontInfo = LabelFont.Get();
66   Объявляет — const TSharedRef< FSlateFontMeasure >& FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
67   Объявляет — const TCHAR SeparatorToken = TimecodeToPaint.bDropFrameFormat ? TEXT(';') : TEXT(':');
68   Объявляет — const FVector2D TimecodeSizeSize = FontMeasureService->Measure(TimecodeToPaintString, TimecodeFontInfo);
72   Объявляет — bool bLookForNumber = true;
73   Объявляет — int32 LabelIndex = 0;
74   Цикл — for(int32 CharIndex = 0; CharIndex < TimecodeToPaintString.Len(); ++CharIndex)
76     Объявляет — int32 LastSeparatorIndex = INDEX_NONE;
77     Вызывает TimecodeToPaintString.FindLastChar(SeparatorToken, LastSeparatorIndex)
78     Вызывает check(LastSeparatorIndex != INDEX_NONE)
80     Если (bLookForNumber)
82       Если (FChar::IsDigit(TimecodeToPaintString[CharIndex]))
84         Записывает в bLookForNumber значение false
86         Объявляет — FVector2D Offset = FontMeasureService->Measure(TimecodeToPaintString, 0, CharIndex, TimecodeFontInfo);
87         Обновляет Offset.Y операцией += с TimecodeImpl::LabelOffsetY
88         Вызывает FSlateDrawElement::MakeText(OutDrawElements, NewLayerId, AllottedGeometry.ToOffsetPaintGeometry(Offset), TimecodeImpl::Labels[LabelIndex], LabelFontInfo, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * LabelLinearColor)
90         Операция — ++LabelIndex
91         Если (LabelIndex > TimecodeImpl::NumberOfLabels)
93           Выходит из ближайшего цикла или switch — break;
97     Иначе
99       Если (TimecodeToPaintString[CharIndex] == SeparatorToken)
101         Операция — ++CharIndex
103         Объявляет — FVector2D Offset = FontMeasureService->Measure(TimecodeToPaintString, 0, CharIndex, TimecodeFontInfo);
104         Обновляет Offset.Y операцией += с TimecodeImpl::LabelOffsetY
105         Вызывает FSlateDrawElement::MakeText(OutDrawElements, NewLayerId, AllottedGeometry.ToOffsetPaintGeometry(Offset), TimecodeImpl::Labels[LabelIndex], LabelFontInfo, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * LabelLinearColor)
107         Операция — ++LabelIndex
108         Если (LabelIndex > TimecodeImpl::NumberOfLabels)
110           Выходит из ближайшего цикла или switch — break;
117 Возвращает NewLayerId
```

<a id="sym-1579816"></a>

## STimecode::ComputeDesiredSize

Source/Runtime/TimeManagement/Private/Widgets/STimecode.cpp, строка 120 · function

```
FVector2D STimecode::ComputeDesiredSize(float LayoutScale) const
```

AST · строки 120–154

```
122 Объявляет — const FTimecode TimecodeToPaint = Timecode.Get();
123 Объявляет — const FString TimecodeString = Timecode.Get().ToString(false /* bForceSignDisplay */, bDisplaySubframes);
125 Если (bDisplayLabel.Get())
127   Объявляет — const TSharedRef< FSlateFontMeasure >& FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
128   Объявляет — const FVector2D TimecodeSize = FontMeasureService->Measure(TimecodeString, TimecodeFont.Get());
129   Объявляет — const FVector2D LabelSize = bDisplayLabel.Get() ? FontMeasureService->Measure(TEXT("HR"), LabelFont.Get()) : FVector2D::ZeroVector;
130   Возвращает FVector2D(TimecodeSize.X, TimecodeSize.Y + LabelSize.Y + TimecodeImpl::LabelOffsetY)
132 Иначе
135   Объявляет — FTextBlockStyle Style;
136   Вызывает Style.SetFont(TimecodeFont.Get())
138   Объявляет — const FVector2D DesiredHorizontalTextSize = TextLayoutCache->ComputeDesiredSize( FSlateTextBlockLayout::FWidgetDesiredSizeArgs( FText::FromString(TimecodeString), FText(), 0.f, false, ETextWrappingPolicy::DefaultWrapping, ETextTransformPolicy::None, FMargin(), 1.f, true, ETextJustify::Left), LayoutScale, Style);
152   Возвращает DesiredHorizontalTextSize
```

<a id="sym-1579817"></a>

## STimecode::ComputeVolatility

Source/Runtime/TimeManagement/Private/Widgets/STimecode.cpp, строка 156 · function

```
bool STimecode::ComputeVolatility() const
```

AST · строки 156–165

```
158 Возвращает SLeafWidget::ComputeVolatility() || Timecode.IsBound() || TimecodeFont.IsBound() || TimecodeColor.IsBound() || bDisplayLabel.IsBound() || LabelFont.IsBound() || LabelColor.IsBound()
```

<a id="sym-1579818"></a>

## UCatchupFixedRateCustomTimeStep::Initialize

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 29 · prototype

```
bool UCatchupFixedRateCustomTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579654)

Комментарий исходника

```
~ Begin UFixedFrameRateCustomTimeStep interface
```

<a id="sym-1579819"></a>

## UCatchupFixedRateCustomTimeStep::Shutdown

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 30 · prototype

```
void UCatchupFixedRateCustomTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579655)

<a id="sym-1579820"></a>

## UCatchupFixedRateCustomTimeStep::UpdateTimeStep

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 31 · prototype

```
bool UCatchupFixedRateCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579656)

<a id="sym-1579821"></a>

## UCatchupFixedRateCustomTimeStep::GetSynchronizationState

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 32 · prototype

```
ECustomTimeStepSynchronizationState UCatchupFixedRateCustomTimeStep::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579657)

<a id="sym-1579822"></a>

## UCatchupFixedRateCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 33 · prototype

```
FFrameRate UCatchupFixedRateCustomTimeStep::GetFixedFrameRate() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579658)

<a id="sym-1579823"></a>

## UCatchupFixedRateCustomTimeStep::GetUnderlyingClockTime_AnyThread

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 37 · prototype

```
TOptional<double> UCatchupFixedRateCustomTimeStep::GetUnderlyingClockTime_AnyThread()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579659)

Комментарий исходника

```
~ Begin IClockedTimeStep interface
```

<a id="sym-1579824"></a>

## UCatchupFixedRateCustomTimeStep::BlockUntilPlatformSeconds

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 43 · prototype

```
void UCatchupFixedRateCustomTimeStep::BlockUntilPlatformSeconds(const double TargetPlatformSeconds) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579660)

Комментарий исходника

```
Blocks until platform time reaches the given time
```

<a id="sym-1579825"></a>

## UCatchupFixedRateCustomTimeStep::CalculateDeltaSeconds

Source/Runtime/TimeManagement/Public/CatchupFixedRateCustomTimeStep.h, строка 49 · prototype

```
double UCatchupFixedRateCustomTimeStep::CalculateDeltaSeconds(const double CurrentSimulationSeconds,const double CurrentPlatformSeconds) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579661)

Комментарий исходника

```
Calculates the delta time to apply for the current frame based on the difference between simulation time and platform time.
Adjusts the simulation delta time to account for systemic fall-behind, allowing the simulation to catch up smoothly.
```

<a id="sym-1579826"></a>

## FCommonFrameRates::FPS_12

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 42 · function

```
FFrameRate FCommonFrameRates::FPS_12()
```

AST · строки 42–42

```
42 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_12].FrameRate
```

<a id="sym-1579827"></a>

## FCommonFrameRates::FPS_15

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 43 · function

```
FFrameRate FCommonFrameRates::FPS_15()
```

AST · строки 43–43

```
43 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_15].FrameRate
```

<a id="sym-1579828"></a>

## FCommonFrameRates::FPS_24

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 44 · function

```
FFrameRate FCommonFrameRates::FPS_24()
```

AST · строки 44–44

```
44 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_24].FrameRate
```

<a id="sym-1579829"></a>

## FCommonFrameRates::FPS_25

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 45 · function

```
FFrameRate FCommonFrameRates::FPS_25()
```

AST · строки 45–45

```
45 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_25].FrameRate
```

<a id="sym-1579830"></a>

## FCommonFrameRates::FPS_30

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 46 · function

```
FFrameRate FCommonFrameRates::FPS_30()
```

AST · строки 46–46

```
46 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_30].FrameRate
```

<a id="sym-1579831"></a>

## FCommonFrameRates::FPS_48

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 47 · function

```
FFrameRate FCommonFrameRates::FPS_48()
```

AST · строки 47–47

```
47 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_48].FrameRate
```

<a id="sym-1579832"></a>

## FCommonFrameRates::FPS_50

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 48 · function

```
FFrameRate FCommonFrameRates::FPS_50()
```

AST · строки 48–48

```
48 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_50].FrameRate
```

<a id="sym-1579833"></a>

## FCommonFrameRates::FPS_60

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 49 · function

```
FFrameRate FCommonFrameRates::FPS_60()
```

AST · строки 49–49

```
49 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_60].FrameRate
```

<a id="sym-1579834"></a>

## FCommonFrameRates::FPS_100

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 50 · function

```
FFrameRate FCommonFrameRates::FPS_100()
```

AST · строки 50–50

```
50 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_100].FrameRate
```

<a id="sym-1579835"></a>

## FCommonFrameRates::FPS_120

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 51 · function

```
FFrameRate FCommonFrameRates::FPS_120()
```

AST · строки 51–51

```
51 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_120].FrameRate
```

<a id="sym-1579836"></a>

## FCommonFrameRates::FPS_240

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 52 · function

```
FFrameRate FCommonFrameRates::FPS_240()
```

AST · строки 52–52

```
52 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::FPS_240].FrameRate
```

<a id="sym-1579837"></a>

## FCommonFrameRates::NTSC_24

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 54 · function

```
FFrameRate FCommonFrameRates::NTSC_24()
```

AST · строки 54–54

```
54 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::NTSC_24].FrameRate
```

<a id="sym-1579838"></a>

## FCommonFrameRates::NTSC_30

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 55 · function

```
FFrameRate FCommonFrameRates::NTSC_30()
```

AST · строки 55–55

```
55 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::NTSC_30].FrameRate
```

<a id="sym-1579839"></a>

## FCommonFrameRates::NTSC_60

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 56 · function

```
FFrameRate FCommonFrameRates::NTSC_60()
```

AST · строки 56–56

```
56 Возвращает AllFrameRates[(NumericType)ECommonFrameRate::NTSC_60].FrameRate
```

<a id="sym-1579840"></a>

## FCommonFrameRates::GetAll

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 58 · prototype

```
TArrayView<const FCommonFrameRateInfo> FCommonFrameRates::GetAll()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579662)

<a id="sym-1579841"></a>

## FCommonFrameRates::Contains

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 60 · function

```
bool FCommonFrameRates::Contains(FFrameRate FrameRateToCheck)
```

AST · строки 60–63

```
62 Возвращает Find(FrameRateToCheck) != nullptr
```

<a id="sym-1579842"></a>

## FCommonFrameRates::Find

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 65 · prototype

```
const FCommonFrameRateInfo * FCommonFrameRates::Find(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579663)

<a id="sym-1579843"></a>

## FCommonFrameRates::Find

Source/Runtime/TimeManagement/Public/CommonFrameRates.h, строка 73 · prototype

```
const FCommonFrameRateInfo * FCommonFrameRates::Find(const double InFrameRateAsDecimal,const double Tolerance=UE_DOUBLE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579664)

Комментарий исходника

```
Find a common frame rate that matches the given frame rate as a decimal number of frames per second.

 @param InFrameRateAsDecimal: Frame rate (in frames per second) to search for.
 @param Tolerance: Numerical tolerance to use when searching for a frame rate match.
 @return: a pointer to the matching common frame rate if a match was found, or nullptr otherwise.
```

<a id="sym-1579844"></a>

## IClockedTimeStep::GetUnderlyingClockTime_AnyThread

Source/Runtime/TimeManagement/Public/Estimation/IClockedTimeStep.h, строка 27 · prototype

```
TOptional<double> IClockedTimeStep::GetUnderlyingClockTime_AnyThread()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579845"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FTimecodeEstimator

Source/Runtime/TimeManagement/Public/Estimation/TimecodeEstimator.h, строка 76 · prototype

```
UE_API UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FTimecodeEstimator(SIZE_T InNumSamples,UTimecodeProvider & InTimecode UE_LIFETIMEBOUND,IClockedTimeStep & InEngineCustomTimeStep UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param InNumSamples The number of samples to used for linear regression.
@param InTimecode The timecoder provider for which we estimate the current frame's time. Caller ensures this outlives the constructed FTimecodeEstimator.
@param InEngineCustomTimeStep The provider of the current clock time. Caller ensures this outlives the constructed FTimecodeEstimator.
```

<a id="sym-1579846"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FetchAndUpdate

Source/Runtime/TimeManagement/Public/Estimation/TimecodeEstimator.h, строка 87 · prototype

```
UE_API TOptional<FFetchAndUpdateStats> UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::FetchAndUpdate()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579669)

Комментарий исходника

```
Samples the current timecode and associates it with the underlying clock value.

@return Metadata about how update has occured, e.g. the "real", frame time sampled from the timecode provider.
Unset if the custom time step's clock could not be read.
```

<a id="sym-1579847"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::EstimateFrameTime

Source/Runtime/TimeManagement/Public/Estimation/TimecodeEstimator.h, строка 93 · prototype

```
UE_API FQualifiedFrameTime UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::EstimateFrameTime() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579670)

Комментарий исходника

```
Gets the current (cached) estimated frame time. If this is called before FetchAndUpdate() call then no cached timecode will
be available and thus it will use the base timecode implementation to query the estimated frame time.
```

<a id="sym-1579848"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::CalculateEstimatedFrameTime

Source/Runtime/TimeManagement/Public/Estimation/TimecodeEstimator.h, строка 100 · prototype

```
void UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::CalculateEstimatedFrameTime()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579671)

Комментарий исходника

```
Calculate the next qualified frame time based on the samples store in our regression estimator.  This is called on FetchAndUpdate()
and updates the internal cached frametime value.
```

<a id="sym-1579849"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::RoundFrameOrResetEstimator

Source/Runtime/TimeManagement/Public/Estimation/TimecodeEstimator.h, строка 107 · prototype

```
FFrameTime UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::RoundFrameOrResetEstimator(const FFrameTime & UnroundedEstimatedTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579672)

Комментарий исходника

```
Uses the previous frame time to determine the correct way to round the computed regression value to the correct TC value. This
function may reset the regressor if a negative step was detected.  This could happen in TC rollover or bad data from the
underlying provider.
```

<a id="sym-1579850"></a>

## UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::Reset

Source/Runtime/TimeManagement/Public/Estimation/TimecodeEstimator.h, строка 112 · prototype

```
void UE::TimeManagement::TimecodeEstimation::FTimecodeEstimator::Reset()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579673)

Комментарий исходника

```
Reset the estimator back to the startup state.  This is necessary when rollover or negative regression estimate is detected.
```

<a id="sym-1579851"></a>

## UTimecodeRegressionProvider::SupportsTimestep

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 39 · prototype

```
UE_API bool UTimecodeRegressionProvider::SupportsTimestep(UEngineCustomTimeStep * InTimestep)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579674)

Комментарий исходника

```
@return Whether InTimestep is supported for timecode regression (non-null & implements the IClockedTimeStep interface).
```

<a id="sym-1579852"></a>

## UTimecodeRegressionProvider::SetTimecodeImplementation

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 42 · prototype

```
UE_API void UTimecodeRegressionProvider::SetTimecodeImplementation(UTimecodeProvider * InTimecodeImpl)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579675)

Комментарий исходника

```
Sets the actual time code provider. You must call this before registering with the engine, i.e. before Initialize() is called.
```

<a id="sym-1579853"></a>

## UTimecodeRegressionProvider::GetLastSampledFrameTime

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 45 · prototype

```
UE_API TOptional<FQualifiedFrameTime> UTimecodeRegressionProvider::GetLastSampledFrameTime() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579676)

Комментарий исходника

```
@return Gets the frame time that was last appended to the linear regression.
```

<a id="sym-1579854"></a>

## UTimecodeRegressionProvider::GetUnderlyingTimecodeProvider

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 48 · function

```
UTimecodeProvider * UTimecodeRegressionProvider::GetUnderlyingTimecodeProvider() const
```

AST · строки 48–51

```
50 Возвращает TimecodeImpl
```

<a id="sym-1579855"></a>

## UTimecodeRegressionProvider::FetchTimecode

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 54 · function

```
bool UTimecodeRegressionProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

Возвращает результат TimecodeImpl->FetchTimecode с аргументами OutFrameTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TimecodeImpl->FetchTimecode(OutFrameTime)
```

<a id="sym-1579856"></a>

## UTimecodeRegressionProvider::FetchAndUpdate

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 58 · prototype

```
UE_API void UTimecodeRegressionProvider::FetchAndUpdate()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579677)

<a id="sym-1579857"></a>

## UTimecodeRegressionProvider::GetQualifiedFrameTime

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 59 · prototype

```
UE_API FQualifiedFrameTime UTimecodeRegressionProvider::GetQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579678)

<a id="sym-1579858"></a>

## UTimecodeRegressionProvider::GetSynchronizationState

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 60 · prototype

```
UE_API ETimecodeProviderSynchronizationState UTimecodeRegressionProvider::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579679)

<a id="sym-1579859"></a>

## UTimecodeRegressionProvider::Initialize

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 61 · prototype

```
UE_API bool UTimecodeRegressionProvider::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579680)

<a id="sym-1579860"></a>

## UTimecodeRegressionProvider::Shutdown

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 62 · prototype

```
UE_API void UTimecodeRegressionProvider::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579681)

<a id="sym-1579861"></a>

## UTimecodeRegressionProvider::SupportsAutoDetected

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 63 · function

```
bool UTimecodeRegressionProvider::SupportsAutoDetected() const
```

Возвращает результат TimecodeImpl->SupportsAutoDetected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает TimecodeImpl->SupportsAutoDetected()
```

<a id="sym-1579862"></a>

## UTimecodeRegressionProvider::SetIsAutoDetected

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 67 · function

```
void UTimecodeRegressionProvider::SetIsAutoDetected(bool bInIsAutoDetected)
```

Передаёт управление TimecodeImpl->SetIsAutoDetected с аргументами bInIsAutoDetected. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает TimecodeImpl->SetIsAutoDetected(bInIsAutoDetected)
```

<a id="sym-1579863"></a>

## UTimecodeRegressionProvider::IsAutoDetected

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 71 · function

```
bool UTimecodeRegressionProvider::IsAutoDetected() const
```

Возвращает результат TimecodeImpl->IsAutoDetected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает TimecodeImpl->IsAutoDetected()
```

<a id="sym-1579864"></a>

## UTimecodeRegressionProvider::FTimecodeEstimationState::FTimecodeEstimationState

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 95 · function

```
UTimecodeRegressionProvider::FTimecodeEstimationState::FTimecodeEstimationState(SIZE_T InNumSamples,UTimecodeProvider & InTimecode UE_LIFETIMEBOUND,IClockedTimeStep & InEngineCustomTimeStep UE_LIFETIMEBOUND)
```

AST · строки 95–99

```
98 Инициализирует — : TimecodeEstimator(InNumSamples, InTimecode, InEngineCustomTimeStep)
99 Пустое тело функции.
```

<a id="sym-1579865"></a>

## UTimecodeRegressionProvider::IsInitialized

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 105 · function

```
bool UTimecodeRegressionProvider::IsInitialized() const
```

Результат определяет оператор != для левого операнда OwningEngine и правого операнда nullptr.

AST · строки 105–108

```
107 Возвращает OwningEngine != nullptr
```

<a id="sym-1579866"></a>

## UTimecodeRegressionProvider::OnCustomTimeStepChanged

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 111 · function

```
void UTimecodeRegressionProvider::OnCustomTimeStepChanged()
```

Передаёт управление ReinitRegressionBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает ReinitRegressionBuffer()
```

<a id="sym-1579867"></a>

## UTimecodeRegressionProvider::ReinitRegressionBuffer

Source/Runtime/TimeManagement/Public/Estimation/TimecodeRegressionProvider.h, строка 114 · prototype

```
UE_API void UTimecodeRegressionProvider::ReinitRegressionBuffer()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579682)

Комментарий исходника

```
Clears the buffer if there is no custom time step.
```

<a id="sym-1579868"></a>

## UFixedFrameRateCustomTimeStep::GetDisplayName

Source/Runtime/TimeManagement/Public/FixedFrameRateCustomTimeStep.h, строка 28 · prototype

```
FString UFixedFrameRateCustomTimeStep::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579684)

Комментарий исходника

```
~ Begin UEngineCustomTimeStep interface
```

<a id="sym-1579869"></a>

## UFixedFrameRateCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Public/FixedFrameRateCustomTimeStep.h, строка 32 · prototype

```
FFrameRate UFixedFrameRateCustomTimeStep::GetFixedFrameRate() const
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1579870"></a>

## UFixedFrameRateCustomTimeStep::WaitForFixedFrameRate

Source/Runtime/TimeManagement/Public/FixedFrameRateCustomTimeStep.h, строка 36 · prototype

```
void UFixedFrameRateCustomTimeStep::WaitForFixedFrameRate() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579685)

Комментарий исходника

```
Default behavior of the engine. Used FixedFrameRate
```

<a id="sym-1579871"></a>

## UFixedFrameRateCustomTimeStep::GetFixedFrameRate_PureVirtual

Source/Runtime/TimeManagement/Public/FixedFrameRateCustomTimeStep.h, строка 39 · prototype

```
FFrameRate UFixedFrameRateCustomTimeStep::GetFixedFrameRate_PureVirtual() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579686)

<a id="sym-1579872"></a>

## FFrameNumberInterface::FFrameNumberInterface

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 32 · function

```
FFrameNumberInterface::FFrameNumberInterface(const TAttribute<EFrameNumberDisplayFormats> & InDisplayFormatAttr,const TAttribute<uint8> & InOnGetZeroPadFrameNumber,const TAttribute<FFrameRate> & InTickResolutionAttr,const TAttribute<FFrameRate> & InDisplayRateAttr)
```

AST · строки 32–42

```
33 Инициализирует — : DisplayFormatAttr(InDisplayFormatAttr) , TickResolutionAttr(InTickResolutionAttr) , DisplayRateAttr(InDisplayRateAttr) , ZeroPadFramesAttr(InOnGetZeroPadFrameNumber) , SubframeIndicator(TEXT("*"))
39 Вызывает check(InDisplayFormatAttr.IsSet())
40 Вызывает check(InTickResolutionAttr.IsSet())
41 Вызывает check(InDisplayRateAttr.IsSet())
```

<a id="sym-1579873"></a>

## FFrameNumberInterface::GetMinFractionalDigits

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 45 · function

```
int32 FFrameNumberInterface::GetMinFractionalDigits() const
```

AST · строки 45–48

```
47 Возвращает 0
```

<a id="sym-1579874"></a>

## FFrameNumberInterface::GetMaxFractionalDigits

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 49 · function

```
int32 FFrameNumberInterface::GetMaxFractionalDigits() const
```

AST · строки 49–52

```
51 Возвращает 0
```

<a id="sym-1579875"></a>

## FFrameNumberInterface::SetMinFractionalDigits

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 55 · function

```
void FFrameNumberInterface::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1579876"></a>

## FFrameNumberInterface::SetMaxFractionalDigits

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 57 · function

```
void FFrameNumberInterface::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & NewValue)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1579877"></a>

## FFrameNumberInterface::IsCharacterValid

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 60 · function

```
bool FFrameNumberInterface::IsCharacterValid(TCHAR InChar) const
```

AST · строки 60–72

```
62 Объявляет — auto IsValidLocalizedCharacter = [InChar]() -> bool { const FDecimalNumberFormattingRules& NumberFormattingRules = ExpressionParser::GetLocalizedNumberFormattingRules(); return InChar == NumberFormattingRules.GroupingSeparatorCharacter || InChar == NumberFormattingRules.DecimalSeparatorCharacter || Algo::Find(NumberFormattingRules.DigitCharacters, InChar) != 0; };
70 Объявляет — static const FString ValidChars = "1234567890()-+=\\/.,*^%%hrmsf[]:; ";
71 Возвращает InChar != 0 && (ValidChars.GetCharArray().Contains(InChar) || IsValidLocalizedCharacter())
```

<a id="sym-1579878"></a>

## FFrameNumberInterface::IsCharacterValid::__anon8418b80f0102

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 63 · function

```
bool FFrameNumberInterface::IsCharacterValid::__anon8418b80f0102()
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [InChar]
64 Объявляет — const FDecimalNumberFormattingRules& NumberFormattingRules = ExpressionParser::GetLocalizedNumberFormattingRules();
65 Возвращает InChar == NumberFormattingRules.GroupingSeparatorCharacter || InChar == NumberFormattingRules.DecimalSeparatorCharacter || Algo::Find(NumberFormattingRules.DigitCharacters, InChar) != 0
```

<a id="sym-1579879"></a>

## FFrameNumberInterface::ToString

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 74 · function

```
FString FFrameNumberInterface::ToString(const double & Value) const
```

AST · строки 74–122

```
76 Объявляет — FFrameRate SourceFrameRate = TickResolutionAttr.Get();
77 Объявляет — FFrameRate DestinationFrameRate = DisplayRateAttr.Get();
78 Объявляет — EFrameNumberDisplayFormats Format = DisplayFormatAttr.Get();
81 Объявляет — bool bIsValidRateForDropFrame = FTimecode::IsDropFormatTimecodeSupported(DestinationFrameRate);
82 Если (Format == EFrameNumberDisplayFormats::DropFrameTimecode && !bIsValidRateForDropFrame)
84   Записывает в Format значение EFrameNumberDisplayFormats::NonDropFrameTimecode
87 Выбор ветви — switch (Format)
89   Ветка EFrameNumberDisplayFormats::Frames
92     Объявляет — FFrameTime DisplayTime = FFrameRate::TransformTime(FFrameTime::FromDecimal(Value), SourceFrameRate, DestinationFrameRate);
93     Объявляет — FString SubframeSuffix = FMath::IsNearlyZero(DisplayTime.GetSubFrame()) ? TEXT("") : SubframeIndicator;
95     Возвращает FString::Printf(TEXT("%0*d%s"), ZeroPadFramesAttr.Get(), DisplayTime.GetFrame().Value, *SubframeSuffix)
97   Ветка EFrameNumberDisplayFormats::Seconds
99     Объявляет — double TimeInSeconds = SourceFrameRate.AsSeconds(FFrameTime::FromDecimal(Value));
101     Объявляет — static const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(false) .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(ZeroPadFramesAttr.Get());
105     Возвращает FastDecimalFormat::NumberToString(TimeInSeconds, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
107   Ветка EFrameNumberDisplayFormats::NonDropFrameTimecode
108   Ветка EFrameNumberDisplayFormats::DropFrameTimecode
110     Объявляет — FFrameTime InternalFrameNumber = FFrameTime::FromDecimal(Value);
111     Объявляет — FFrameTime DisplayTime = FFrameRate::TransformTime(InternalFrameNumber, SourceFrameRate, DestinationFrameRate);
112     Объявляет — FString SubframeSuffix = FMath::IsNearlyZero(DisplayTime.GetSubFrame()) ? TEXT("") : SubframeIndicator;
114     Объявляет — bool bIsDropTimecode = Format == EFrameNumberDisplayFormats::DropFrameTimecode;
116     Объявляет — FTimecode AsNonDropTimecode = FTimecode::FromFrameNumber(DisplayTime.FloorToFrame(), DestinationFrameRate, bIsDropTimecode);
117     Возвращает FString::Printf(TEXT("[%s%s]"), *AsNonDropTimecode.ToString(false), *SubframeSuffix)
119   Ветка default
120     Возвращает FString("Unsupported Format")
```

<a id="sym-1579880"></a>

## FFrameNumberInterface::FromString

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 124 · function

```
TOptional<double> FFrameNumberInterface::FromString(const FString & InString,const double & InExistingValue)
```

AST · строки 124–212

```
126 Объявляет — FFrameRate SourceFrameRate = DisplayRateAttr.Get();
127 Объявляет — FFrameRate DestinationFrameRate = TickResolutionAttr.Get();
128 Объявляет — EFrameNumberDisplayFormats FallbackFormat = DisplayFormatAttr.Get();
135 Объявляет — FFrameNumberTimeEvaluator Eval;
136 Объявляет — bool bWasTimecodeText;
137 Объявляет — TValueOrError<FFrameTime, FExpressionError> TimecodeResult = Eval.EvaluateTimecode(*InString, SourceFrameRate, DestinationFrameRate, /*Out*/bWasTimecodeText);
138 Объявляет — bool bWasFrameText;
139 Объявляет — TValueOrError<FFrameTime, FExpressionError> FrameResult = Eval.EvaluateFrame(*InString, SourceFrameRate, DestinationFrameRate, /*Out*/ bWasFrameText);
140 Объявляет — bool bWasTimeText;
141 Объявляет — TValueOrError<FFrameTime, FExpressionError> TimeResult = Eval.EvaluateTime(*InString, DestinationFrameRate, /*Out*/ bWasTimeText);
147 Если (!bWasTimecodeText && !bWasFrameText && !bWasTimeText)
151   Если (TimecodeResult.IsValid() && (FallbackFormat == EFrameNumberDisplayFormats::DropFrameTimecode || FallbackFormat == EFrameNumberDisplayFormats::NonDropFrameTimecode))
153     Возвращает TOptional<double>(TimecodeResult.GetValue().GetFrame().Value)
155   Иначе
155     Если (TimeResult.IsValid() && FallbackFormat == EFrameNumberDisplayFormats::Seconds)
157       Возвращает TOptional<double>(TimeResult.GetValue().GetFrame().Value)
159     Иначе
159       Если (FrameResult.IsValid() && FallbackFormat == EFrameNumberDisplayFormats::Frames)
161         Возвращает TOptional<double>(FrameResult.GetValue().GetFrame().Value)
164   Объявляет — static FBasicMathExpressionEvaluator Parser;
167   Если (FallbackFormat == EFrameNumberDisplayFormats::Seconds)
169     Объявляет — double TimeInSeconds = DestinationFrameRate.AsSeconds(FFrameTime::FromDecimal(InExistingValue));
171     Объявляет — TValueOrError<double, FExpressionError> Result = Parser.Evaluate(*InString, TimeInSeconds);
172     Если (Result.IsValid())
174       Объявляет — FFrameTime ResultTime = DestinationFrameRate.AsFrameTime(Result.GetValue());
176       Возвращает TOptional<double>(ResultTime.GetFrame().Value)
179   Иначе
179     Если (FallbackFormat == EFrameNumberDisplayFormats::Frames)
181       Объявляет — FFrameTime ExistingTime = FFrameRate::TransformTime(FFrameTime::FromDecimal(InExistingValue), DestinationFrameRate, SourceFrameRate);
183       Объявляет — TValueOrError<double, FExpressionError> Result = Parser.Evaluate(*InString, ExistingTime.AsDecimal());
184       Если (Result.IsValid())
186         Объявляет — FFrameTime ResultTime = FFrameRate::TransformTime(FFrameTime::FromDecimal(Result.GetValue()), SourceFrameRate, DestinationFrameRate);
188         Возвращает TOptional<double>(ResultTime.GetFrame().Value)
193   Возвращает TOptional<double>()
197 Если (bWasTimecodeText)
199   Возвращает TOptional<double>(TimecodeResult.GetValue().GetFrame().Value)
201 Иначе
201   Если (bWasTimeText)
203     Возвращает TOptional<double>(TimeResult.GetValue().GetFrame().Value)
205   Иначе
205     Если (bWasFrameText)
207       Возвращает TOptional<double>(FrameResult.GetValue().GetFrame().Value)
211 Возвращает TOptional<double>()
```

<a id="sym-1579881"></a>

## FFrameNumberInterface::GetSubframeIndicator

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 215 · function

```
FString FFrameNumberInterface::GetSubframeIndicator() const
```

AST · строки 215–218

```
217 Возвращает SubframeIndicator
```

<a id="sym-1579882"></a>

## FFrameNumberInterface::SetSubframeIndicator

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 221 · function

```
void FFrameNumberInterface::SetSubframeIndicator(const FString & InSubframeIndicator)
```

Выполняет присваивание SubframeIndicator из InSubframeIndicator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в SubframeIndicator значение InSubframeIndicator
```

<a id="sym-1579883"></a>

## FFrameNumberInterface::DisplayFormatChanged

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 226 · function

```
void FFrameNumberInterface::DisplayFormatChanged()
```

Передаёт управление OnSettingChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает OnSettingChangedEvent.Broadcast()
```

<a id="sym-1579884"></a>

## FFrameNumberInterface::GetOnSettingChanged

Source/Runtime/TimeManagement/Public/FrameNumberNumericInterface.h, строка 231 · function

```
FOnSettingChanged * FFrameNumberInterface::GetOnSettingChanged()
```

Применяет унарный оператор & к OnSettingChangedEvent и возвращает результат.

AST · строки 231–234

```
233 Возвращает &OnSettingChangedEvent
```

<a id="sym-1579885"></a>

## FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator

Source/Runtime/TimeManagement/Public/FrameNumberTimeEvaluator.h, строка 27 · prototype

```
FFrameNumberTimeEvaluator::FFrameNumberTimeEvaluator()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579687)

Комментарий исходника

```
Constructor that sets up the parser's lexer and compiler
```

<a id="sym-1579886"></a>

## FFrameNumberTimeEvaluator::EvaluateTimecode

Source/Runtime/TimeManagement/Public/FrameNumberTimeEvaluator.h, строка 30 · prototype

```
TValueOrError<FFrameTime,FExpressionError> FFrameNumberTimeEvaluator::EvaluateTimecode(const TCHAR * InExpression,const FFrameRate & InDisplayFrameRate,const FFrameRate & InTickResolution,bool & OutDirectlyParsed) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579690)

Комментарий исходника

```
Evaluate the given expression, resulting in either a double value, or an error
```

<a id="sym-1579887"></a>

## FFrameNumberTimeEvaluator::EvaluateFrame

Source/Runtime/TimeManagement/Public/FrameNumberTimeEvaluator.h, строка 31 · prototype

```
TValueOrError<FFrameTime,FExpressionError> FFrameNumberTimeEvaluator::EvaluateFrame(const TCHAR * InExpression,const FFrameRate & InDisplayFrameRate,const FFrameRate & InTickResolution,bool & OutDirectlyParsed) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579691)

<a id="sym-1579888"></a>

## FFrameNumberTimeEvaluator::EvaluateTime

Source/Runtime/TimeManagement/Public/FrameNumberTimeEvaluator.h, строка 32 · prototype

```
TValueOrError<FFrameTime,FExpressionError> FFrameNumberTimeEvaluator::EvaluateTime(const TCHAR * InExpression,FFrameRate InFrameRate,bool & OutDirectlyParsed) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579692)

<a id="sym-1579889"></a>

## UGenlockedCustomTimeStep::WaitForSync

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 28 · prototype

```
bool UGenlockedCustomTimeStep::WaitForSync()
```

Явное объявление · строки 28–28

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1579890"></a>

## UGenlockedCustomTimeStep::UpdateAppTimes

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 31 · prototype

```
void UGenlockedCustomTimeStep::UpdateAppTimes(const double & TimeBeforeSync,const double & TimeAfterSync) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579693)

Комментарий исходника

```
Update FApp CurrentTime, IdleTime and DeltaTime
```

<a id="sym-1579891"></a>

## UGenlockedCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 35 · prototype

```
FFrameRate UGenlockedCustomTimeStep::GetFixedFrameRate() const
```

Явное объявление · строки 35–35

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1579892"></a>

## UGenlockedCustomTimeStep::GetSyncRate

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 38 · function

```
FFrameRate UGenlockedCustomTimeStep::GetSyncRate() const
```

Возвращает результат GetFixedFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает GetFixedFrameRate()
```

<a id="sym-1579893"></a>

## UGenlockedCustomTimeStep::GetLastSyncCountDelta

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 41 · prototype

```
uint32 UGenlockedCustomTimeStep::GetLastSyncCountDelta() const
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1579894"></a>

## UGenlockedCustomTimeStep::IsLastSyncDataValid

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 44 · prototype

```
bool UGenlockedCustomTimeStep::IsLastSyncDataValid() const
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1579895"></a>

## UGenlockedCustomTimeStep::GetExpectedSyncCountDelta

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 47 · prototype

```
uint32 UGenlockedCustomTimeStep::GetExpectedSyncCountDelta() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579694)

Комментарий исходника

```
Returns how many sync counts are expected between ticks
```

<a id="sym-1579896"></a>

## UGenlockedCustomTimeStep::SupportsFormatAutoDetection

Source/Runtime/TimeManagement/Public/GenlockedCustomTimeStep.h, строка 50 · function

```
bool UGenlockedCustomTimeStep::SupportsFormatAutoDetection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1579897"></a>

## UGenlockedFixedRateCustomTimeStep::Initialize

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 39 · prototype

```
bool UGenlockedFixedRateCustomTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579696)

Комментарий исходника

```
~ UFixedFrameRateCustomTimeStep interface
```

<a id="sym-1579898"></a>

## UGenlockedFixedRateCustomTimeStep::Shutdown

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 40 · prototype

```
void UGenlockedFixedRateCustomTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579697)

<a id="sym-1579899"></a>

## UGenlockedFixedRateCustomTimeStep::UpdateTimeStep

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 41 · prototype

```
bool UGenlockedFixedRateCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579698)

<a id="sym-1579900"></a>

## UGenlockedFixedRateCustomTimeStep::GetSynchronizationState

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 42 · prototype

```
ECustomTimeStepSynchronizationState UGenlockedFixedRateCustomTimeStep::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579699)

<a id="sym-1579901"></a>

## UGenlockedFixedRateCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 43 · prototype

```
FFrameRate UGenlockedFixedRateCustomTimeStep::GetFixedFrameRate() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579700)

<a id="sym-1579902"></a>

## UGenlockedFixedRateCustomTimeStep::GetLastSyncCountDelta

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 46 · prototype

```
uint32 UGenlockedFixedRateCustomTimeStep::GetLastSyncCountDelta() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579701)

Комментарий исходника

```
~ UGenlockedCustomTimeStep interface
```

<a id="sym-1579903"></a>

## UGenlockedFixedRateCustomTimeStep::IsLastSyncDataValid

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 47 · prototype

```
bool UGenlockedFixedRateCustomTimeStep::IsLastSyncDataValid() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579702)

<a id="sym-1579904"></a>

## UGenlockedFixedRateCustomTimeStep::WaitForSync

Source/Runtime/TimeManagement/Public/GenlockedFixedRateCustomTimeStep.h, строка 48 · prototype

```
bool UGenlockedFixedRateCustomTimeStep::WaitForSync()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579703)

<a id="sym-1579905"></a>

## UGenlockedTimecodeProvider::FetchAndUpdate

Source/Runtime/TimeManagement/Public/GenlockedTimecodeProvider.h, строка 26 · prototype

```
void UGenlockedTimecodeProvider::FetchAndUpdate()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579707)

Комментарий исходника

```
~ Begin UTimecodeProvider interface
```

<a id="sym-1579906"></a>

## UGenlockedTimecodeProvider::GetQualifiedFrameTime

Source/Runtime/TimeManagement/Public/GenlockedTimecodeProvider.h, строка 27 · prototype

```
FQualifiedFrameTime UGenlockedTimecodeProvider::GetQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579708)

<a id="sym-1579907"></a>

## UGenlockedTimecodeProvider::CorrectFromGenlock

Source/Runtime/TimeManagement/Public/GenlockedTimecodeProvider.h, строка 33 · prototype

```
FQualifiedFrameTime UGenlockedTimecodeProvider::CorrectFromGenlock(FQualifiedFrameTime & InFrameTime,const UGenlockedCustomTimeStep * Genlock)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579706)

Комментарий исходника

```
Corrects given timecode with Genlock provider
```

<a id="sym-1579908"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/TimeManagement/Public/ITimeManagementModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTimeManagement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1579909"></a>

## ITimeManagementModule::Get

Source/Runtime/TimeManagement/Public/ITimeManagementModule.h, строка 24 · function

```
ITimeManagementModule & ITimeManagementModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<ITimeManagementModule>(TIMEMANAGEMENT_MODULE_NAME)
```

<a id="sym-1579910"></a>

## ITimeManagementModule::IsAvailable

Source/Runtime/TimeManagement/Public/ITimeManagementModule.h, строка 33 · function

```
bool ITimeManagementModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(TIMEMANAGEMENT_MODULE_NAME)
```

<a id="sym-1579911"></a>

## ITimeManagementModule::GetTimedDataInputCollection

Source/Runtime/TimeManagement/Public/ITimeManagementModule.h, строка 39 · prototype

```
FTimedDataInputCollection & ITimeManagementModule::GetTimedDataInputCollection()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579912"></a>

## ITimeManagementModule::GetAllCommonFrameRates

Source/Runtime/TimeManagement/Public/ITimeManagementModule.h, строка 42 · prototype

```
TArrayView<const struct FCommonFrameRateInfo> ITimeManagementModule::GetAllCommonFrameRates()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579913"></a>

## ITimeManagementModule::CreateFrameRatePicker

Source/Runtime/TimeManagement/Public/ITimeManagementModule.h, строка 45 · prototype

```
TSharedRef<SFrameRatePicker> ITimeManagementModule::CreateFrameRatePicker(SFrameRatePicker::FArguments Arguments)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579914"></a>

## FTimedDataChannelSampleTime::FTimedDataChannelSampleTime

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 52 · prototype

```
FTimedDataChannelSampleTime::FTimedDataChannelSampleTime()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1579915"></a>

## FTimedDataChannelSampleTime::FTimedDataChannelSampleTime

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 53 · function

```
FTimedDataChannelSampleTime::FTimedDataChannelSampleTime(double InPlatformSeconds,const FQualifiedFrameTime & InTimecode)
```

AST · строки 53–55

```
54 Инициализирует — : PlatformSecond(InPlatformSeconds), Timecode(InTimecode)
55 Пустое тело функции.
```

<a id="sym-1579916"></a>

## FTimedDataChannelSampleTime::AsSeconds

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 61 · function

```
double FTimedDataChannelSampleTime::AsSeconds(ETimedDataInputEvaluationType EvaluationType) const
```

AST · строки 61–61

```
61 Возвращает EvaluationType == ETimedDataInputEvaluationType::Timecode ? Timecode.AsSeconds() : PlatformSecond
```

<a id="sym-1579917"></a>

## ITimedDataInput::ConvertSecondOffsetInFrameOffset

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 92 · prototype

```
double ITimedDataInput::ConvertSecondOffsetInFrameOffset(double Seconds,FFrameRate Rate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579709)

<a id="sym-1579918"></a>

## ITimedDataInput::ConvertFrameOffsetInSecondOffset

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 93 · prototype

```
double ITimedDataInput::ConvertFrameOffsetInSecondOffset(double Frames,FFrameRate Rate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579710)

<a id="sym-1579919"></a>

## ITimedDataInput::~ITimedDataInput

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 96 · prototype

```
ITimedDataInput::~ITimedDataInput()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1579920"></a>

## ITimedDataInput::GetDisplayName

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 99 · prototype

```
FText ITimedDataInput::GetDisplayName() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579921"></a>

## ITimedDataInput::GetChannels

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 102 · prototype

```
TArray<ITimedDataInputChannel * > ITimedDataInput::GetChannels() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579922"></a>

## ITimedDataInput::GetEvaluationType

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 105 · prototype

```
ETimedDataInputEvaluationType ITimedDataInput::GetEvaluationType() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579923"></a>

## ITimedDataInput::SetEvaluationType

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 108 · prototype

```
void ITimedDataInput::SetEvaluationType(ETimedDataInputEvaluationType Evaluation)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579924"></a>

## ITimedDataInput::GetEvaluationOffsetInSeconds

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 111 · prototype

```
double ITimedDataInput::GetEvaluationOffsetInSeconds() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579925"></a>

## ITimedDataInput::SetEvaluationOffsetInSeconds

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 114 · prototype

```
void ITimedDataInput::SetEvaluationOffsetInSeconds(double Offset)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579926"></a>

## ITimedDataInput::GetFrameRate

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 117 · prototype

```
FFrameRate ITimedDataInput::GetFrameRate() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579927"></a>

## ITimedDataInput::IsDataBufferSizeControlledByInput

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 120 · prototype

```
bool ITimedDataInput::IsDataBufferSizeControlledByInput() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579928"></a>

## ITimedDataInput::GetDataBufferSize

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 123 · function

```
int32 ITimedDataInput::GetDataBufferSize() const
```

AST · строки 123–123

```
123 Возвращает 0
```

<a id="sym-1579929"></a>

## ITimedDataInput::SetDataBufferSize

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 126 · function

```
void ITimedDataInput::SetDataBufferSize(int32 BufferSize)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1579930"></a>

## ITimedDataInput::AddChannel

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 129 · prototype

```
void ITimedDataInput::AddChannel(ITimedDataInputChannel * Channel)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579931"></a>

## ITimedDataInput::RemoveChannel

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 132 · prototype

```
void ITimedDataInput::RemoveChannel(ITimedDataInputChannel * Channel)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579932"></a>

## ITimedDataInput::SupportsSubFrames

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 135 · function

```
bool ITimedDataInput::SupportsSubFrames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–138

```
137 Возвращает true
```

<a id="sym-1579933"></a>

## ITimedDataInput::ConvertSecondOffsetInFrameOffset

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 141 · prototype

```
double ITimedDataInput::ConvertSecondOffsetInFrameOffset(double Seconds) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579711)

Комментарий исходника

```
Convert second offset to frame offset using this input's framerate.
```

<a id="sym-1579934"></a>

## ITimedDataInput::ConvertFrameOffsetInSecondOffset

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 144 · prototype

```
double ITimedDataInput::ConvertFrameOffsetInSecondOffset(double Frames) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579712)

Комментарий исходника

```
Convert frame offset to second offset using this input's framerate.
```

<a id="sym-1579935"></a>

## ITimedDataInput::GetSettingsObject

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 147 · function

```
UObject * ITimedDataInput::GetSettingsObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 147–150

```
149 Возвращает nullptr
```

<a id="sym-1579936"></a>

## ITimedDataInput::GetDisplayIcon

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 154 · prototype

```
const FSlateBrush * ITimedDataInput::GetDisplayIcon() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579937"></a>

## ITimedDataInputChannel::GetDisplayName

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 166 · prototype

```
FText ITimedDataInputChannel::GetDisplayName() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579938"></a>

## ITimedDataInputChannel::GetState

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 169 · prototype

```
ETimedDataInputState ITimedDataInputChannel::GetState() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579939"></a>

## ITimedDataInputChannel::GetOldestDataTime

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 172 · prototype

```
FTimedDataChannelSampleTime ITimedDataInputChannel::GetOldestDataTime() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579940"></a>

## ITimedDataInputChannel::GetNewestDataTime

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 175 · prototype

```
FTimedDataChannelSampleTime ITimedDataInputChannel::GetNewestDataTime() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579941"></a>

## ITimedDataInputChannel::GetDataTimes

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 178 · prototype

```
TArray<FTimedDataChannelSampleTime> ITimedDataInputChannel::GetDataTimes() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579942"></a>

## ITimedDataInputChannel::GetNumberOfSamples

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 181 · prototype

```
int32 ITimedDataInputChannel::GetNumberOfSamples() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579943"></a>

## ITimedDataInputChannel::GetDataBufferSize

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 184 · function

```
int32 ITimedDataInputChannel::GetDataBufferSize() const
```

AST · строки 184–184

```
184 Возвращает 0
```

<a id="sym-1579944"></a>

## ITimedDataInputChannel::SetDataBufferSize

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 187 · function

```
void ITimedDataInputChannel::SetDataBufferSize(int32 BufferSize)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1579945"></a>

## ITimedDataInputChannel::IsBufferStatsEnabled

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 190 · prototype

```
bool ITimedDataInputChannel::IsBufferStatsEnabled() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579946"></a>

## ITimedDataInputChannel::SetBufferStatsEnabled

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 193 · prototype

```
void ITimedDataInputChannel::SetBufferStatsEnabled(bool bEnable)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579947"></a>

## ITimedDataInputChannel::GetBufferUnderflowStat

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 196 · prototype

```
int32 ITimedDataInputChannel::GetBufferUnderflowStat() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579948"></a>

## ITimedDataInputChannel::GetBufferOverflowStat

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 199 · prototype

```
int32 ITimedDataInputChannel::GetBufferOverflowStat() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579949"></a>

## ITimedDataInputChannel::GetFrameDroppedStat

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 202 · prototype

```
int32 ITimedDataInputChannel::GetFrameDroppedStat() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579950"></a>

## ITimedDataInputChannel::GetLastEvaluationData

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 205 · prototype

```
void ITimedDataInputChannel::GetLastEvaluationData(FTimedDataInputEvaluationData & OutEvaluationData) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579951"></a>

## ITimedDataInputChannel::ResetBufferStats

Source/Runtime/TimeManagement/Public/ITimedDataInput.h, строка 208 · prototype

```
void ITimedDataInputChannel::ResetBufferStats()
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1579952"></a>

## UE::TimeManagement::FCachedLinearRegressionSums::FCachedLinearRegressionSums

Source/Runtime/TimeManagement/Public/Misc/CachedLinearRegressionSums.h, строка 24 · function

```
UE::TimeManagement::FCachedLinearRegressionSums::FCachedLinearRegressionSums(SIZE_T InNumSamples)
```

AST · строки 24–24

```
24 Инициализирует — : Samples(InNumSamples)
24 Пустое тело функции.
```

<a id="sym-1579953"></a>

## UE::TimeManagement::FCachedLinearRegressionSums::IsEmpty

Source/Runtime/TimeManagement/Public/Misc/CachedLinearRegressionSums.h, строка 27 · function

```
bool UE::TimeManagement::FCachedLinearRegressionSums::IsEmpty() const
```

Возвращает результат Samples.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Samples.IsEmpty()
```

<a id="sym-1579954"></a>

## UE::TimeManagement::AddSampleAndUpdateSums

Source/Runtime/TimeManagement/Public/Misc/CachedLinearRegressionSums.h, строка 34 · prototype

```
void UE::TimeManagement::AddSampleAndUpdateSums(const FVector2d & InSample,TModuloCircularBuffer<FVector2d> & InSamples,FLinearRegressionArgs & InCachedArguments)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579713)

Комментарий исходника

```
Adds a sample and updates the associated sums.
```

<a id="sym-1579955"></a>

## UE::TimeManagement::AddSampleAndUpdateSums

Source/Runtime/TimeManagement/Public/Misc/CachedLinearRegressionSums.h, строка 36 · function

```
void UE::TimeManagement::AddSampleAndUpdateSums(const FVector2d & InSample,FCachedLinearRegressionSums & InCachedSums)
```

Передаёт управление AddSampleAndUpdateSums с аргументами InSample, InCachedSums.Samples, InCachedSums.CachedSums. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает AddSampleAndUpdateSums(InSample, InCachedSums.Samples, InCachedSums.CachedSums)
```

<a id="sym-1579956"></a>

## UE::TimeManagement::FLinearFunction::Evaluate

Source/Runtime/TimeManagement/Public/Misc/LinearFunction.h, строка 16 · function

```
double UE::TimeManagement::FLinearFunction::Evaluate(double X) const
```

AST · строки 16–19

```
18 Возвращает X * Slope + Offset
```

<a id="sym-1579957"></a>

## UE::TimeManagement::ComputeLinearRegressionInputArgs

Source/Runtime/TimeManagement/Public/Misc/LinearRegression.h, строка 30 · prototype

```
FLinearRegressionArgs UE::TimeManagement::ComputeLinearRegressionInputArgs(const TConstArrayView<FVector2d> & InBuffer)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579715)

Комментарий исходника

```
@return The arguments required to compute linear regression based off of InBuffer.
FVector2d::X is the independent variable, and FVector2d::Y the associated dependent variable value for the X.
```

<a id="sym-1579958"></a>

## UE::TimeManagement::ComputeLinearRegressionSlopeAndOffset

Source/Runtime/TimeManagement/Public/Misc/LinearRegression.h, строка 40 · prototype

```
bool UE::TimeManagement::ComputeLinearRegressionSlopeAndOffset(const FLinearRegressionArgs & InArgs,double & OutSlope,double & OutOffset)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579714)

Комментарий исходника

```
Computes the coefficients for a linear function by using linear regression.
@param InArgs The arguments required to compute linear regression
@param OutSlope The slope for the linear regression. The a in "f(x) = a*x + b".
@param OutOffset The offset for the linear regression. The b in "f(x) = a*x + b".
@return True if the function was defined. False if the linear regression function was not defined, i.e. was no correlation.
@note Sets OutSlope and OutOffset to 0 when the function is not defined.
```

<a id="sym-1579959"></a>

## UE::TimeManagement::ComputeLinearRegressionSlopeAndOffset

Source/Runtime/TimeManagement/Public/Misc/LinearRegression.h, строка 46 · function

```
bool UE::TimeManagement::ComputeLinearRegressionSlopeAndOffset(const FLinearRegressionArgs & InArgs,FLinearFunction & OutFunction)
```

Возвращает результат ComputeLinearRegressionSlopeAndOffset с аргументами InArgs, OutFunction.Slope, OutFunction.Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ComputeLinearRegressionSlopeAndOffset(InArgs, OutFunction.Slope, OutFunction.Offset)
```

<a id="sym-1579960"></a>

## UE::TimeManagement::TModuloCircularBuffer::TModuloCircularBuffer

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 21 · function

```
UE::TimeManagement::TModuloCircularBuffer::TModuloCircularBuffer(SIZE_T InNumSamples)
```

Передаёт управление Data.SetNumUninitialized с аргументами InNumSamples. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Data.SetNumUninitialized(InNumSamples)
```

<a id="sym-1579961"></a>

## UE::TimeManagement::TModuloCircularBuffer::Add

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 24 · function

```
void UE::TimeManagement::TModuloCircularBuffer::Add(const T & InItem)
```

AST · строки 24–29

```
26 Записывает в Data[NextIndexToInsert] значение InItem
27 Обновляет bIsBufferFull операцией |= с NextIndexToInsert == Data.Num() - 1
28 Записывает в NextIndexToInsert значение (NextIndexToInsert + 1) % Data.Num()
```

<a id="sym-1579962"></a>

## UE::TimeManagement::TModuloCircularBuffer::GetNextReplacedItem

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 32 · function

```
const T * UE::TimeManagement::TModuloCircularBuffer::GetNextReplacedItem() const
```

AST · строки 32–35

```
34 Возвращает bIsBufferFull ? &Data[NextIndexToInsert] : nullptr
```

<a id="sym-1579963"></a>

## UE::TimeManagement::TModuloCircularBuffer::Capacity

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 38 · function

```
SIZE_T UE::TimeManagement::TModuloCircularBuffer::Capacity() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Data.Num()
```

<a id="sym-1579964"></a>

## UE::TimeManagement::TModuloCircularBuffer::Num

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 44 · function

```
SIZE_T UE::TimeManagement::TModuloCircularBuffer::Num() const
```

AST · строки 44–47

```
46 Возвращает bIsBufferFull ? Capacity() : NextIndexToInsert
```

<a id="sym-1579965"></a>

## UE::TimeManagement::TModuloCircularBuffer::IsEmpty

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 49 · function

```
bool UE::TimeManagement::TModuloCircularBuffer::IsEmpty() const
```

AST · строки 49–52

```
51 Возвращает !bIsBufferFull && NextIndexToInsert == 0
```

<a id="sym-1579966"></a>

## UE::TimeManagement::TModuloCircularBuffer::IsFull

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 55 · function

```
bool UE::TimeManagement::TModuloCircularBuffer::IsFull() const
```

AST · строки 55–58

```
57 Возвращает bIsBufferFull
```

<a id="sym-1579967"></a>

## UE::TimeManagement::TModuloCircularBuffer::AsUnorderedView

Source/Runtime/TimeManagement/Public/Misc/ModuloCircularBuffer.h, строка 61 · function

```
TConstArrayView<T> UE::TimeManagement::TModuloCircularBuffer::AsUnorderedView() const
```

AST · строки 61–64

```
63 Возвращает bIsBufferFull ? TConstArrayView<T>(Data.GetData(), Data.Num()) : TConstArrayView<T>(Data.GetData(), NextIndexToInsert)
```

<a id="sym-1579968"></a>

## UMusicalTimeFunctionLibrary::IsValid

Source/Runtime/TimeManagement/Public/MusicalTimeFunctionLibrary.h, строка 27 · prototype

```
bool UMusicalTimeFunctionLibrary::IsValid(const FMusicalTime & InMusicalTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579716)

<a id="sym-1579969"></a>

## UMusicalTimeFunctionLibrary::FractionalBeatsInBar

Source/Runtime/TimeManagement/Public/MusicalTimeFunctionLibrary.h, строка 30 · prototype

```
float UMusicalTimeFunctionLibrary::FractionalBeatsInBar(const FMusicalTime & InMusicalTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579717)

<a id="sym-1579970"></a>

## UMusicalTimeFunctionLibrary::FractionalBars

Source/Runtime/TimeManagement/Public/MusicalTimeFunctionLibrary.h, строка 33 · prototype

```
float UMusicalTimeFunctionLibrary::FractionalBars(const FMusicalTime & InMusicalTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579718)

<a id="sym-1579971"></a>

## UMusicalTimeFunctionLibrary::BarAndBeat

Source/Runtime/TimeManagement/Public/MusicalTimeFunctionLibrary.h, строка 36 · prototype

```
void UMusicalTimeFunctionLibrary::BarAndBeat(const FMusicalTime & InMusicalTime,int & Bar,float & Beat)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579719)

<a id="sym-1579972"></a>

## UTimeManagementBlueprintLibrary::Conv_FrameRateToSeconds

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 36 · prototype

```
float UTimeManagementBlueprintLibrary::Conv_FrameRateToSeconds(const FFrameRate & InFrameRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579768)

Комментарий исходника

```
Converts an FrameRate to a float ie: 1/30 returns 0.0333333
```

<a id="sym-1579973"></a>

## UTimeManagementBlueprintLibrary::Conv_FrameRateToInterval

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 40 · prototype

```
float UTimeManagementBlueprintLibrary::Conv_FrameRateToInterval(const FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579769)

Комментарий исходника

```
Converts a FrameRate to an interval float representing the frame time in seconds ie: 1/30 returns 0.0333333
```

<a id="sym-1579974"></a>

## UTimeManagementBlueprintLibrary::Conv_QualifiedFrameTimeToSeconds

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 44 · prototype

```
float UTimeManagementBlueprintLibrary::Conv_QualifiedFrameTimeToSeconds(const FQualifiedFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579770)

Комментарий исходника

```
Converts an QualifiedFrameTime to seconds.
```

<a id="sym-1579975"></a>

## UTimeManagementBlueprintLibrary::Multiply_SecondsFrameRate

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 48 · prototype

```
FFrameTime UTimeManagementBlueprintLibrary::Multiply_SecondsFrameRate(float TimeInSeconds,const FFrameRate & FrameRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579771)

Комментарий исходника

```
Multiplies a value in seconds against a FrameRate to get a new FrameTime.
```

<a id="sym-1579976"></a>

## UTimeManagementBlueprintLibrary::Conv_TimecodeToString

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 52 · prototype

```
FString UTimeManagementBlueprintLibrary::Conv_TimecodeToString(const FTimecode & InTimecode,bool bForceSignDisplay=false)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579772)

Комментарий исходника

```
Converts an Timecode to a string (hh:mm:ss:ff). If bForceSignDisplay then the number sign will always be prepended instead of just when expressing a negative time.
```

<a id="sym-1579977"></a>

## UTimeManagementBlueprintLibrary::IsValid_Framerate

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 56 · prototype

```
bool UTimeManagementBlueprintLibrary::IsValid_Framerate(const FFrameRate & InFrameRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579777)

Комментарий исходника

```
Verifies that this is a valid framerate with a non-zero denominator.
```

<a id="sym-1579978"></a>

## UTimeManagementBlueprintLibrary::IsValid_MultipleOf

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 60 · prototype

```
bool UTimeManagementBlueprintLibrary::IsValid_MultipleOf(const FFrameRate & InFrameRate,const FFrameRate & OtherFramerate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579778)

Комментарий исходника

```
Checks if this framerate is an even multiple of another framerate, ie: 60 is a multiple of 30, but 59.94 is not.
```

<a id="sym-1579979"></a>

## UTimeManagementBlueprintLibrary::TransformTime

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 64 · prototype

```
FFrameTime UTimeManagementBlueprintLibrary::TransformTime(const FFrameTime & SourceTime,const FFrameRate & SourceRate,const FFrameRate & DestinationRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579779)

Комментарий исходника

```
Converts the specified time from one framerate to another framerate. This is useful for converting between tick resolution and display rate.
```

<a id="sym-1579980"></a>

## UTimeManagementBlueprintLibrary::SnapFrameTimeToRate

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 68 · prototype

```
FFrameTime UTimeManagementBlueprintLibrary::SnapFrameTimeToRate(const FFrameTime & SourceTime,const FFrameRate & SourceRate,const FFrameRate & SnapToRate)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579780)

Комментарий исходника

```
Snaps the given SourceTime to the nearest frame in the specified Destination Framerate. Useful for determining the nearest frame for another resolution. Returns the frame time in the destination frame rate.
```

<a id="sym-1579981"></a>

## UTimeManagementBlueprintLibrary::Add_FrameNumberFrameNumber

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 72 · prototype

```
FFrameNumber UTimeManagementBlueprintLibrary::Add_FrameNumberFrameNumber(FFrameNumber A,FFrameNumber B)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579781)

Комментарий исходника

```
Addition (FrameNumber A + FrameNumber B)
```

<a id="sym-1579982"></a>

## UTimeManagementBlueprintLibrary::Subtract_FrameNumberFrameNumber

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 76 · prototype

```
FFrameNumber UTimeManagementBlueprintLibrary::Subtract_FrameNumberFrameNumber(FFrameNumber A,FFrameNumber B)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579782)

Комментарий исходника

```
Subtraction (FrameNumber A - FrameNumber B)
```

<a id="sym-1579983"></a>

## UTimeManagementBlueprintLibrary::Add_FrameNumberInteger

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 80 · prototype

```
FFrameNumber UTimeManagementBlueprintLibrary::Add_FrameNumberInteger(FFrameNumber A,int32 B)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579783)

Комментарий исходника

```
Addition (FrameNumber A + int B)
```

<a id="sym-1579984"></a>

## UTimeManagementBlueprintLibrary::Subtract_FrameNumberInteger

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 84 · prototype

```
FFrameNumber UTimeManagementBlueprintLibrary::Subtract_FrameNumberInteger(FFrameNumber A,int32 B)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579784)

Комментарий исходника

```
Subtraction (FrameNumber A - int B)
```

<a id="sym-1579985"></a>

## UTimeManagementBlueprintLibrary::Multiply_FrameNumberInteger

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 88 · prototype

```
FFrameNumber UTimeManagementBlueprintLibrary::Multiply_FrameNumberInteger(FFrameNumber A,int32 B)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579785)

Комментарий исходника

```
Multiply (FrameNumber A * B)
```

<a id="sym-1579986"></a>

## UTimeManagementBlueprintLibrary::Divide_FrameNumberInteger

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 92 · prototype

```
FFrameNumber UTimeManagementBlueprintLibrary::Divide_FrameNumberInteger(FFrameNumber A,int32 B)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579786)

Комментарий исходника

```
Divide (FrameNumber A / B)
```

<a id="sym-1579987"></a>

## UTimeManagementBlueprintLibrary::Conv_FrameNumberToInteger

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 96 · prototype

```
int32 UTimeManagementBlueprintLibrary::Conv_FrameNumberToInteger(const FFrameNumber & InFrameNumber)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579787)

Комментарий исходника

```
Converts a FrameNumber to an int32 for use in functions that take int32 frame counts for convenience.
```

<a id="sym-1579988"></a>

## UTimeManagementBlueprintLibrary::GetTimecode

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 100 · prototype

```
FTimecode UTimeManagementBlueprintLibrary::GetTimecode()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579773)

Комментарий исходника

```
Get the current timecode of the engine.
```

<a id="sym-1579989"></a>

## UTimeManagementBlueprintLibrary::GetTimecodeFrameRate

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 104 · prototype

```
FFrameRate UTimeManagementBlueprintLibrary::GetTimecodeFrameRate()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579774)

Комментарий исходника

```
Gets the current timecode frame rate.
```

<a id="sym-1579990"></a>

## UTimeManagementBlueprintLibrary::GetEngineCustomTimeStep

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 108 · prototype

```
UEngineCustomTimeStep * UTimeManagementBlueprintLibrary::GetEngineCustomTimeStep()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579775)

Комментарий исходника

```
Returns the active custom time step. Requires a UFixedFrameRateCustomTimeStep; returns null otherwise.
```

<a id="sym-1579991"></a>

## UTimeManagementBlueprintLibrary::GetCustomTimeStepFrameRate

Source/Runtime/TimeManagement/Public/TimeManagementBlueprintLibrary.h, строка 112 · prototype

```
FFrameRate UTimeManagementBlueprintLibrary::GetCustomTimeStepFrameRate()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579776)

Комментарий исходника

```
Returns the frame rate of the active custom time step. Requires a UFixedFrameRateCustomTimeStep; returns FFrameRate() otherwise.
```

<a id="sym-1579992"></a>

## UTimeSynchronizationSource::GetVisualWidget

Source/Runtime/TimeManagement/Public/TimeSynchronizationSource.h, строка 75 · prototype

```
TSharedRef<SWidget> UTimeSynchronizationSource::GetVisualWidget() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579793)

Комментарий исходника

```
Get Visual Widget of this source to display in UI
```

<a id="sym-1579993"></a>

## UTimeSynchronizationSource::IsFrameBetweenWithRolloverModulus

Source/Runtime/TimeManagement/Public/TimeSynchronizationSource.h, строка 121 · function

```
bool UTimeSynchronizationSource::IsFrameBetweenWithRolloverModulus(const FFrameTime & ToCheck,const FFrameTime & LowerBound,const FFrameTime & UpperBound,const FFrameTime & RolloverModulus)
```

AST · строки 121–131

```
123 Если (LowerBound <= UpperBound)
125   Возвращает LowerBound <= ToCheck && ToCheck <= UpperBound
127 Иначе
129   Возвращает (LowerBound <= ToCheck && ToCheck <= RolloverModulus) || (FFrameTime(0) <= ToCheck && ToCheck <= UpperBound)
```

<a id="sym-1579994"></a>

## UTimeSynchronizationSource::ConvertFrameTimeToTimecode

Source/Runtime/TimeManagement/Public/TimeSynchronizationSource.h, строка 134 · function

```
FTimecode UTimeSynchronizationSource::ConvertFrameTimeToTimecode(const FFrameTime & FrameTime,const FFrameRate & FrameRate)
```

AST · строки 134–137

```
136 Возвращает FTimecode::FromFrameNumber(FrameTime.GetFrame(), FrameRate)
```

<a id="sym-1579995"></a>

## UTimeSynchronizationSource::AddOffsetWithRolloverModulus

Source/Runtime/TimeManagement/Public/TimeSynchronizationSource.h, строка 147 · function

```
FFrameTime UTimeSynchronizationSource::AddOffsetWithRolloverModulus(const FFrameTime & FrameTime,const int32 Offset,const FFrameTime & RolloverModulus)
```

AST · строки 147–152

```
149 Объявляет — const FFrameTime WithOffset = FrameTime + Offset;
150 Объявляет — const int32 RolloverFrameValue = RolloverModulus.GetFrame().Value;
151 Возвращает FFrameTime((WithOffset.GetFrame().Value + RolloverFrameValue) % RolloverFrameValue, WithOffset.GetSubFrame())
```

<a id="sym-1579996"></a>

## UTimeSynchronizationSource::FindDistanceBetweenFramesWithRolloverModulus

Source/Runtime/TimeManagement/Public/TimeSynchronizationSource.h, строка 164 · function

```
int32 UTimeSynchronizationSource::FindDistanceBetweenFramesWithRolloverModulus(const FFrameTime & StartFrameTime,const FFrameTime & EndFrameTime,const TOptional<FFrameTime> & RolloverModulus,bool & bDidRollover)
```

AST · строки 164–198

```
166 Объявляет — int32 Offset = (EndFrameTime.GetFrame().Value - StartFrameTime.GetFrame().Value);
167 Записывает в bDidRollover значение false
169 Если (RolloverModulus.IsSet())
182   Объявляет — const int32 RolloverTimeValue = RolloverModulus->GetFrame().Value;
184   Если (FMath::Abs(Offset) > (RolloverTimeValue / 2))
192     Обновляет Offset операцией += с (Offset < 0) ? RolloverTimeValue : -RolloverTimeValue
193     Записывает в bDidRollover значение true
197 Возвращает Offset
```

<a id="sym-1579997"></a>

## UTimecodeCustomTimeStep::Initialize

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 24 · prototype

```
bool UTimecodeCustomTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579794)

Комментарий исходника

```
~ UFixedFrameRateCustomTimeStep interface
```

<a id="sym-1579998"></a>

## UTimecodeCustomTimeStep::Shutdown

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 25 · prototype

```
void UTimecodeCustomTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579795)

<a id="sym-1579999"></a>

## UTimecodeCustomTimeStep::UpdateTimeStep

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 26 · prototype

```
bool UTimecodeCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579796)

<a id="sym-1580000"></a>

## UTimecodeCustomTimeStep::GetSynchronizationState

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 27 · function

```
ECustomTimeStepSynchronizationState UTimecodeCustomTimeStep::GetSynchronizationState() const
```

AST · строки 27–27

```
27 Возвращает State
```

