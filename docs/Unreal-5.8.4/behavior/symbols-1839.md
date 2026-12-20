# Записи 1838001–1839000

[По модулям](README.md) · [Предыдущий том](symbols-1838.md) · [Следующий том](symbols-1840.md)

<a id="sym-1838001"></a>

## cgltf_validate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 829 · prototype

```
cgltf_result cgltf_validate(cgltf_data * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838030)

<a id="sym-1838002"></a>

## cgltf_free

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 831 · prototype

```
void cgltf_free(cgltf_data * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838033)

<a id="sym-1838003"></a>

## cgltf_node_transform_local

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 833 · prototype

```
void cgltf_node_transform_local(const cgltf_node * node,cgltf_float * out_matrix)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838034)

<a id="sym-1838004"></a>

## cgltf_node_transform_world

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 834 · prototype

```
void cgltf_node_transform_world(const cgltf_node * node,cgltf_float * out_matrix)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838035)

<a id="sym-1838005"></a>

## cgltf_accessor_read_float

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 836 · prototype

```
cgltf_bool cgltf_accessor_read_float(const cgltf_accessor * accessor,cgltf_size index,cgltf_float * out,cgltf_size element_size)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838042)

<a id="sym-1838006"></a>

## cgltf_accessor_read_uint

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 837 · prototype

```
cgltf_bool cgltf_accessor_read_uint(const cgltf_accessor * accessor,cgltf_size index,cgltf_uint * out,cgltf_size element_size)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838046)

<a id="sym-1838007"></a>

## cgltf_accessor_read_index

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 838 · prototype

```
cgltf_size cgltf_accessor_read_index(const cgltf_accessor * accessor,cgltf_size index)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838047)

<a id="sym-1838008"></a>

## cgltf_num_components

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 840 · prototype

```
cgltf_size cgltf_num_components(cgltf_type type)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838117)

<a id="sym-1838009"></a>

## cgltf_accessor_unpack_floats

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 842 · prototype

```
cgltf_size cgltf_accessor_unpack_floats(const cgltf_accessor * accessor,cgltf_float * out,cgltf_size float_count)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838043)

<a id="sym-1838010"></a>

## cgltf_copy_extras_json

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 844 · prototype

```
cgltf_result cgltf_copy_extras_json(const cgltf_data * data,const cgltf_extras * extras,char * dest,cgltf_size * dest_size)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838031)

<a id="sym-1838011"></a>

## jsmn_init

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 920 · prototype

```
void jsmn_init(jsmn_parser * parser)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838129)

<a id="sym-1838012"></a>

## jsmn_parse

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 921 · prototype

```
int jsmn_parse(jsmn_parser * parser,const char * js,size_t len,jsmntok_t * tokens,size_t num_tokens)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838128)

<a id="sym-1838013"></a>

## cgltf_default_alloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 953 · function

```
void * cgltf_default_alloc(void * user,cgltf_size size)
```

AST · строки 953–957

```
955 Операция — (void)user
956 Возвращает CGLTF_MALLOC(size)
```

<a id="sym-1838014"></a>

## cgltf_default_free

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 959 · function

```
void cgltf_default_free(void * user,void * ptr)
```

AST · строки 959–963

```
961 Операция — (void)user
962 Вызывает CGLTF_FREE(ptr)
```

<a id="sym-1838015"></a>

## cgltf_calloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 965 · function

```
void * cgltf_calloc(cgltf_options * options,size_t element_size,cgltf_size count)
```

AST · строки 965–978

```
967 Если (SIZE_MAX / element_size < count)
969   Возвращает NULL
971 Объявляет — void* result = options->memory.alloc_func(options->memory.user_data, element_size * count);
972 Если (!result)
974   Возвращает NULL
976 Вызывает memset(result, 0, element_size * count)
977 Возвращает result
```

<a id="sym-1838016"></a>

## cgltf_default_file_read

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 980 · function

```
cgltf_result cgltf_default_file_read(const struct cgltf_memory_options * memory_options,const struct cgltf_file_options * file_options,const char * path,cgltf_size * size,void ** data)
```

AST · строки 980–1041

```
982 Операция — (void)file_options
983 Объявляет — void* (*memory_alloc)(void*, cgltf_size) = memory_options->alloc_func ? memory_options->alloc_func : &cgltf_default_alloc;
984 Объявляет — void (*memory_free)(void*, void*) = memory_options->free_func ? memory_options->free_func : &cgltf_default_free;
986 Объявляет — FILE* file = fopen(path, "rb");
987 Если (!file)
989   Возвращает cgltf_result_file_not_found
992 Объявляет — cgltf_size file_size = size ? *size : 0;
994 Если (file_size == 0)
996   Вызывает fseek(file, 0, SEEK_END)
998   Ветка препроцессора — #ifdef _WIN32
999     Объявляет — __int64 length = _ftelli64(file);
1000     Ветка препроцессора — #else
1001       Объявляет — long length = ftell(file);
1004   Если (length < 0)
1006     Вызывает fclose(file)
1007     Возвращает cgltf_result_io_error
1010   Вызывает fseek(file, 0, SEEK_SET)
1011   Записывает в file_size значение (cgltf_size)length
1014 Объявляет — char* file_data = (char*)memory_alloc(memory_options->user_data, file_size);
1015 Если (!file_data)
1017   Вызывает fclose(file)
1018   Возвращает cgltf_result_out_of_memory
1021 Объявляет — cgltf_size read_size = fread(file_data, 1, file_size, file);
1023 Вызывает fclose(file)
1025 Если (read_size != file_size)
1027   Вызывает memory_free(memory_options->user_data, file_data)
1028   Возвращает cgltf_result_io_error
1031 Если (size)
1033   Записывает в *size значение file_size
1035 Если (data)
1037   Записывает в *data значение file_data
1040 Возвращает cgltf_result_success
```

<a id="sym-1838017"></a>

## cgltf_default_file_release

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1043 · function

```
void cgltf_default_file_release(const struct cgltf_memory_options * memory_options,const struct cgltf_file_options * file_options,void * data)
```

AST · строки 1043–1048

```
1045 Операция — (void)file_options
1046 Объявляет — void (*memfree)(void*, void*) = memory_options->free_func ? memory_options->free_func : &cgltf_default_free;
1047 Вызывает memfree(memory_options->user_data, data)
```

<a id="sym-1838018"></a>

## cgltf_parse_json

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1050 · prototype

```
cgltf_result cgltf_parse_json(cgltf_options * options,const uint8_t * json_chunk,cgltf_size size,cgltf_data ** out_data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838122)

<a id="sym-1838019"></a>

## cgltf_parse

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1052 · function

```
cgltf_result cgltf_parse(const cgltf_options * options,const void * data,cgltf_size size,cgltf_data ** out_data)
```

AST · строки 1052–1182

```
1054 Если (size < GlbHeaderSize)
1056   Возвращает cgltf_result_data_too_short
1059 Если (options == NULL)
1061   Возвращает cgltf_result_invalid_options
1064 Объявляет — cgltf_options fixed_options = *options;
1065 Если (fixed_options.memory.alloc_func == NULL)
1067   Записывает в fixed_options.memory.alloc_func значение &cgltf_default_alloc
1069 Если (fixed_options.memory.free_func == NULL)
1071   Записывает в fixed_options.memory.free_func значение &cgltf_default_free
1074 Объявляет — uint32_t tmp;
1076 Вызывает memcpy(&tmp, data, 4)
1077 Если (tmp != GlbMagic)
1079   Если (fixed_options.type == cgltf_file_type_invalid)
1081     Записывает в fixed_options.type значение cgltf_file_type_gltf
1083   Иначе
1083     Если (fixed_options.type == cgltf_file_type_glb)
1085       Возвращает cgltf_result_unknown_format
1089 Если (fixed_options.type == cgltf_file_type_gltf)
1091   Объявляет — cgltf_result json_result = cgltf_parse_json(&fixed_options, (const uint8_t*)data, size, out_data);
1092   Если (json_result != cgltf_result_success)
1094     Возвращает json_result
1097   Записывает в (*out_data)->file_type значение cgltf_file_type_gltf
1099   Возвращает cgltf_result_success
1102 Объявляет — const uint8_t* ptr = (const uint8_t*)data;
1104 Вызывает memcpy(&tmp, ptr + 4, 4)
1105 Объявляет — uint32_t version = tmp;
1106 Если (version != GlbVersion)
1108   Возвращает version < GlbVersion ? cgltf_result_legacy_gltf : cgltf_result_unknown_format
1112 Вызывает memcpy(&tmp, ptr + 8, 4)
1113 Если (tmp > size)
1115   Возвращает cgltf_result_data_too_short
1118 Объявляет — const uint8_t* json_chunk = ptr + GlbHeaderSize;
1120 Если (GlbHeaderSize + GlbChunkHeaderSize > size)
1122   Возвращает cgltf_result_data_too_short
1126 Объявляет — uint32_t json_length;
1127 Вызывает memcpy(&json_length, json_chunk, 4)
1128 Если (GlbHeaderSize + GlbChunkHeaderSize + json_length > size)
1130   Возвращает cgltf_result_data_too_short
1134 Вызывает memcpy(&tmp, json_chunk + 4, 4)
1135 Если (tmp != GlbMagicJsonChunk)
1137   Возвращает cgltf_result_unknown_format
1140 Обновляет json_chunk операцией += с GlbChunkHeaderSize
1142 Объявляет — const void* bin = 0;
1143 Объявляет — cgltf_size bin_size = 0;
1145 Если (GlbHeaderSize + GlbChunkHeaderSize + json_length + GlbChunkHeaderSize <= size)
1148   Объявляет — const uint8_t* bin_chunk = json_chunk + json_length;
1151   Объявляет — uint32_t bin_length;
1152   Вызывает memcpy(&bin_length, bin_chunk, 4)
1153   Если (GlbHeaderSize + GlbChunkHeaderSize + json_length + GlbChunkHeaderSize + bin_length > size)
1155     Возвращает cgltf_result_data_too_short
1159   Вызывает memcpy(&tmp, bin_chunk + 4, 4)
1160   Если (tmp != GlbMagicBinChunk)
1162     Возвращает cgltf_result_unknown_format
1165   Обновляет bin_chunk операцией += с GlbChunkHeaderSize
1167   Записывает в bin значение bin_chunk
1168   Записывает в bin_size значение bin_length
1171 Объявляет — cgltf_result json_result = cgltf_parse_json(&fixed_options, json_chunk, json_length, out_data);
1172 Если (json_result != cgltf_result_success)
1174   Возвращает json_result
1177 Записывает в (*out_data)->file_type значение cgltf_file_type_glb
1178 Записывает в (*out_data)->bin значение bin
1179 Записывает в (*out_data)->bin_size значение bin_size
1181 Возвращает cgltf_result_success
```

<a id="sym-1838020"></a>

## cgltf_parse_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1184 · function

```
cgltf_result cgltf_parse_file(const cgltf_options * options,const char * path,cgltf_data ** out_data)
```

AST · строки 1184–1213

```
1186 Если (options == NULL)
1188   Возвращает cgltf_result_invalid_options
1191 Объявляет — cgltf_result (*file_read)(const struct cgltf_memory_options*, const struct cgltf_file_options*, const char*, cgltf_size*, void**) = options->file.read ? options->file.read : &cgltf_default_file_read;
1192 Объявляет — void (*file_release)(const struct cgltf_memory_options*, const struct cgltf_file_options*, void* data) = options->file.release ? options->file.release : cgltf_default_file_release;
1194 Объявляет — void* file_data = NULL;
1195 Объявляет — cgltf_size file_size = 0;
1196 Объявляет — cgltf_result result = file_read(&options->memory, &options->file, path, &file_size, &file_data);
1197 Если (result != cgltf_result_success)
1199   Возвращает result
1202 Записывает в result значение cgltf_parse(options, file_data, file_size, out_data)
1204 Если (result != cgltf_result_success)
1206   Вызывает file_release(&options->memory, &options->file, file_data)
1207   Возвращает result
1210 Записывает в (*out_data)->file_data значение file_data
1212 Возвращает cgltf_result_success
```

<a id="sym-1838021"></a>

## cgltf_combine_paths

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1215 · function

```
void cgltf_combine_paths(char * path,const char * base,const char * uri)
```

AST · строки 1215–1232

```
1217 Объявляет — const char* s0 = strrchr(base, '/');
1218 Объявляет — const char* s1 = strrchr(base, '\\');
1219 Объявляет — const char* slash = s0 ? (s1 && s1 > s0 ? s1 : s0) : s1;
1221 Если (slash)
1223   Объявляет — size_t prefix = slash - base + 1;
1225   Вызывает strncpy(path, base, prefix)
1226   Вызывает strcpy(path + prefix, uri)
1228 Иначе
1230   Вызывает strcpy(path, uri)
```

<a id="sym-1838022"></a>

## cgltf_load_buffer_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1234 · function

```
cgltf_result cgltf_load_buffer_file(const cgltf_options * options,cgltf_size size,const char * uri,const char * gltf_path,void ** out_data)
```

AST · строки 1234–1259

```
1236 Объявляет — void* (*memory_alloc)(void*, cgltf_size) = options->memory.alloc_func ? options->memory.alloc_func : &cgltf_default_alloc;
1237 Объявляет — void (*memory_free)(void*, void*) = options->memory.free_func ? options->memory.free_func : &cgltf_default_free;
1238 Объявляет — cgltf_result (*file_read)(const struct cgltf_memory_options*, const struct cgltf_file_options*, const char*, cgltf_size*, void**) = options->file.read ? options->file.read : &cgltf_default_file_read;
1240 Объявляет — char* path = (char*)memory_alloc(options->memory.user_data, strlen(uri) + strlen(gltf_path) + 1);
1241 Если (!path)
1243   Возвращает cgltf_result_out_of_memory
1246 Вызывает cgltf_combine_paths(path, gltf_path, uri)
1249 Вызывает cgltf_decode_uri(path + strlen(path) - strlen(uri))
1251 Объявляет — void* file_data = NULL;
1252 Объявляет — cgltf_result result = file_read(&options->memory, &options->file, path, &size, &file_data);
1254 Вызывает memory_free(options->memory.user_data, path)
1256 Записывает в *out_data значение (result == cgltf_result_success) ? file_data : NULL
1258 Возвращает result
```

<a id="sym-1838023"></a>

## cgltf_load_buffer_base64

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1261 · function

```
cgltf_result cgltf_load_buffer_base64(const cgltf_options * options,cgltf_size size,const char * base64,void ** out_data)
```

AST · строки 1261–1306

```
1263 Объявляет — void* (*memory_alloc)(void*, cgltf_size) = options->memory.alloc_func ? options->memory.alloc_func : &cgltf_default_alloc;
1264 Объявляет — void (*memory_free)(void*, void*) = options->memory.free_func ? options->memory.free_func : &cgltf_default_free;
1266 Объявляет — unsigned char* data = (unsigned char*)memory_alloc(options->memory.user_data, size);
1267 Если (!data)
1269   Возвращает cgltf_result_out_of_memory
1272 Объявляет — unsigned int buffer = 0;
1273 Объявляет — unsigned int buffer_bits = 0;
1275 Цикл — for (cgltf_size i = 0; i < size; ++i)
1277   Цикл с условием — while (buffer_bits < 8)
1279     Объявляет — char ch = *base64++;
1281     Объявляет — int index = (unsigned)(ch - 'A') < 26 ? (ch - 'A') : (unsigned)(ch - 'a') < 26 ? (ch - 'a') + 26 : (unsigned)(ch - '0') < 10 ? (ch - '0') + 52 : ch == '+' ? 62 : ch == '/' ? 63 : -1;
1289     Если (index < 0)
1291       Вызывает memory_free(options->memory.user_data, data)
1292       Возвращает cgltf_result_io_error
1295     Записывает в buffer значение (buffer << 6) | index
1296     Обновляет buffer_bits операцией += с 6
1299   Записывает в data[i] значение (unsigned char)(buffer >> (buffer_bits - 8))
1300   Обновляет buffer_bits операцией -= с 8
1303 Записывает в *out_data значение data
1305 Возвращает cgltf_result_success
```

<a id="sym-1838024"></a>

## cgltf_unhex

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1308 · function

```
int cgltf_unhex(char ch)
```

AST · строки 1308–1315

```
1310 Возвращает (unsigned)(ch - '0') < 10 ? (ch - '0') : (unsigned)(ch - 'A') < 6 ? (ch - 'A') + 10 : (unsigned)(ch - 'a') < 6 ? (ch - 'a') + 10 : -1
```

<a id="sym-1838025"></a>

## cgltf_decode_string

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1317 · function

```
cgltf_size cgltf_decode_string(char * string)
```

AST · строки 1317–1386

```
1319 Объявляет — char* read = string + strcspn(string, "\\");
1320 Если (*read == 0)
1322   Возвращает read - string
1324 Объявляет — char* write = string;
1325 Объявляет — char* last = string;
1327 Цикл — for (;;)
1330   Объявляет — cgltf_size written = read - last;
1331   Вызывает memmove(write, last, written)
1332   Обновляет write операцией += с written
1334   Если (*read++ == 0)
1336     Выходит из ближайшего цикла или switch — break;
1340   Выбор ветви — switch (*read++)
1342     Ветка '\"'
1342       Записывает в *write++ значение '\"'
1342       Выходит из ближайшего цикла или switch — break;
1343     Ветка '/'
1343       Записывает в *write++ значение '/'
1343       Выходит из ближайшего цикла или switch — break;
1344     Ветка '\\'
1344       Записывает в *write++ значение '\\'
1344       Выходит из ближайшего цикла или switch — break;
1345     Ветка 'b'
1345       Записывает в *write++ значение '\b'
1345       Выходит из ближайшего цикла или switch — break;
1346     Ветка 'f'
1346       Записывает в *write++ значение '\f'
1346       Выходит из ближайшего цикла или switch — break;
1347     Ветка 'r'
1347       Записывает в *write++ значение '\r'
1347       Выходит из ближайшего цикла или switch — break;
1348     Ветка 'n'
1348       Записывает в *write++ значение '\n'
1348       Выходит из ближайшего цикла или switch — break;
1349     Ветка 't'
1349       Записывает в *write++ значение '\t'
1349       Выходит из ближайшего цикла или switch — break;
1350     Ветка 'u'
1353       Объявляет — int character = 0;
1354       Цикл — for (cgltf_size i = 0; i < 4; ++i)
1356         Записывает в character значение (character << 4) + cgltf_unhex(*read++)
1359       Если (character <= 0x7F)
1361         Записывает в *write++ значение character & 0xFF
1363       Иначе
1363         Если (character <= 0x7FF)
1365           Записывает в *write++ значение 0xC0 | ((character >> 6) & 0xFF)
1366           Записывает в *write++ значение 0x80 | (character & 0x3F)
1368         Иначе
1370           Записывает в *write++ значение 0xE0 | ((character >> 12) & 0xFF)
1371           Записывает в *write++ значение 0x80 | ((character >> 6) & 0x3F)
1372           Записывает в *write++ значение 0x80 | (character & 0x3F)
1374       Выходит из ближайшего цикла или switch — break;
1376     Ветка default
1377       Выходит из ближайшего цикла или switch — break;
1380   Записывает в last значение read
1381   Обновляет read операцией += с strcspn(read, "\\")
1384 Записывает в *write значение 0
1385 Возвращает write - string
```

<a id="sym-1838026"></a>

## cgltf_decode_uri

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1388 · function

```
cgltf_size cgltf_decode_uri(char * uri)
```

AST · строки 1388–1417

```
1390 Объявляет — char* write = uri;
1391 Объявляет — char* i = uri;
1393 Цикл с условием — while (*i)
1395   Если (*i == '%')
1397     Объявляет — int ch1 = cgltf_unhex(i[1]);
1399     Если (ch1 >= 0)
1401       Объявляет — int ch2 = cgltf_unhex(i[2]);
1403       Если (ch2 >= 0)
1405         Записывает в *write++ значение (char)(ch1 * 16 + ch2)
1406         Обновляет i операцией += с 3
1407         Переходит к следующей итерации — continue;
1412   Записывает в *write++ значение *i++
1415 Записывает в *write значение 0
1416 Возвращает write - uri
```

<a id="sym-1838027"></a>

## cgltf_load_buffers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1419 · function

```
cgltf_result cgltf_load_buffers(const cgltf_options * options,cgltf_data * data,const char * gltf_path)
```

AST · строки 1419–1487

```
1421 Если (options == NULL)
1423   Возвращает cgltf_result_invalid_options
1426 Если (data->buffers_count && data->buffers[0].data == NULL && data->buffers[0].uri == NULL && data->bin)
1428   Если (data->bin_size < data->buffers[0].size)
1430     Возвращает cgltf_result_data_too_short
1433   Записывает в data->buffers[0].data значение (void*)data->bin
1434   Записывает в data->buffers[0].data_free_method значение cgltf_data_free_method_none
1437 Цикл — for (cgltf_size i = 0; i < data->buffers_count; ++i)
1439   Если (data->buffers[i].data)
1441     Переходит к следующей итерации — continue;
1444   Объявляет — const char* uri = data->buffers[i].uri;
1446   Если (uri == NULL)
1448     Переходит к следующей итерации — continue;
1451   Если (strncmp(uri, "data:", 5) == 0)
1453     Объявляет — const char* comma = strchr(uri, ',');
1455     Если (comma && comma - uri >= 7 && strncmp(comma - 7, ";base64", 7) == 0)
1457       Объявляет — cgltf_result res = cgltf_load_buffer_base64(options, data->buffers[i].size, comma + 1, &data->buffers[i].data);
1458       Записывает в data->buffers[i].data_free_method значение cgltf_data_free_method_memory_free
1460       Если (res != cgltf_result_success)
1462         Возвращает res
1465     Иначе
1467       Возвращает cgltf_result_unknown_format
1470   Иначе
1470     Если (strstr(uri, "://") == NULL && gltf_path)
1472       Объявляет — cgltf_result res = cgltf_load_buffer_file(options, data->buffers[i].size, uri, gltf_path, &data->buffers[i].data);
1473       Записывает в data->buffers[i].data_free_method значение cgltf_data_free_method_file_release
1475       Если (res != cgltf_result_success)
1477         Возвращает res
1480     Иначе
1482       Возвращает cgltf_result_unknown_format
1486 Возвращает cgltf_result_success
```

<a id="sym-1838028"></a>

## cgltf_calc_size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1489 · prototype

```
cgltf_size cgltf_calc_size(cgltf_type type,cgltf_component_type component_type)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838119)

<a id="sym-1838029"></a>

## cgltf_calc_index_bound

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1491 · function

```
cgltf_size cgltf_calc_index_bound(cgltf_buffer_view * buffer_view,cgltf_size offset,cgltf_component_type component_type,cgltf_size count)
```

AST · строки 1491–1527

```
1493 Объявляет — char* data = (char*)buffer_view->buffer->data + offset + buffer_view->offset;
1494 Объявляет — cgltf_size bound = 0;
1496 Выбор ветви — switch (component_type)
1498   Ветка cgltf_component_type_r_8u
1499     Цикл — for (size_t i = 0; i < count; ++i)
1501       Объявляет — cgltf_size v = ((unsigned char*)data)[i];
1502       Записывает в bound значение bound > v ? bound : v
1504     Выходит из ближайшего цикла или switch — break;
1506   Ветка cgltf_component_type_r_16u
1507     Цикл — for (size_t i = 0; i < count; ++i)
1509       Объявляет — cgltf_size v = ((unsigned short*)data)[i];
1510       Записывает в bound значение bound > v ? bound : v
1512     Выходит из ближайшего цикла или switch — break;
1514   Ветка cgltf_component_type_r_32u
1515     Цикл — for (size_t i = 0; i < count; ++i)
1517       Объявляет — cgltf_size v = ((unsigned int*)data)[i];
1518       Записывает в bound значение bound > v ? bound : v
1520     Выходит из ближайшего цикла или switch — break;
1522   Ветка default
1523     Операция — ;
1526 Возвращает bound
```

<a id="sym-1838030"></a>

## cgltf_validate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1535 · function

```
cgltf_result cgltf_validate(cgltf_data * data)
```

AST · строки 1535–1718

```
1537 Цикл — for (cgltf_size i = 0; i < data->accessors_count; ++i)
1539   Объявляет — cgltf_accessor* accessor = &data->accessors[i];
1541   Объявляет — cgltf_size element_size = cgltf_calc_size(accessor->type, accessor->component_type);
1543   Если (accessor->buffer_view)
1545     Объявляет — cgltf_size req_size = accessor->offset + accessor->stride * (accessor->count - 1) + element_size;
1547     Вызывает CGLTF_ASSERT_IF(accessor->buffer_view->size < req_size, cgltf_result_data_too_short)
1550   Если (accessor->is_sparse)
1552     Объявляет — cgltf_accessor_sparse* sparse = &accessor->sparse;
1554     Объявляет — cgltf_size indices_component_size = cgltf_calc_size(cgltf_type_scalar, sparse->indices_component_type);
1555     Объявляет — cgltf_size indices_req_size = sparse->indices_byte_offset + indices_component_size * sparse->count;
1556     Объявляет — cgltf_size values_req_size = sparse->values_byte_offset + element_size * sparse->count;
1558     Вызывает CGLTF_ASSERT_IF(sparse->indices_buffer_view->size < indices_req_size || sparse->values_buffer_view->size < values_req_size, cgltf_result_data_too_short)
1561     Вызывает CGLTF_ASSERT_IF(sparse->indices_component_type != cgltf_component_type_r_8u && sparse->indices_component_type != cgltf_component_type_r_16u && sparse->indices_component_type != cgltf_component_type_r_32u, cgltf_result_invalid_gltf)
1565     Если (sparse->indices_buffer_view->buffer->data)
1567       Объявляет — cgltf_size index_bound = cgltf_calc_index_bound(sparse->indices_buffer_view, sparse->indices_byte_offset, sparse->indices_component_type, sparse->count);
1569       Вызывает CGLTF_ASSERT_IF(index_bound >= accessor->count, cgltf_result_data_too_short)
1574 Цикл — for (cgltf_size i = 0; i < data->buffer_views_count; ++i)
1576   Объявляет — cgltf_size req_size = data->buffer_views[i].offset + data->buffer_views[i].size;
1578   Вызывает CGLTF_ASSERT_IF(data->buffer_views[i].buffer && data->buffer_views[i].buffer->size < req_size, cgltf_result_data_too_short)
1580   Если (data->buffer_views[i].has_meshopt_compression)
1582     Объявляет — cgltf_meshopt_compression* mc = &data->buffer_views[i].meshopt_compression;
1584     Вызывает CGLTF_ASSERT_IF(mc->buffer == NULL || mc->buffer->size < mc->offset + mc->size, cgltf_result_data_too_short)
1586     Вызывает CGLTF_ASSERT_IF(data->buffer_views[i].stride && mc->stride != data->buffer_views[i].stride, cgltf_result_invalid_gltf)
1588     Вызывает CGLTF_ASSERT_IF(data->buffer_views[i].size != mc->stride * mc->count, cgltf_result_invalid_gltf)
1590     Вызывает CGLTF_ASSERT_IF(mc->mode == cgltf_meshopt_compression_mode_invalid, cgltf_result_invalid_gltf)
1592     Вызывает CGLTF_ASSERT_IF(mc->mode == cgltf_meshopt_compression_mode_attributes && !(mc->stride % 4 == 0 && mc->stride <= 256), cgltf_result_invalid_gltf)
1594     Вызывает CGLTF_ASSERT_IF(mc->mode == cgltf_meshopt_compression_mode_triangles && mc->count % 3 != 0, cgltf_result_invalid_gltf)
1596     Вызывает CGLTF_ASSERT_IF((mc->mode == cgltf_meshopt_compression_mode_triangles || mc->mode == cgltf_meshopt_compression_mode_indices) && mc->stride != 2 && mc->stride != 4, cgltf_result_invalid_gltf)
1598     Вызывает CGLTF_ASSERT_IF((mc->mode == cgltf_meshopt_compression_mode_triangles || mc->mode == cgltf_meshopt_compression_mode_indices) && mc->filter != cgltf_meshopt_compression_filter_none, cgltf_result_invalid_gltf)
1600     Вызывает CGLTF_ASSERT_IF(mc->filter == cgltf_meshopt_compression_filter_octahedral && mc->stride != 4 && mc->stride != 8, cgltf_result_invalid_gltf)
1602     Вызывает CGLTF_ASSERT_IF(mc->filter == cgltf_meshopt_compression_filter_quaternion && mc->stride != 8, cgltf_result_invalid_gltf)
1606 Цикл — for (cgltf_size i = 0; i < data->meshes_count; ++i)
1608   Если (data->meshes[i].weights)
1610     Вызывает CGLTF_ASSERT_IF(data->meshes[i].primitives_count && data->meshes[i].primitives[0].targets_count != data->meshes[i].weights_count, cgltf_result_invalid_gltf)
1613   Если (data->meshes[i].target_names)
1615     Вызывает CGLTF_ASSERT_IF(data->meshes[i].primitives_count && data->meshes[i].primitives[0].targets_count != data->meshes[i].target_names_count, cgltf_result_invalid_gltf)
1618   Цикл — for (cgltf_size j = 0; j < data->meshes[i].primitives_count; ++j)
1620     Вызывает CGLTF_ASSERT_IF(data->meshes[i].primitives[j].targets_count != data->meshes[i].primitives[0].targets_count, cgltf_result_invalid_gltf)
1622     Если (data->meshes[i].primitives[j].attributes_count)
1624       Объявляет — cgltf_accessor* first = data->meshes[i].primitives[j].attributes[0].data;
1626       Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].attributes_count; ++k)
1628         Вызывает CGLTF_ASSERT_IF(data->meshes[i].primitives[j].attributes[k].data->count != first->count, cgltf_result_invalid_gltf)
1631       Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].targets_count; ++k)
1633         Цикл — for (cgltf_size m = 0; m < data->meshes[i].primitives[j].targets[k].attributes_count; ++m)
1635           Вызывает CGLTF_ASSERT_IF(data->meshes[i].primitives[j].targets[k].attributes[m].data->count != first->count, cgltf_result_invalid_gltf)
1639       Объявляет — cgltf_accessor* indices = data->meshes[i].primitives[j].indices;
1641       Вызывает CGLTF_ASSERT_IF(indices && indices->component_type != cgltf_component_type_r_8u && indices->component_type != cgltf_component_type_r_16u && indices->component_type != cgltf_component_type_r_32u, cgltf_result_invalid_gltf)
1646       Если (indices && indices->buffer_view && indices->buffer_view->buffer->data)
1648         Объявляет — cgltf_size index_bound = cgltf_calc_index_bound(indices->buffer_view, indices->offset, indices->component_type, indices->count);
1650         Вызывает CGLTF_ASSERT_IF(index_bound >= first->count, cgltf_result_data_too_short)
1653       Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].mappings_count; ++k)
1655         Вызывает CGLTF_ASSERT_IF(data->meshes[i].primitives[j].mappings[k].variant >= data->variants_count, cgltf_result_invalid_gltf)
1661 Цикл — for (cgltf_size i = 0; i < data->nodes_count; ++i)
1663   Если (data->nodes[i].weights && data->nodes[i].mesh)
1665     Вызывает CGLTF_ASSERT_IF (data->nodes[i].mesh->primitives_count && data->nodes[i].mesh->primitives[0].targets_count != data->nodes[i].weights_count, cgltf_result_invalid_gltf)
1669 Цикл — for (cgltf_size i = 0; i < data->nodes_count; ++i)
1671   Объявляет — cgltf_node* p1 = data->nodes[i].parent;
1672   Объявляет — cgltf_node* p2 = p1 ? p1->parent : NULL;
1674   Цикл с условием — while (p1 && p2)
1676     Вызывает CGLTF_ASSERT_IF(p1 == p2, cgltf_result_invalid_gltf)
1678     Записывает в p1 значение p1->parent
1679     Записывает в p2 значение p2->parent ? p2->parent->parent : NULL
1683 Цикл — for (cgltf_size i = 0; i < data->scenes_count; ++i)
1685   Цикл — for (cgltf_size j = 0; j < data->scenes[i].nodes_count; ++j)
1687     Вызывает CGLTF_ASSERT_IF(data->scenes[i].nodes[j]->parent, cgltf_result_invalid_gltf)
1691 Цикл — for (cgltf_size i = 0; i < data->animations_count; ++i)
1693   Цикл — for (cgltf_size j = 0; j < data->animations[i].channels_count; ++j)
1695     Объявляет — cgltf_animation_channel* channel = &data->animations[i].channels[j];
1697     Если (!channel->target_node)
1699       Переходит к следующей итерации — continue;
1702     Объявляет — cgltf_size components = 1;
1704     Если (channel->target_path == cgltf_animation_path_type_weights)
1706       Вызывает CGLTF_ASSERT_IF(!channel->target_node->mesh || !channel->target_node->mesh->primitives_count, cgltf_result_invalid_gltf)
1708       Записывает в components значение channel->target_node->mesh->primitives[0].targets_count
1711     Объявляет — cgltf_size values = channel->sampler->interpolation == cgltf_interpolation_type_cubic_spline ? 3 : 1;
1713     Вызывает CGLTF_ASSERT_IF(channel->sampler->input->count * components * values != channel->sampler->output->count, cgltf_result_data_too_short)
1717 Возвращает cgltf_result_success
```

<a id="sym-1838031"></a>

## cgltf_copy_extras_json

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1720 · function

```
cgltf_result cgltf_copy_extras_json(const cgltf_data * data,const cgltf_extras * extras,char * dest,cgltf_size * dest_size)
```

AST · строки 1720–1746

```
1722 Объявляет — cgltf_size json_size = extras->end_offset - extras->start_offset;
1724 Если (!dest)
1726   Если (dest_size)
1728     Записывает в *dest_size значение json_size + 1
1729     Возвращает cgltf_result_success
1731   Возвращает cgltf_result_invalid_options
1734 Если (*dest_size + 1 < json_size)
1736   Вызывает strncpy(dest, data->json + extras->start_offset, *dest_size - 1)
1737   Записывает в dest[*dest_size - 1] значение 0
1739 Иначе
1741   Вызывает strncpy(dest, data->json + extras->start_offset, json_size)
1742   Записывает в dest[json_size] значение 0
1745 Возвращает cgltf_result_success
```

<a id="sym-1838032"></a>

## cgltf_free_extensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1748 · function

```
void cgltf_free_extensions(cgltf_data * data,cgltf_extension * extensions,cgltf_size extensions_count)
```

AST · строки 1748–1756

```
1750 Цикл — for (cgltf_size i = 0; i < extensions_count; ++i)
1752   Вызывает data->memory.free_func(data->memory.user_data, extensions[i].name)
1753   Вызывает data->memory.free_func(data->memory.user_data, extensions[i].data)
1755 Вызывает data->memory.free_func(data->memory.user_data, extensions)
```

<a id="sym-1838033"></a>

## cgltf_free

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 1758 · function

```
void cgltf_free(cgltf_data * data)
```

AST · строки 1758–2043

```
1760 Если (!data)
1762   Завершает вызов без значения
1765 Объявляет — void (*file_release)(const struct cgltf_memory_options*, const struct cgltf_file_options*, void* data) = data->file.release ? data->file.release : cgltf_default_file_release;
1767 Вызывает data->memory.free_func(data->memory.user_data, data->asset.copyright)
1768 Вызывает data->memory.free_func(data->memory.user_data, data->asset.generator)
1769 Вызывает data->memory.free_func(data->memory.user_data, data->asset.version)
1770 Вызывает data->memory.free_func(data->memory.user_data, data->asset.min_version)
1772 Вызывает cgltf_free_extensions(data, data->asset.extensions, data->asset.extensions_count)
1774 Цикл — for (cgltf_size i = 0; i < data->accessors_count; ++i)
1776   Вызывает data->memory.free_func(data->memory.user_data, data->accessors[i].name)
1778   Если (data->accessors[i].is_sparse)
1780     Вызывает cgltf_free_extensions(data, data->accessors[i].sparse.extensions, data->accessors[i].sparse.extensions_count)
1781     Вызывает cgltf_free_extensions(data, data->accessors[i].sparse.indices_extensions, data->accessors[i].sparse.indices_extensions_count)
1782     Вызывает cgltf_free_extensions(data, data->accessors[i].sparse.values_extensions, data->accessors[i].sparse.values_extensions_count)
1784   Вызывает cgltf_free_extensions(data, data->accessors[i].extensions, data->accessors[i].extensions_count)
1786 Вызывает data->memory.free_func(data->memory.user_data, data->accessors)
1788 Цикл — for (cgltf_size i = 0; i < data->buffer_views_count; ++i)
1790   Вызывает data->memory.free_func(data->memory.user_data, data->buffer_views[i].name)
1791   Вызывает data->memory.free_func(data->memory.user_data, data->buffer_views[i].data)
1793   Вызывает cgltf_free_extensions(data, data->buffer_views[i].extensions, data->buffer_views[i].extensions_count)
1795 Вызывает data->memory.free_func(data->memory.user_data, data->buffer_views)
1797 Цикл — for (cgltf_size i = 0; i < data->buffers_count; ++i)
1799   Вызывает data->memory.free_func(data->memory.user_data, data->buffers[i].name)
1801   Если (data->buffers[i].data_free_method == cgltf_data_free_method_file_release)
1803     Вызывает file_release(&data->memory, &data->file, data->buffers[i].data)
1805   Иначе
1805     Если (data->buffers[i].data_free_method == cgltf_data_free_method_memory_free)
1807       Вызывает data->memory.free_func(data->memory.user_data, data->buffers[i].data)
1810   Вызывает data->memory.free_func(data->memory.user_data, data->buffers[i].uri)
1812   Вызывает cgltf_free_extensions(data, data->buffers[i].extensions, data->buffers[i].extensions_count)
1815 Вызывает data->memory.free_func(data->memory.user_data, data->buffers)
1817 Цикл — for (cgltf_size i = 0; i < data->meshes_count; ++i)
1819   Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].name)
1821   Цикл — for (cgltf_size j = 0; j < data->meshes[i].primitives_count; ++j)
1823     Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].attributes_count; ++k)
1825       Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].attributes[k].name)
1828     Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].attributes)
1830     Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].targets_count; ++k)
1832       Цикл — for (cgltf_size m = 0; m < data->meshes[i].primitives[j].targets[k].attributes_count; ++m)
1834         Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].targets[k].attributes[m].name)
1837       Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].targets[k].attributes)
1840     Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].targets)
1842     Если (data->meshes[i].primitives[j].has_draco_mesh_compression)
1844       Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].draco_mesh_compression.attributes_count; ++k)
1846         Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].draco_mesh_compression.attributes[k].name)
1849       Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].draco_mesh_compression.attributes)
1852     Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives[j].mappings)
1854     Вызывает cgltf_free_extensions(data, data->meshes[i].primitives[j].extensions, data->meshes[i].primitives[j].extensions_count)
1857   Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].primitives)
1858   Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].weights)
1860   Цикл — for (cgltf_size j = 0; j < data->meshes[i].target_names_count; ++j)
1862     Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].target_names[j])
1865   Вызывает cgltf_free_extensions(data, data->meshes[i].extensions, data->meshes[i].extensions_count)
1867   Вызывает data->memory.free_func(data->memory.user_data, data->meshes[i].target_names)
1870 Вызывает data->memory.free_func(data->memory.user_data, data->meshes)
1872 Цикл — for (cgltf_size i = 0; i < data->materials_count; ++i)
1874   Вызывает data->memory.free_func(data->memory.user_data, data->materials[i].name)
1876   Если (data->materials[i].has_pbr_metallic_roughness)
1878     Вызывает cgltf_free_extensions(data, data->materials[i].pbr_metallic_roughness.metallic_roughness_texture.extensions, data->materials[i].pbr_metallic_roughness.metallic_roughness_texture.extensions_count)
1879     Вызывает cgltf_free_extensions(data, data->materials[i].pbr_metallic_roughness.base_color_texture.extensions, data->materials[i].pbr_metallic_roughness.base_color_texture.extensions_count)
1881   Если (data->materials[i].has_pbr_specular_glossiness)
1883     Вызывает cgltf_free_extensions(data, data->materials[i].pbr_specular_glossiness.diffuse_texture.extensions, data->materials[i].pbr_specular_glossiness.diffuse_texture.extensions_count)
1884     Вызывает cgltf_free_extensions(data, data->materials[i].pbr_specular_glossiness.specular_glossiness_texture.extensions, data->materials[i].pbr_specular_glossiness.specular_glossiness_texture.extensions_count)
1886   Если (data->materials[i].has_clearcoat)
1888     Вызывает cgltf_free_extensions(data, data->materials[i].clearcoat.clearcoat_texture.extensions, data->materials[i].clearcoat.clearcoat_texture.extensions_count)
1889     Вызывает cgltf_free_extensions(data, data->materials[i].clearcoat.clearcoat_roughness_texture.extensions, data->materials[i].clearcoat.clearcoat_roughness_texture.extensions_count)
1890     Вызывает cgltf_free_extensions(data, data->materials[i].clearcoat.clearcoat_normal_texture.extensions, data->materials[i].clearcoat.clearcoat_normal_texture.extensions_count)
1892   Если (data->materials[i].has_specular)
1894     Вызывает cgltf_free_extensions(data, data->materials[i].specular.specular_texture.extensions, data->materials[i].specular.specular_texture.extensions_count)
1895     Вызывает cgltf_free_extensions(data, data->materials[i].specular.specular_color_texture.extensions, data->materials[i].specular.specular_color_texture.extensions_count)
1897   Если (data->materials[i].has_transmission)
1899     Вызывает cgltf_free_extensions(data, data->materials[i].transmission.transmission_texture.extensions, data->materials[i].transmission.transmission_texture.extensions_count)
1901   Если (data->materials[i].has_volume)
1903     Вызывает cgltf_free_extensions(data, data->materials[i].volume.thickness_texture.extensions, data->materials[i].volume.thickness_texture.extensions_count)
1905   Если (data->materials[i].has_sheen)
1907     Вызывает cgltf_free_extensions(data, data->materials[i].sheen.sheen_color_texture.extensions, data->materials[i].sheen.sheen_color_texture.extensions_count)
1908     Вызывает cgltf_free_extensions(data, data->materials[i].sheen.sheen_roughness_texture.extensions, data->materials[i].sheen.sheen_roughness_texture.extensions_count)
1910   Если (data->materials[i].has_iridescence)
1912     Вызывает cgltf_free_extensions(data, data->materials[i].iridescence.iridescence_texture.extensions, data->materials[i].iridescence.iridescence_texture.extensions_count)
1913     Вызывает cgltf_free_extensions(data, data->materials[i].iridescence.iridescence_thickness_texture.extensions, data->materials[i].iridescence.iridescence_thickness_texture.extensions_count)
1916   Вызывает cgltf_free_extensions(data, data->materials[i].normal_texture.extensions, data->materials[i].normal_texture.extensions_count)
1917   Вызывает cgltf_free_extensions(data, data->materials[i].occlusion_texture.extensions, data->materials[i].occlusion_texture.extensions_count)
1918   Вызывает cgltf_free_extensions(data, data->materials[i].emissive_texture.extensions, data->materials[i].emissive_texture.extensions_count)
1920   Вызывает cgltf_free_extensions(data, data->materials[i].extensions, data->materials[i].extensions_count)
1923 Вызывает data->memory.free_func(data->memory.user_data, data->materials)
1925 Цикл — for (cgltf_size i = 0; i < data->images_count; ++i)
1927   Вызывает data->memory.free_func(data->memory.user_data, data->images[i].name)
1928   Вызывает data->memory.free_func(data->memory.user_data, data->images[i].uri)
1929   Вызывает data->memory.free_func(data->memory.user_data, data->images[i].mime_type)
1931   Вызывает cgltf_free_extensions(data, data->images[i].extensions, data->images[i].extensions_count)
1934 Вызывает data->memory.free_func(data->memory.user_data, data->images)
1936 Цикл — for (cgltf_size i = 0; i < data->textures_count; ++i)
1938   Вызывает data->memory.free_func(data->memory.user_data, data->textures[i].name)
1939   Вызывает cgltf_free_extensions(data, data->textures[i].extensions, data->textures[i].extensions_count)
1942 Вызывает data->memory.free_func(data->memory.user_data, data->textures)
1944 Цикл — for (cgltf_size i = 0; i < data->samplers_count; ++i)
1946   Вызывает data->memory.free_func(data->memory.user_data, data->samplers[i].name)
1947   Вызывает cgltf_free_extensions(data, data->samplers[i].extensions, data->samplers[i].extensions_count)
1950 Вызывает data->memory.free_func(data->memory.user_data, data->samplers)
1952 Цикл — for (cgltf_size i = 0; i < data->skins_count; ++i)
1954   Вызывает data->memory.free_func(data->memory.user_data, data->skins[i].name)
1955   Вызывает data->memory.free_func(data->memory.user_data, data->skins[i].joints)
1957   Вызывает cgltf_free_extensions(data, data->skins[i].extensions, data->skins[i].extensions_count)
1960 Вызывает data->memory.free_func(data->memory.user_data, data->skins)
1962 Цикл — for (cgltf_size i = 0; i < data->cameras_count; ++i)
1964   Вызывает data->memory.free_func(data->memory.user_data, data->cameras[i].name)
1965   Вызывает cgltf_free_extensions(data, data->cameras[i].extensions, data->cameras[i].extensions_count)
1968 Вызывает data->memory.free_func(data->memory.user_data, data->cameras)
1970 Цикл — for (cgltf_size i = 0; i < data->lights_count; ++i)
1972   Вызывает data->memory.free_func(data->memory.user_data, data->lights[i].name)
1975 Вызывает data->memory.free_func(data->memory.user_data, data->lights)
1977 Цикл — for (cgltf_size i = 0; i < data->nodes_count; ++i)
1979   Вызывает data->memory.free_func(data->memory.user_data, data->nodes[i].name)
1980   Вызывает data->memory.free_func(data->memory.user_data, data->nodes[i].children)
1981   Вызывает data->memory.free_func(data->memory.user_data, data->nodes[i].weights)
1982   Вызывает cgltf_free_extensions(data, data->nodes[i].extensions, data->nodes[i].extensions_count)
1985 Вызывает data->memory.free_func(data->memory.user_data, data->nodes)
1987 Цикл — for (cgltf_size i = 0; i < data->scenes_count; ++i)
1989   Вызывает data->memory.free_func(data->memory.user_data, data->scenes[i].name)
1990   Вызывает data->memory.free_func(data->memory.user_data, data->scenes[i].nodes)
1992   Вызывает cgltf_free_extensions(data, data->scenes[i].extensions, data->scenes[i].extensions_count)
1995 Вызывает data->memory.free_func(data->memory.user_data, data->scenes)
1997 Цикл — for (cgltf_size i = 0; i < data->animations_count; ++i)
1999   Вызывает data->memory.free_func(data->memory.user_data, data->animations[i].name)
2000   Цикл — for (cgltf_size j = 0; j < data->animations[i].samplers_count; ++j)
2002     Вызывает cgltf_free_extensions(data, data->animations[i].samplers[j].extensions, data->animations[i].samplers[j].extensions_count)
2004   Вызывает data->memory.free_func(data->memory.user_data, data->animations[i].samplers)
2006   Цикл — for (cgltf_size j = 0; j < data->animations[i].channels_count; ++j)
2008     Вызывает cgltf_free_extensions(data, data->animations[i].channels[j].extensions, data->animations[i].channels[j].extensions_count)
2010   Вызывает data->memory.free_func(data->memory.user_data, data->animations[i].channels)
2012   Вызывает cgltf_free_extensions(data, data->animations[i].extensions, data->animations[i].extensions_count)
2015 Вызывает data->memory.free_func(data->memory.user_data, data->animations)
2017 Цикл — for (cgltf_size i = 0; i < data->variants_count; ++i)
2019   Вызывает data->memory.free_func(data->memory.user_data, data->variants[i].name)
2022 Вызывает data->memory.free_func(data->memory.user_data, data->variants)
2024 Вызывает cgltf_free_extensions(data, data->data_extensions, data->data_extensions_count)
2026 Цикл — for (cgltf_size i = 0; i < data->extensions_used_count; ++i)
2028   Вызывает data->memory.free_func(data->memory.user_data, data->extensions_used[i])
2031 Вызывает data->memory.free_func(data->memory.user_data, data->extensions_used)
2033 Цикл — for (cgltf_size i = 0; i < data->extensions_required_count; ++i)
2035   Вызывает data->memory.free_func(data->memory.user_data, data->extensions_required[i])
2038 Вызывает data->memory.free_func(data->memory.user_data, data->extensions_required)
2040 Вызывает file_release(&data->memory, &data->file, data->file_data)
2042 Вызывает data->memory.free_func(data->memory.user_data, data)
```

<a id="sym-1838034"></a>

## cgltf_node_transform_local

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2045 · function

```
void cgltf_node_transform_local(const cgltf_node * node,cgltf_float * out_matrix)
```

AST · строки 2045–2088

```
2047 Объявляет — cgltf_float* lm = out_matrix;
2049 Если (node->has_matrix)
2051   Вызывает memcpy(lm, node->matrix, sizeof(float) * 16)
2053 Иначе
2055   Объявляет — float tx = node->translation[0];
2056   Объявляет — float ty = node->translation[1];
2057   Объявляет — float tz = node->translation[2];
2059   Объявляет — float qx = node->rotation[0];
2060   Объявляет — float qy = node->rotation[1];
2061   Объявляет — float qz = node->rotation[2];
2062   Объявляет — float qw = node->rotation[3];
2064   Объявляет — float sx = node->scale[0];
2065   Объявляет — float sy = node->scale[1];
2066   Объявляет — float sz = node->scale[2];
2068   Записывает в lm[0] значение (1 - 2 * qy*qy - 2 * qz*qz) * sx
2069   Записывает в lm[1] значение (2 * qx*qy + 2 * qz*qw) * sx
2070   Записывает в lm[2] значение (2 * qx*qz - 2 * qy*qw) * sx
2071   Записывает в lm[3] значение 0.f
2073   Записывает в lm[4] значение (2 * qx*qy - 2 * qz*qw) * sy
2074   Записывает в lm[5] значение (1 - 2 * qx*qx - 2 * qz*qz) * sy
2075   Записывает в lm[6] значение (2 * qy*qz + 2 * qx*qw) * sy
2076   Записывает в lm[7] значение 0.f
2078   Записывает в lm[8] значение (2 * qx*qz + 2 * qy*qw) * sz
2079   Записывает в lm[9] значение (2 * qy*qz - 2 * qx*qw) * sz
2080   Записывает в lm[10] значение (1 - 2 * qx*qx - 2 * qy*qy) * sz
2081   Записывает в lm[11] значение 0.f
2083   Записывает в lm[12] значение tx
2084   Записывает в lm[13] значение ty
2085   Записывает в lm[14] значение tz
2086   Записывает в lm[15] значение 1.f
```

<a id="sym-1838035"></a>

## cgltf_node_transform_world

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2090 · function

```
void cgltf_node_transform_world(const cgltf_node * node,cgltf_float * out_matrix)
```

AST · строки 2090–2123

```
2092 Объявляет — cgltf_float* lm = out_matrix;
2093 Вызывает cgltf_node_transform_local(node, lm)
2095 Объявляет — const cgltf_node* parent = node->parent;
2097 Цикл с условием — while (parent)
2099   Объявляет — float pm[16];
2100   Вызывает cgltf_node_transform_local(parent, pm)
2102   Цикл — for (int i = 0; i < 4; ++i)
2104     Объявляет — float l0 = lm[i * 4 + 0];
2105     Объявляет — float l1 = lm[i * 4 + 1];
2106     Объявляет — float l2 = lm[i * 4 + 2];
2108     Объявляет — float r0 = l0 * pm[0] + l1 * pm[4] + l2 * pm[8];
2109     Объявляет — float r1 = l0 * pm[1] + l1 * pm[5] + l2 * pm[9];
2110     Объявляет — float r2 = l0 * pm[2] + l1 * pm[6] + l2 * pm[10];
2112     Записывает в lm[i * 4 + 0] значение r0
2113     Записывает в lm[i * 4 + 1] значение r1
2114     Записывает в lm[i * 4 + 2] значение r2
2117   Обновляет lm[12] операцией += с pm[12]
2118   Обновляет lm[13] операцией += с pm[13]
2119   Обновляет lm[14] операцией += с pm[14]
2121   Записывает в parent значение parent->parent
```

<a id="sym-1838036"></a>

## cgltf_component_read_integer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2125 · function

```
cgltf_ssize cgltf_component_read_integer(const void * in,cgltf_component_type component_type)
```

AST · строки 2125–2144

```
2127 Выбор ветви — switch (component_type)
2129   Ветка cgltf_component_type_r_16
2130     Возвращает *((const int16_t*) in)
2131   Ветка cgltf_component_type_r_16u
2132     Возвращает *((const uint16_t*) in)
2133   Ветка cgltf_component_type_r_32u
2134     Возвращает *((const uint32_t*) in)
2135   Ветка cgltf_component_type_r_32f
2136     Возвращает (cgltf_ssize)*((const float*) in)
2137   Ветка cgltf_component_type_r_8
2138     Возвращает *((const int8_t*) in)
2139   Ветка cgltf_component_type_r_8u
2140     Возвращает *((const uint8_t*) in)
2141   Ветка default
2142     Возвращает 0
```

<a id="sym-1838037"></a>

## cgltf_component_read_index

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2146 · function

```
cgltf_size cgltf_component_read_index(const void * in,cgltf_component_type component_type)
```

AST · строки 2146–2161

```
2148 Выбор ветви — switch (component_type)
2150   Ветка cgltf_component_type_r_16u
2151     Возвращает *((const uint16_t*) in)
2152   Ветка cgltf_component_type_r_32u
2153     Возвращает *((const uint32_t*) in)
2154   Ветка cgltf_component_type_r_32f
2155     Возвращает (cgltf_size)*((const float*) in)
2156   Ветка cgltf_component_type_r_8u
2157     Возвращает *((const uint8_t*) in)
2158   Ветка default
2159     Возвращает 0
```

<a id="sym-1838038"></a>

## cgltf_component_read_float

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2163 · function

```
cgltf_float cgltf_component_read_float(const void * in,cgltf_component_type component_type,cgltf_bool normalized)
```

AST · строки 2163–2189

```
2165 Если (component_type == cgltf_component_type_r_32f)
2167   Возвращает *((const float*) in)
2170 Если (normalized)
2172   Выбор ветви — switch (component_type)
2175     Ветка cgltf_component_type_r_16
2176       Возвращает *((const int16_t*) in) / (cgltf_float)32767
2177     Ветка cgltf_component_type_r_16u
2178       Возвращает *((const uint16_t*) in) / (cgltf_float)65535
2179     Ветка cgltf_component_type_r_8
2180       Возвращает *((const int8_t*) in) / (cgltf_float)127
2181     Ветка cgltf_component_type_r_8u
2182       Возвращает *((const uint8_t*) in) / (cgltf_float)255
2183     Ветка default
2184       Возвращает 0
2188 Возвращает (cgltf_float)cgltf_component_read_integer(in, component_type)
```

<a id="sym-1838039"></a>

## cgltf_component_size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2191 · prototype

```
cgltf_size cgltf_component_size(cgltf_component_type component_type)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838118)

<a id="sym-1838040"></a>

## cgltf_element_read_float

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2193 · function

```
cgltf_bool cgltf_element_read_float(const uint8_t * element,cgltf_type type,cgltf_component_type component_type,cgltf_bool normalized,cgltf_float * out,cgltf_size element_size)
```

AST · строки 2193–2247

```
2195 Объявляет — cgltf_size num_components = cgltf_num_components(type);
2197 Если (element_size < num_components)
2198   Возвращает 0
2203 Объявляет — cgltf_size component_size = cgltf_component_size(component_type);
2205 Если (type == cgltf_type_mat2 && component_size == 1)
2207   Записывает в out[0] значение cgltf_component_read_float(element, component_type, normalized)
2208   Записывает в out[1] значение cgltf_component_read_float(element + 1, component_type, normalized)
2209   Записывает в out[2] значение cgltf_component_read_float(element + 4, component_type, normalized)
2210   Записывает в out[3] значение cgltf_component_read_float(element + 5, component_type, normalized)
2211   Возвращает 1
2214 Если (type == cgltf_type_mat3 && component_size == 1)
2216   Записывает в out[0] значение cgltf_component_read_float(element, component_type, normalized)
2217   Записывает в out[1] значение cgltf_component_read_float(element + 1, component_type, normalized)
2218   Записывает в out[2] значение cgltf_component_read_float(element + 2, component_type, normalized)
2219   Записывает в out[3] значение cgltf_component_read_float(element + 4, component_type, normalized)
2220   Записывает в out[4] значение cgltf_component_read_float(element + 5, component_type, normalized)
2221   Записывает в out[5] значение cgltf_component_read_float(element + 6, component_type, normalized)
2222   Записывает в out[6] значение cgltf_component_read_float(element + 8, component_type, normalized)
2223   Записывает в out[7] значение cgltf_component_read_float(element + 9, component_type, normalized)
2224   Записывает в out[8] значение cgltf_component_read_float(element + 10, component_type, normalized)
2225   Возвращает 1
2228 Если (type == cgltf_type_mat3 && component_size == 2)
2230   Записывает в out[0] значение cgltf_component_read_float(element, component_type, normalized)
2231   Записывает в out[1] значение cgltf_component_read_float(element + 2, component_type, normalized)
2232   Записывает в out[2] значение cgltf_component_read_float(element + 4, component_type, normalized)
2233   Записывает в out[3] значение cgltf_component_read_float(element + 8, component_type, normalized)
2234   Записывает в out[4] значение cgltf_component_read_float(element + 10, component_type, normalized)
2235   Записывает в out[5] значение cgltf_component_read_float(element + 12, component_type, normalized)
2236   Записывает в out[6] значение cgltf_component_read_float(element + 16, component_type, normalized)
2237   Записывает в out[7] значение cgltf_component_read_float(element + 18, component_type, normalized)
2238   Записывает в out[8] значение cgltf_component_read_float(element + 20, component_type, normalized)
2239   Возвращает 1
2242 Цикл — for (cgltf_size i = 0; i < num_components; ++i)
2244   Записывает в out[i] значение cgltf_component_read_float(element + component_size * i, component_type, normalized)
2246 Возвращает 1
```

<a id="sym-1838041"></a>

## cgltf_buffer_view_data

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2249 · function

```
const uint8_t * cgltf_buffer_view_data(const cgltf_buffer_view * view)
```

AST · строки 2249–2260

```
2251 Если (view->data)
2252   Возвращает (const uint8_t*)view->data
2254 Если (!view->buffer->data)
2255   Возвращает NULL
2257 Объявляет — const uint8_t* result = (const uint8_t*)view->buffer->data;
2258 Обновляет result операцией += с view->offset
2259 Возвращает result
```

<a id="sym-1838042"></a>

## cgltf_accessor_read_float

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2262 · function

```
cgltf_bool cgltf_accessor_read_float(const cgltf_accessor * accessor,cgltf_size index,cgltf_float * out,cgltf_size element_size)
```

AST · строки 2262–2280

```
2264 Если (accessor->is_sparse)
2266   Возвращает 0
2268 Если (accessor->buffer_view == NULL)
2270   Вызывает memset(out, 0, element_size * sizeof(cgltf_float))
2271   Возвращает 1
2273 Объявляет — const uint8_t* element = cgltf_buffer_view_data(accessor->buffer_view);
2274 Если (element == NULL)
2276   Возвращает 0
2278 Обновляет element операцией += с accessor->offset + accessor->stride * index
2279 Возвращает cgltf_element_read_float(element, accessor->type, accessor->component_type, accessor->normalized, out, element_size)
```

<a id="sym-1838043"></a>

## cgltf_accessor_unpack_floats

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2282 · function

```
cgltf_size cgltf_accessor_unpack_floats(const cgltf_accessor * accessor,cgltf_float * out,cgltf_size float_count)
```

AST · строки 2282–2338

```
2284 Объявляет — cgltf_size floats_per_element = cgltf_num_components(accessor->type);
2285 Объявляет — cgltf_size available_floats = accessor->count * floats_per_element;
2286 Если (out == NULL)
2288   Возвращает available_floats
2291 Записывает в float_count значение available_floats < float_count ? available_floats : float_count
2292 Объявляет — cgltf_size element_count = float_count / floats_per_element;
2295 Объявляет — cgltf_float* dest = out;
2296 Объявляет — cgltf_accessor dense = *accessor;
2297 Записывает в dense.is_sparse значение 0
2298 Цикл — for (cgltf_size index = 0; index < element_count; index++, dest += floats_per_element)
2300   Если (!cgltf_accessor_read_float(&dense, index, dest, floats_per_element))
2302     Возвращает 0
2307 Если (accessor->is_sparse)
2309   Объявляет — const cgltf_accessor_sparse* sparse = &dense.sparse;
2311   Объявляет — const uint8_t* index_data = cgltf_buffer_view_data(sparse->indices_buffer_view);
2312   Объявляет — const uint8_t* reader_head = cgltf_buffer_view_data(sparse->values_buffer_view);
2314   Если (index_data == NULL || reader_head == NULL)
2316     Возвращает 0
2319   Обновляет index_data операцией += с sparse->indices_byte_offset
2320   Обновляет reader_head операцией += с sparse->values_byte_offset
2322   Объявляет — cgltf_size index_stride = cgltf_component_size(sparse->indices_component_type);
2323   Цикл — for (cgltf_size reader_index = 0; reader_index < sparse->count; reader_index++, index_data += index_stride)
2325     Объявляет — size_t writer_index = cgltf_component_read_index(index_data, sparse->indices_component_type);
2326     Объявляет — float* writer_head = out + writer_index * floats_per_element;
2328     Если (!cgltf_element_read_float(reader_head, dense.type, dense.component_type, dense.normalized, writer_head, floats_per_element))
2330       Возвращает 0
2333     Обновляет reader_head операцией += с dense.stride
2337 Возвращает element_count * floats_per_element
```

<a id="sym-1838044"></a>

## cgltf_component_read_uint

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2340 · function

```
cgltf_uint cgltf_component_read_uint(const void * in,cgltf_component_type component_type)
```

AST · строки 2340–2362

```
2342 Выбор ветви — switch (component_type)
2344   Ветка cgltf_component_type_r_8
2345     Возвращает *((const int8_t*) in)
2347   Ветка cgltf_component_type_r_8u
2348     Возвращает *((const uint8_t*) in)
2350   Ветка cgltf_component_type_r_16
2351     Возвращает *((const int16_t*) in)
2353   Ветка cgltf_component_type_r_16u
2354     Возвращает *((const uint16_t*) in)
2356   Ветка cgltf_component_type_r_32u
2357     Возвращает *((const uint32_t*) in)
2359   Ветка default
2360     Возвращает 0
```

<a id="sym-1838045"></a>

## cgltf_element_read_uint

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2364 · function

```
cgltf_bool cgltf_element_read_uint(const uint8_t * element,cgltf_type type,cgltf_component_type component_type,cgltf_uint * out,cgltf_size element_size)
```

AST · строки 2364–2386

```
2366 Объявляет — cgltf_size num_components = cgltf_num_components(type);
2368 Если (element_size < num_components)
2370   Возвращает 0
2374 Если (type == cgltf_type_mat2 || type == cgltf_type_mat3 || type == cgltf_type_mat4)
2376   Возвращает 0
2379 Объявляет — cgltf_size component_size = cgltf_component_size(component_type);
2381 Цикл — for (cgltf_size i = 0; i < num_components; ++i)
2383   Записывает в out[i] значение cgltf_component_read_uint(element + component_size * i, component_type)
2385 Возвращает 1
```

<a id="sym-1838046"></a>

## cgltf_accessor_read_uint

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2388 · function

```
cgltf_bool cgltf_accessor_read_uint(const cgltf_accessor * accessor,cgltf_size index,cgltf_uint * out,cgltf_size element_size)
```

AST · строки 2388–2406

```
2390 Если (accessor->is_sparse)
2392   Возвращает 0
2394 Если (accessor->buffer_view == NULL)
2396   Вызывает memset(out, 0, element_size * sizeof( cgltf_uint ))
2397   Возвращает 1
2399 Объявляет — const uint8_t* element = cgltf_buffer_view_data(accessor->buffer_view);
2400 Если (element == NULL)
2402   Возвращает 0
2404 Обновляет element операцией += с accessor->offset + accessor->stride * index
2405 Возвращает cgltf_element_read_uint(element, accessor->type, accessor->component_type, out, element_size)
```

<a id="sym-1838047"></a>

## cgltf_accessor_read_index

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2408 · function

```
cgltf_size cgltf_accessor_read_index(const cgltf_accessor * accessor,cgltf_size index)
```

AST · строки 2408–2425

```
2410 Если (accessor->is_sparse)
2412   Возвращает 0
2414 Если (accessor->buffer_view == NULL)
2416   Возвращает 0
2418 Объявляет — const uint8_t* element = cgltf_buffer_view_data(accessor->buffer_view);
2419 Если (element == NULL)
2421   Возвращает 0
2423 Обновляет element операцией += с accessor->offset + accessor->stride * index
2424 Возвращает cgltf_component_read_index(element, accessor->component_type)
```

<a id="sym-1838048"></a>

## cgltf_json_strcmp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2439 · function

```
int cgltf_json_strcmp(jsmntok_t const * tok,const uint8_t * json_chunk,const char * str)
```

AST · строки 2439–2445

```
2441 Вызывает CGLTF_CHECK_TOKTYPE(*tok, JSMN_STRING)
2442 Объявляет — size_t const str_len = strlen(str);
2443 Объявляет — size_t const name_length = tok->end - tok->start;
2444 Возвращает (str_len == name_length) ? strncmp((const char*)json_chunk + tok->start, str, str_len) : 128
```

<a id="sym-1838049"></a>

## cgltf_json_to_int

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2447 · function

```
int cgltf_json_to_int(jsmntok_t const * tok,const uint8_t * json_chunk)
```

AST · строки 2447–2455

```
2449 Вызывает CGLTF_CHECK_TOKTYPE(*tok, JSMN_PRIMITIVE)
2450 Объявляет — char tmp[128];
2451 Объявляет — int size = (cgltf_size)(tok->end - tok->start) < sizeof(tmp) ? tok->end - tok->start : (int)(sizeof(tmp) - 1);
2452 Вызывает strncpy(tmp, (const char*)json_chunk + tok->start, size)
2453 Записывает в tmp[size] значение 0
2454 Возвращает CGLTF_ATOI(tmp)
```

<a id="sym-1838050"></a>

## cgltf_json_to_size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2457 · function

```
cgltf_size cgltf_json_to_size(jsmntok_t const * tok,const uint8_t * json_chunk)
```

AST · строки 2457–2465

```
2459 Вызывает CGLTF_CHECK_TOKTYPE_RETTYPE(*tok, JSMN_PRIMITIVE, cgltf_size)
2460 Объявляет — char tmp[128];
2461 Объявляет — int size = (cgltf_size)(tok->end - tok->start) < sizeof(tmp) ? tok->end - tok->start : (int)(sizeof(tmp) - 1);
2462 Вызывает strncpy(tmp, (const char*)json_chunk + tok->start, size)
2463 Записывает в tmp[size] значение 0
2464 Возвращает (cgltf_size)CGLTF_ATOLL(tmp)
```

<a id="sym-1838051"></a>

## cgltf_json_to_float

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2467 · function

```
cgltf_float cgltf_json_to_float(jsmntok_t const * tok,const uint8_t * json_chunk)
```

AST · строки 2467–2475

```
2469 Вызывает CGLTF_CHECK_TOKTYPE(*tok, JSMN_PRIMITIVE)
2470 Объявляет — char tmp[128];
2471 Объявляет — int size = (cgltf_size)(tok->end - tok->start) < sizeof(tmp) ? tok->end - tok->start : (int)(sizeof(tmp) - 1);
2472 Вызывает strncpy(tmp, (const char*)json_chunk + tok->start, size)
2473 Записывает в tmp[size] значение 0
2474 Возвращает (cgltf_float)CGLTF_ATOF(tmp)
```

<a id="sym-1838052"></a>

## cgltf_json_to_bool

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2477 · function

```
cgltf_bool cgltf_json_to_bool(jsmntok_t const * tok,const uint8_t * json_chunk)
```

AST · строки 2477–2481

```
2479 Объявляет — int size = tok->end - tok->start;
2480 Возвращает size == 4 && memcmp(json_chunk + tok->start, "true", 4) == 0
```

<a id="sym-1838053"></a>

## cgltf_skip_json

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2483 · function

```
int cgltf_skip_json(jsmntok_t const * tokens,int i)
```

AST · строки 2483–2511

```
2485 Объявляет — int end = i + 1;
2487 Цикл с условием — while (i < end)
2489   Выбор ветви — switch (tokens[i].type)
2491     Ветка JSMN_OBJECT
2492       Обновляет end операцией += с tokens[i].size * 2
2493       Выходит из ближайшего цикла или switch — break;
2495     Ветка JSMN_ARRAY
2496       Обновляет end операцией += с tokens[i].size
2497       Выходит из ближайшего цикла или switch — break;
2499     Ветка JSMN_PRIMITIVE
2500     Ветка JSMN_STRING
2501       Выходит из ближайшего цикла или switch — break;
2503     Ветка default
2504       Возвращает -1
2507   Операция — i++
2510 Возвращает i
```

<a id="sym-1838054"></a>

## cgltf_fill_float_array

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2513 · function

```
void cgltf_fill_float_array(float * out_array,int size,float value)
```

AST · строки 2513–2519

```
2515 Цикл — for (int j = 0; j < size; ++j)
2517   Записывает в out_array[j] значение value
```

<a id="sym-1838055"></a>

## cgltf_parse_json_float_array

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2521 · function

```
int cgltf_parse_json_float_array(jsmntok_t const * tokens,int i,const uint8_t * json_chunk,float * out_array,int size)
```

AST · строки 2521–2536

```
2523 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_ARRAY)
2524 Если (tokens[i].size != size)
2526   Возвращает CGLTF_ERROR_JSON
2528 Операция — ++i
2529 Цикл — for (int j = 0; j < size; ++j)
2531   Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
2532   Записывает в out_array[j] значение cgltf_json_to_float(tokens + i, json_chunk)
2533   Операция — ++i
2535 Возвращает i
```

<a id="sym-1838056"></a>

## cgltf_parse_json_string

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2538 · function

```
int cgltf_parse_json_string(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,char ** out_string)
```

AST · строки 2538–2555

```
2540 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_STRING)
2541 Если (*out_string)
2543   Возвращает CGLTF_ERROR_JSON
2545 Объявляет — int size = tokens[i].end - tokens[i].start;
2546 Объявляет — char* result = (char*)options->memory.alloc_func(options->memory.user_data, size + 1);
2547 Если (!result)
2549   Возвращает CGLTF_ERROR_NOMEM
2551 Вызывает strncpy(result, (const char*)json_chunk + tokens[i].start, size)
2552 Записывает в result[size] значение 0
2553 Записывает в *out_string значение result
2554 Возвращает i + 1
```

<a id="sym-1838057"></a>

## cgltf_parse_json_array

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2557 · function

```
int cgltf_parse_json_array(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,size_t element_size,void ** out_array,cgltf_size * out_size)
```

AST · строки 2557–2577

```
2559 Операция — (void)json_chunk
2560 Если (tokens[i].type != JSMN_ARRAY)
2562   Возвращает tokens[i].type == JSMN_OBJECT ? CGLTF_ERROR_LEGACY : CGLTF_ERROR_JSON
2564 Если (*out_array)
2566   Возвращает CGLTF_ERROR_JSON
2568 Объявляет — int size = tokens[i].size;
2569 Объявляет — void* result = cgltf_calloc(options, element_size, size);
2570 Если (!result)
2572   Возвращает CGLTF_ERROR_NOMEM
2574 Записывает в *out_array значение result
2575 Записывает в *out_size значение size
2576 Возвращает i + 1
```

<a id="sym-1838058"></a>

## cgltf_parse_json_string_array

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2579 · function

```
int cgltf_parse_json_string_array(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,char *** out_array,cgltf_size * out_size)
```

AST · строки 2579–2597

```
2581 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_ARRAY)
2582 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(char*), (void**)out_array, out_size)
2583 Если (i < 0)
2585   Возвращает i
2588 Цикл — for (cgltf_size j = 0; j < *out_size; ++j)
2590   Записывает в i значение cgltf_parse_json_string(options, tokens, i, json_chunk, j + (*out_array))
2591   Если (i < 0)
2593     Возвращает i
2596 Возвращает i
```

<a id="sym-1838059"></a>

## cgltf_parse_attribute_type

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2599 · function

```
void cgltf_parse_attribute_type(const char * name,cgltf_attribute_type * out_type,int * out_index)
```

AST · строки 2599–2647

```
2601 Если (*name == '_')
2603   Записывает в *out_type значение cgltf_attribute_type_custom
2604   Завершает вызов без значения
2607 Объявляет — const char* us = strchr(name, '_');
2608 Объявляет — size_t len = us ? (size_t)(us - name) : strlen(name);
2610 Если (len == 8 && strncmp(name, "POSITION", 8) == 0)
2612   Записывает в *out_type значение cgltf_attribute_type_position
2614 Иначе
2614   Если (len == 6 && strncmp(name, "NORMAL", 6) == 0)
2616     Записывает в *out_type значение cgltf_attribute_type_normal
2618   Иначе
2618     Если (len == 7 && strncmp(name, "TANGENT", 7) == 0)
2620       Записывает в *out_type значение cgltf_attribute_type_tangent
2622     Иначе
2622       Если (len == 8 && strncmp(name, "TEXCOORD", 8) == 0)
2624         Записывает в *out_type значение cgltf_attribute_type_texcoord
2626       Иначе
2626         Если (len == 5 && strncmp(name, "COLOR", 5) == 0)
2628           Записывает в *out_type значение cgltf_attribute_type_color
2630         Иначе
2630           Если (len == 6 && strncmp(name, "JOINTS", 6) == 0)
2632             Записывает в *out_type значение cgltf_attribute_type_joints
2634           Иначе
2634             Если (len == 7 && strncmp(name, "WEIGHTS", 7) == 0)
2636               Записывает в *out_type значение cgltf_attribute_type_weights
2638             Иначе
2640               Записывает в *out_type значение cgltf_attribute_type_invalid
2643 Если (us && *out_type != cgltf_attribute_type_invalid)
2645   Записывает в *out_index значение CGLTF_ATOI(us + 1)
```

<a id="sym-1838060"></a>

## cgltf_parse_json_attribute_list

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2649 · function

```
int cgltf_parse_json_attribute_list(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_attribute ** out_attributes,cgltf_size * out_attributes_count)
```

AST · строки 2649–2684

```
2651 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2653 Если (*out_attributes)
2655   Возвращает CGLTF_ERROR_JSON
2658 Записывает в *out_attributes_count значение tokens[i].size
2659 Записывает в *out_attributes значение (cgltf_attribute*)cgltf_calloc(options, sizeof(cgltf_attribute), *out_attributes_count)
2660 Операция — ++i
2662 Если (!*out_attributes)
2664   Возвращает CGLTF_ERROR_NOMEM
2667 Цикл — for (cgltf_size j = 0; j < *out_attributes_count; ++j)
2669   Вызывает CGLTF_CHECK_KEY(tokens[i])
2671   Записывает в i значение cgltf_parse_json_string(options, tokens, i, json_chunk, &(*out_attributes)[j].name)
2672   Если (i < 0)
2674     Возвращает CGLTF_ERROR_JSON
2677   Вызывает cgltf_parse_attribute_type((*out_attributes)[j].name, &(*out_attributes)[j].type, &(*out_attributes)[j].index)
2679   Записывает в (*out_attributes)[j].data значение CGLTF_PTRINDEX(cgltf_accessor, cgltf_json_to_int(tokens + i, json_chunk))
2680   Операция — ++i
2683 Возвращает i
```

<a id="sym-1838061"></a>

## cgltf_parse_json_extras

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2686 · function

```
int cgltf_parse_json_extras(jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_extras * out_extras)
```

AST · строки 2686–2693

```
2688 Операция — (void)json_chunk
2689 Записывает в out_extras->start_offset значение tokens[i].start
2690 Записывает в out_extras->end_offset значение tokens[i].end
2691 Записывает в i значение cgltf_skip_json(tokens, i)
2692 Возвращает i
```

<a id="sym-1838062"></a>

## cgltf_parse_json_unprocessed_extension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2695 · function

```
int cgltf_parse_json_unprocessed_extension(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_extension * out_extension)
```

AST · строки 2695–2727

```
2697 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_STRING)
2698 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i+1], JSMN_OBJECT)
2699 Если (out_extension->name)
2701   Возвращает CGLTF_ERROR_JSON
2704 Объявляет — cgltf_size name_length = tokens[i].end - tokens[i].start;
2705 Записывает в out_extension->name значение (char*)options->memory.alloc_func(options->memory.user_data, name_length + 1)
2706 Если (!out_extension->name)
2708   Возвращает CGLTF_ERROR_NOMEM
2710 Вызывает strncpy(out_extension->name, (const char*)json_chunk + tokens[i].start, name_length)
2711 Записывает в out_extension->name[name_length] значение 0
2712 Операция — i++
2714 Объявляет — size_t start = tokens[i].start;
2715 Объявляет — size_t size = tokens[i].end - start;
2716 Записывает в out_extension->data значение (char*)options->memory.alloc_func(options->memory.user_data, size + 1)
2717 Если (!out_extension->data)
2719   Возвращает CGLTF_ERROR_NOMEM
2721 Вызывает strncpy(out_extension->data, (const char*)json_chunk + start, size)
2722 Записывает в out_extension->data[size] значение '\0'
2724 Записывает в i значение cgltf_skip_json(tokens, i)
2726 Возвращает i
```

<a id="sym-1838063"></a>

## cgltf_parse_json_unprocessed_extensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2729 · function

```
int cgltf_parse_json_unprocessed_extensions(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_size * out_extensions_count,cgltf_extension ** out_extensions)
```

AST · строки 2729–2764

```
2731 Операция — ++i
2733 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2734 Если (*out_extensions)
2736   Возвращает CGLTF_ERROR_JSON
2739 Объявляет — int extensions_size = tokens[i].size;
2740 Записывает в *out_extensions_count значение 0
2741 Записывает в *out_extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
2743 Если (!*out_extensions)
2745   Возвращает CGLTF_ERROR_NOMEM
2748 Операция — ++i
2750 Цикл — for (int j = 0; j < extensions_size; ++j)
2752   Вызывает CGLTF_CHECK_KEY(tokens[i])
2754   Объявляет — cgltf_size extension_index = (*out_extensions_count)++;
2755   Объявляет — cgltf_extension* extension = &((*out_extensions)[extension_index]);
2756   Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, extension)
2758   Если (i < 0)
2760     Возвращает i
2763 Возвращает i
```

<a id="sym-1838064"></a>

## cgltf_parse_json_draco_mesh_compression

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2766 · function

```
int cgltf_parse_json_draco_mesh_compression(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_draco_mesh_compression * out_draco_mesh_compression)
```

AST · строки 2766–2795

```
2768 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2770 Объявляет — int size = tokens[i].size;
2771 Операция — ++i
2773 Цикл — for (int j = 0; j < size; ++j)
2775   Вызывает CGLTF_CHECK_KEY(tokens[i])
2777   Если (cgltf_json_strcmp(tokens + i, json_chunk, "attributes") == 0)
2779     Записывает в i значение cgltf_parse_json_attribute_list(options, tokens, i + 1, json_chunk, &out_draco_mesh_compression->attributes, &out_draco_mesh_compression->attributes_count)
2781   Иначе
2781     Если (cgltf_json_strcmp(tokens + i, json_chunk, "bufferView") == 0)
2783       Операция — ++i
2784       Записывает в out_draco_mesh_compression->buffer_view значение CGLTF_PTRINDEX(cgltf_buffer_view, cgltf_json_to_int(tokens + i, json_chunk))
2785       Операция — ++i
2788   Если (i < 0)
2790     Возвращает i
2794 Возвращает i
```

<a id="sym-1838065"></a>

## cgltf_parse_json_mesh_gpu_instancing

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2797 · function

```
int cgltf_parse_json_mesh_gpu_instancing(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_mesh_gpu_instancing * out_mesh_gpu_instancing)
```

AST · строки 2797–2826

```
2799 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2801 Объявляет — int size = tokens[i].size;
2802 Операция — ++i
2804 Цикл — for (int j = 0; j < size; ++j)
2806   Вызывает CGLTF_CHECK_KEY(tokens[i])
2808   Если (cgltf_json_strcmp(tokens + i, json_chunk, "attributes") == 0)
2810     Записывает в i значение cgltf_parse_json_attribute_list(options, tokens, i + 1, json_chunk, &out_mesh_gpu_instancing->attributes, &out_mesh_gpu_instancing->attributes_count)
2812   Иначе
2812     Если (cgltf_json_strcmp(tokens + i, json_chunk, "bufferView") == 0)
2814       Операция — ++i
2815       Записывает в out_mesh_gpu_instancing->buffer_view значение CGLTF_PTRINDEX(cgltf_buffer_view, cgltf_json_to_int(tokens + i, json_chunk))
2816       Операция — ++i
2819   Если (i < 0)
2821     Возвращает i
2825 Возвращает i
```

<a id="sym-1838066"></a>

## cgltf_parse_json_material_mapping_data

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2828 · function

```
int cgltf_parse_json_material_mapping_data(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_material_mapping * out_mappings,cgltf_size * offset)
```

AST · строки 2828–2906

```
2830 Операция — (void)options
2831 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_ARRAY)
2833 Объявляет — int size = tokens[i].size;
2834 Операция — ++i
2836 Цикл — for (int j = 0; j < size; ++j)
2838   Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2840   Объявляет — int obj_size = tokens[i].size;
2841   Операция — ++i
2843   Объявляет — int material = -1;
2844   Объявляет — int variants_tok = -1;
2845   Объявляет — cgltf_extras extras = {0, 0};
2847   Цикл — for (int k = 0; k < obj_size; ++k)
2849     Вызывает CGLTF_CHECK_KEY(tokens[i])
2851     Если (cgltf_json_strcmp(tokens + i, json_chunk, "material") == 0)
2853       Операция — ++i
2854       Записывает в material значение cgltf_json_to_int(tokens + i, json_chunk)
2855       Операция — ++i
2857     Иначе
2857       Если (cgltf_json_strcmp(tokens + i, json_chunk, "variants") == 0)
2859         Записывает в variants_tok значение i+1
2860         Вызывает CGLTF_CHECK_TOKTYPE(tokens[variants_tok], JSMN_ARRAY)
2862         Записывает в i значение cgltf_skip_json(tokens, i+1)
2864       Иначе
2864         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
2866           Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &extras)
2868         Иначе
2870           Записывает в i значение cgltf_skip_json(tokens, i+1)
2873     Если (i < 0)
2875       Возвращает i
2879   Если (material < 0 || variants_tok < 0)
2881     Возвращает CGLTF_ERROR_JSON
2884   Если (out_mappings)
2886     Цикл — for (int k = 0; k < tokens[variants_tok].size; ++k)
2888       Объявляет — int variant = cgltf_json_to_int(&tokens[variants_tok + 1 + k], json_chunk);
2889       Если (variant < 0)
2890         Возвращает variant
2892       Записывает в out_mappings[*offset].material значение CGLTF_PTRINDEX(cgltf_material, material)
2893       Записывает в out_mappings[*offset].variant значение variant
2894       Записывает в out_mappings[*offset].extras значение extras
2896       Операция — (*offset)++
2899   Иначе
2901     Обновляет (*offset) операцией += с tokens[variants_tok].size
2905 Возвращает i
```

<a id="sym-1838067"></a>

## cgltf_parse_json_material_mappings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2908 · function

```
int cgltf_parse_json_material_mappings(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_primitive * out_prim)
```

AST · строки 2908–2951

```
2910 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2912 Объявляет — int size = tokens[i].size;
2913 Операция — ++i
2915 Цикл — for (int j = 0; j < size; ++j)
2917   Вызывает CGLTF_CHECK_KEY(tokens[i])
2919   Если (cgltf_json_strcmp(tokens + i, json_chunk, "mappings") == 0)
2921     Если (out_prim->mappings)
2923       Возвращает CGLTF_ERROR_JSON
2926     Объявляет — cgltf_size mappings_offset = 0;
2927     Объявляет — int k = cgltf_parse_json_material_mapping_data(options, tokens, i + 1, json_chunk, NULL, &mappings_offset);
2928     Если (k < 0)
2930       Возвращает k
2933     Записывает в out_prim->mappings_count значение mappings_offset
2934     Записывает в out_prim->mappings значение (cgltf_material_mapping*)cgltf_calloc(options, sizeof(cgltf_material_mapping), out_prim->mappings_count)
2936     Записывает в mappings_offset значение 0
2937     Записывает в i значение cgltf_parse_json_material_mapping_data(options, tokens, i + 1, json_chunk, out_prim->mappings, &mappings_offset)
2939   Иначе
2941     Записывает в i значение cgltf_skip_json(tokens, i+1)
2944   Если (i < 0)
2946     Возвращает i
2950 Возвращает i
```

<a id="sym-1838068"></a>

## cgltf_parse_json_primitive

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 2953 · function

```
int cgltf_parse_json_primitive(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_primitive * out_prim)
```

AST · строки 2953–3067

```
2955 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
2957 Записывает в out_prim->type значение cgltf_primitive_type_triangles
2959 Объявляет — int size = tokens[i].size;
2960 Операция — ++i
2962 Цикл — for (int j = 0; j < size; ++j)
2964   Вызывает CGLTF_CHECK_KEY(tokens[i])
2966   Если (cgltf_json_strcmp(tokens+i, json_chunk, "mode") == 0)
2968     Операция — ++i
2969     Записывает в out_prim->type значение (cgltf_primitive_type) cgltf_json_to_int(tokens+i, json_chunk)
2972     Операция — ++i
2974   Иначе
2974     Если (cgltf_json_strcmp(tokens+i, json_chunk, "indices") == 0)
2976       Операция — ++i
2977       Записывает в out_prim->indices значение CGLTF_PTRINDEX(cgltf_accessor, cgltf_json_to_int(tokens + i, json_chunk))
2978       Операция — ++i
2980     Иначе
2980       Если (cgltf_json_strcmp(tokens+i, json_chunk, "material") == 0)
2982         Операция — ++i
2983         Записывает в out_prim->material значение CGLTF_PTRINDEX(cgltf_material, cgltf_json_to_int(tokens + i, json_chunk))
2984         Операция — ++i
2986       Иначе
2986         Если (cgltf_json_strcmp(tokens+i, json_chunk, "attributes") == 0)
2988           Записывает в i значение cgltf_parse_json_attribute_list(options, tokens, i + 1, json_chunk, &out_prim->attributes, &out_prim->attributes_count)
2990         Иначе
2990           Если (cgltf_json_strcmp(tokens+i, json_chunk, "targets") == 0)
2992             Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_morph_target), (void**)&out_prim->targets, &out_prim->targets_count)
2993             Если (i < 0)
2995               Возвращает i
2998             Цикл — for (cgltf_size k = 0; k < out_prim->targets_count; ++k)
3000               Записывает в i значение cgltf_parse_json_attribute_list(options, tokens, i, json_chunk, &out_prim->targets[k].attributes, &out_prim->targets[k].attributes_count)
3001               Если (i < 0)
3003                 Возвращает i
3007           Иначе
3007             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3009               Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_prim->extras)
3011             Иначе
3011               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3013                 Операция — ++i
3015                 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3016                 Если (out_prim->extensions)
3018                   Возвращает CGLTF_ERROR_JSON
3021                 Объявляет — int extensions_size = tokens[i].size;
3022                 Записывает в out_prim->extensions_count значение 0
3023                 Записывает в out_prim->extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
3025                 Если (!out_prim->extensions)
3027                   Возвращает CGLTF_ERROR_NOMEM
3030                 Операция — ++i
3031                 Цикл — for (int k = 0; k < extensions_size; ++k)
3033                   Вызывает CGLTF_CHECK_KEY(tokens[i])
3035                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_draco_mesh_compression") == 0)
3037                     Записывает в out_prim->has_draco_mesh_compression значение 1
3038                     Записывает в i значение cgltf_parse_json_draco_mesh_compression(options, tokens, i + 1, json_chunk, &out_prim->draco_mesh_compression)
3040                   Иначе
3040                     Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_variants") == 0)
3042                       Записывает в i значение cgltf_parse_json_material_mappings(options, tokens, i + 1, json_chunk, out_prim)
3044                     Иначе
3046                       Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_prim->extensions[out_prim->extensions_count++]))
3049                   Если (i < 0)
3051                     Возвращает i
3055               Иначе
3057                 Записывает в i значение cgltf_skip_json(tokens, i+1)
3060   Если (i < 0)
3062     Возвращает i
3066 Возвращает i
```

<a id="sym-1838069"></a>

## cgltf_parse_json_mesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3069 · function

```
int cgltf_parse_json_mesh(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_mesh * out_mesh)
```

AST · строки 3069–3163

```
3071 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3073 Объявляет — int size = tokens[i].size;
3074 Операция — ++i
3076 Цикл — for (int j = 0; j < size; ++j)
3078   Вызывает CGLTF_CHECK_KEY(tokens[i])
3080   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
3082     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_mesh->name)
3084   Иначе
3084     Если (cgltf_json_strcmp(tokens+i, json_chunk, "primitives") == 0)
3086       Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_primitive), (void**)&out_mesh->primitives, &out_mesh->primitives_count)
3087       Если (i < 0)
3089         Возвращает i
3092       Цикл — for (cgltf_size prim_index = 0; prim_index < out_mesh->primitives_count; ++prim_index)
3094         Записывает в i значение cgltf_parse_json_primitive(options, tokens, i, json_chunk, &out_mesh->primitives[prim_index])
3095         Если (i < 0)
3097           Возвращает i
3101     Иначе
3101       Если (cgltf_json_strcmp(tokens + i, json_chunk, "weights") == 0)
3103         Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_float), (void**)&out_mesh->weights, &out_mesh->weights_count)
3104         Если (i < 0)
3106           Возвращает i
3109         Записывает в i значение cgltf_parse_json_float_array(tokens, i - 1, json_chunk, out_mesh->weights, (int)out_mesh->weights_count)
3111       Иначе
3111         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3113           Операция — ++i
3115           Записывает в out_mesh->extras.start_offset значение tokens[i].start
3116           Записывает в out_mesh->extras.end_offset значение tokens[i].end
3118           Если (tokens[i].type == JSMN_OBJECT)
3120             Объявляет — int extras_size = tokens[i].size;
3121             Операция — ++i
3123             Цикл — for (int k = 0; k < extras_size; ++k)
3125               Вызывает CGLTF_CHECK_KEY(tokens[i])
3127               Если (cgltf_json_strcmp(tokens+i, json_chunk, "targetNames") == 0 && tokens[i+1].type == JSMN_ARRAY)
3129                 Записывает в i значение cgltf_parse_json_string_array(options, tokens, i + 1, json_chunk, &out_mesh->target_names, &out_mesh->target_names_count)
3131               Иначе
3133                 Записывает в i значение cgltf_skip_json(tokens, i+1)
3136               Если (i < 0)
3138                 Возвращает i
3142           Иначе
3144             Записывает в i значение cgltf_skip_json(tokens, i)
3147         Иначе
3147           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3149             Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_mesh->extensions_count, &out_mesh->extensions)
3151           Иначе
3153             Записывает в i значение cgltf_skip_json(tokens, i+1)
3156   Если (i < 0)
3158     Возвращает i
3162 Возвращает i
```

<a id="sym-1838070"></a>

## cgltf_parse_json_meshes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3165 · function

```
int cgltf_parse_json_meshes(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 3165–3182

```
3167 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_mesh), (void**)&out_data->meshes, &out_data->meshes_count)
3168 Если (i < 0)
3170   Возвращает i
3173 Цикл — for (cgltf_size j = 0; j < out_data->meshes_count; ++j)
3175   Записывает в i значение cgltf_parse_json_mesh(options, tokens, i, json_chunk, &out_data->meshes[j])
3176   Если (i < 0)
3178     Возвращает i
3181 Возвращает i
```

<a id="sym-1838071"></a>

## cgltf_json_to_component_type

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3184 · function

```
cgltf_component_type cgltf_json_to_component_type(jsmntok_t const * tok,const uint8_t * json_chunk)
```

AST · строки 3184–3205

```
3186 Объявляет — int type = cgltf_json_to_int(tok, json_chunk);
3188 Выбор ветви — switch (type)
3190   Ветка 5120
3191     Возвращает cgltf_component_type_r_8
3192   Ветка 5121
3193     Возвращает cgltf_component_type_r_8u
3194   Ветка 5122
3195     Возвращает cgltf_component_type_r_16
3196   Ветка 5123
3197     Возвращает cgltf_component_type_r_16u
3198   Ветка 5125
3199     Возвращает cgltf_component_type_r_32u
3200   Ветка 5126
3201     Возвращает cgltf_component_type_r_32f
3202   Ветка default
3203     Возвращает cgltf_component_type_invalid
```

<a id="sym-1838072"></a>

## cgltf_parse_json_accessor_sparse

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3207 · function

```
int cgltf_parse_json_accessor_sparse(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_accessor_sparse * out_sparse)
```

AST · строки 3207–3336

```
3209 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3211 Объявляет — int size = tokens[i].size;
3212 Операция — ++i
3214 Цикл — for (int j = 0; j < size; ++j)
3216   Вызывает CGLTF_CHECK_KEY(tokens[i])
3218   Если (cgltf_json_strcmp(tokens+i, json_chunk, "count") == 0)
3220     Операция — ++i
3221     Записывает в out_sparse->count значение cgltf_json_to_int(tokens + i, json_chunk)
3222     Операция — ++i
3224   Иначе
3224     Если (cgltf_json_strcmp(tokens+i, json_chunk, "indices") == 0)
3226       Операция — ++i
3227       Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3229       Объявляет — int indices_size = tokens[i].size;
3230       Операция — ++i
3232       Цикл — for (int k = 0; k < indices_size; ++k)
3234         Вызывает CGLTF_CHECK_KEY(tokens[i])
3236         Если (cgltf_json_strcmp(tokens+i, json_chunk, "bufferView") == 0)
3238           Операция — ++i
3239           Записывает в out_sparse->indices_buffer_view значение CGLTF_PTRINDEX(cgltf_buffer_view, cgltf_json_to_int(tokens + i, json_chunk))
3240           Операция — ++i
3242         Иначе
3242           Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteOffset") == 0)
3244             Операция — ++i
3245             Записывает в out_sparse->indices_byte_offset значение cgltf_json_to_size(tokens + i, json_chunk)
3246             Операция — ++i
3248           Иначе
3248             Если (cgltf_json_strcmp(tokens+i, json_chunk, "componentType") == 0)
3250               Операция — ++i
3251               Записывает в out_sparse->indices_component_type значение cgltf_json_to_component_type(tokens + i, json_chunk)
3252               Операция — ++i
3254             Иначе
3254               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3256                 Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_sparse->indices_extras)
3258               Иначе
3258                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3260                   Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_sparse->indices_extensions_count, &out_sparse->indices_extensions)
3262                 Иначе
3264                   Записывает в i значение cgltf_skip_json(tokens, i+1)
3267         Если (i < 0)
3269           Возвращает i
3273     Иначе
3273       Если (cgltf_json_strcmp(tokens+i, json_chunk, "values") == 0)
3275         Операция — ++i
3276         Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3278         Объявляет — int values_size = tokens[i].size;
3279         Операция — ++i
3281         Цикл — for (int k = 0; k < values_size; ++k)
3283           Вызывает CGLTF_CHECK_KEY(tokens[i])
3285           Если (cgltf_json_strcmp(tokens+i, json_chunk, "bufferView") == 0)
3287             Операция — ++i
3288             Записывает в out_sparse->values_buffer_view значение CGLTF_PTRINDEX(cgltf_buffer_view, cgltf_json_to_int(tokens + i, json_chunk))
3289             Операция — ++i
3291           Иначе
3291             Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteOffset") == 0)
3293               Операция — ++i
3294               Записывает в out_sparse->values_byte_offset значение cgltf_json_to_size(tokens + i, json_chunk)
3295               Операция — ++i
3297             Иначе
3297               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3299                 Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_sparse->values_extras)
3301               Иначе
3301                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3303                   Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_sparse->values_extensions_count, &out_sparse->values_extensions)
3305                 Иначе
3307                   Записывает в i значение cgltf_skip_json(tokens, i+1)
3310           Если (i < 0)
3312             Возвращает i
3316       Иначе
3316         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3318           Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_sparse->extras)
3320         Иначе
3320           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3322             Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_sparse->extensions_count, &out_sparse->extensions)
3324           Иначе
3326             Записывает в i значение cgltf_skip_json(tokens, i+1)
3329   Если (i < 0)
3331     Возвращает i
3335 Возвращает i
```

<a id="sym-1838073"></a>

## cgltf_parse_json_accessor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3338 · function

```
int cgltf_parse_json_accessor(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_accessor * out_accessor)
```

AST · строки 3338–3459

```
3340 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3342 Объявляет — int size = tokens[i].size;
3343 Операция — ++i
3345 Цикл — for (int j = 0; j < size; ++j)
3347   Вызывает CGLTF_CHECK_KEY(tokens[i])
3349   Если (cgltf_json_strcmp(tokens + i, json_chunk, "name") == 0)
3351     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_accessor->name)
3353   Иначе
3353     Если (cgltf_json_strcmp(tokens+i, json_chunk, "bufferView") == 0)
3355       Операция — ++i
3356       Записывает в out_accessor->buffer_view значение CGLTF_PTRINDEX(cgltf_buffer_view, cgltf_json_to_int(tokens + i, json_chunk))
3357       Операция — ++i
3359     Иначе
3359       Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteOffset") == 0)
3361         Операция — ++i
3362         Записывает в out_accessor->offset значение cgltf_json_to_size(tokens+i, json_chunk)
3364         Операция — ++i
3366       Иначе
3366         Если (cgltf_json_strcmp(tokens+i, json_chunk, "componentType") == 0)
3368           Операция — ++i
3369           Записывает в out_accessor->component_type значение cgltf_json_to_component_type(tokens + i, json_chunk)
3370           Операция — ++i
3372         Иначе
3372           Если (cgltf_json_strcmp(tokens+i, json_chunk, "normalized") == 0)
3374             Операция — ++i
3375             Записывает в out_accessor->normalized значение cgltf_json_to_bool(tokens+i, json_chunk)
3376             Операция — ++i
3378           Иначе
3378             Если (cgltf_json_strcmp(tokens+i, json_chunk, "count") == 0)
3380               Операция — ++i
3381               Записывает в out_accessor->count значение cgltf_json_to_int(tokens+i, json_chunk)
3383               Операция — ++i
3385             Иначе
3385               Если (cgltf_json_strcmp(tokens+i, json_chunk, "type") == 0)
3387                 Операция — ++i
3388                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "SCALAR") == 0)
3390                   Записывает в out_accessor->type значение cgltf_type_scalar
3392                 Иначе
3392                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "VEC2") == 0)
3394                     Записывает в out_accessor->type значение cgltf_type_vec2
3396                   Иначе
3396                     Если (cgltf_json_strcmp(tokens+i, json_chunk, "VEC3") == 0)
3398                       Записывает в out_accessor->type значение cgltf_type_vec3
3400                     Иначе
3400                       Если (cgltf_json_strcmp(tokens+i, json_chunk, "VEC4") == 0)
3402                         Записывает в out_accessor->type значение cgltf_type_vec4
3404                       Иначе
3404                         Если (cgltf_json_strcmp(tokens+i, json_chunk, "MAT2") == 0)
3406                           Записывает в out_accessor->type значение cgltf_type_mat2
3408                         Иначе
3408                           Если (cgltf_json_strcmp(tokens+i, json_chunk, "MAT3") == 0)
3410                             Записывает в out_accessor->type значение cgltf_type_mat3
3412                           Иначе
3412                             Если (cgltf_json_strcmp(tokens+i, json_chunk, "MAT4") == 0)
3414                               Записывает в out_accessor->type значение cgltf_type_mat4
3416                 Операция — ++i
3418               Иначе
3418                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "min") == 0)
3420                   Операция — ++i
3421                   Записывает в out_accessor->has_min значение 1
3423                   Объявляет — int min_size = tokens[i].size > 16 ? 16 : tokens[i].size;
3424                   Записывает в i значение cgltf_parse_json_float_array(tokens, i, json_chunk, out_accessor->min, min_size)
3426                 Иначе
3426                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "max") == 0)
3428                     Операция — ++i
3429                     Записывает в out_accessor->has_max значение 1
3431                     Объявляет — int max_size = tokens[i].size > 16 ? 16 : tokens[i].size;
3432                     Записывает в i значение cgltf_parse_json_float_array(tokens, i, json_chunk, out_accessor->max, max_size)
3434                   Иначе
3434                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "sparse") == 0)
3436                       Записывает в out_accessor->is_sparse значение 1
3437                       Записывает в i значение cgltf_parse_json_accessor_sparse(options, tokens, i + 1, json_chunk, &out_accessor->sparse)
3439                     Иначе
3439                       Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3441                         Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_accessor->extras)
3443                       Иначе
3443                         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3445                           Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_accessor->extensions_count, &out_accessor->extensions)
3447                         Иначе
3449                           Записывает в i значение cgltf_skip_json(tokens, i+1)
3452   Если (i < 0)
3454     Возвращает i
3458 Возвращает i
```

<a id="sym-1838074"></a>

## cgltf_parse_json_texture_transform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3461 · function

```
int cgltf_parse_json_texture_transform(jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_texture_transform * out_texture_transform)
```

AST · строки 3461–3505

```
3463 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3465 Объявляет — int size = tokens[i].size;
3466 Операция — ++i
3468 Цикл — for (int j = 0; j < size; ++j)
3470   Вызывает CGLTF_CHECK_KEY(tokens[i])
3472   Если (cgltf_json_strcmp(tokens + i, json_chunk, "offset") == 0)
3474     Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_texture_transform->offset, 2)
3476   Иначе
3476     Если (cgltf_json_strcmp(tokens + i, json_chunk, "rotation") == 0)
3478       Операция — ++i
3479       Записывает в out_texture_transform->rotation значение cgltf_json_to_float(tokens + i, json_chunk)
3480       Операция — ++i
3482     Иначе
3482       Если (cgltf_json_strcmp(tokens + i, json_chunk, "scale") == 0)
3484         Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_texture_transform->scale, 2)
3486       Иначе
3486         Если (cgltf_json_strcmp(tokens + i, json_chunk, "texCoord") == 0)
3488           Операция — ++i
3489           Записывает в out_texture_transform->has_texcoord значение 1
3490           Записывает в out_texture_transform->texcoord значение cgltf_json_to_int(tokens + i, json_chunk)
3491           Операция — ++i
3493         Иначе
3495           Записывает в i значение cgltf_skip_json(tokens, i + 1)
3498   Если (i < 0)
3500     Возвращает i
3504 Возвращает i
```

<a id="sym-1838075"></a>

## cgltf_parse_json_texture_view

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3507 · function

```
int cgltf_parse_json_texture_view(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_texture_view * out_texture_view)
```

AST · строки 3507–3602

```
3509 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3511 Записывает в out_texture_view->scale значение 1.0f
3512 Вызывает cgltf_fill_float_array(out_texture_view->transform.scale, 2, 1.0f)
3514 Объявляет — int size = tokens[i].size;
3515 Операция — ++i
3517 Цикл — for (int j = 0; j < size; ++j)
3519   Вызывает CGLTF_CHECK_KEY(tokens[i])
3521   Если (cgltf_json_strcmp(tokens + i, json_chunk, "index") == 0)
3523     Операция — ++i
3524     Записывает в out_texture_view->texture значение CGLTF_PTRINDEX(cgltf_texture, cgltf_json_to_int(tokens + i, json_chunk))
3525     Операция — ++i
3527   Иначе
3527     Если (cgltf_json_strcmp(tokens + i, json_chunk, "texCoord") == 0)
3529       Операция — ++i
3530       Записывает в out_texture_view->texcoord значение cgltf_json_to_int(tokens + i, json_chunk)
3531       Операция — ++i
3533     Иначе
3533       Если (cgltf_json_strcmp(tokens + i, json_chunk, "scale") == 0)
3535         Операция — ++i
3536         Записывает в out_texture_view->scale значение cgltf_json_to_float(tokens + i, json_chunk)
3537         Операция — ++i
3539       Иначе
3539         Если (cgltf_json_strcmp(tokens + i, json_chunk, "strength") == 0)
3541           Операция — ++i
3542           Записывает в out_texture_view->scale значение cgltf_json_to_float(tokens + i, json_chunk)
3543           Операция — ++i
3545         Иначе
3545           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3547             Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_texture_view->extras)
3549           Иначе
3549             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
3551               Операция — ++i
3553               Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3554               Если (out_texture_view->extensions)
3556                 Возвращает CGLTF_ERROR_JSON
3559               Объявляет — int extensions_size = tokens[i].size;
3560               Записывает в out_texture_view->extensions_count значение 0
3561               Записывает в out_texture_view->extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
3563               Если (!out_texture_view->extensions)
3565                 Возвращает CGLTF_ERROR_NOMEM
3568               Операция — ++i
3570               Цикл — for (int k = 0; k < extensions_size; ++k)
3572                 Вызывает CGLTF_CHECK_KEY(tokens[i])
3574                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_texture_transform") == 0)
3576                   Записывает в out_texture_view->has_transform значение 1
3577                   Записывает в i значение cgltf_parse_json_texture_transform(tokens, i + 1, json_chunk, &out_texture_view->transform)
3579                 Иначе
3581                   Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_texture_view->extensions[out_texture_view->extensions_count++]))
3584                 Если (i < 0)
3586                   Возвращает i
3590             Иначе
3592               Записывает в i значение cgltf_skip_json(tokens, i + 1)
3595   Если (i < 0)
3597     Возвращает i
3601 Возвращает i
```

<a id="sym-1838076"></a>

## cgltf_parse_json_pbr_metallic_roughness

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3604 · function

```
int cgltf_parse_json_pbr_metallic_roughness(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_pbr_metallic_roughness * out_pbr)
```

AST · строки 3604–3659

```
3606 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3608 Объявляет — int size = tokens[i].size;
3609 Операция — ++i
3611 Цикл — for (int j = 0; j < size; ++j)
3613   Вызывает CGLTF_CHECK_KEY(tokens[i])
3615   Если (cgltf_json_strcmp(tokens+i, json_chunk, "metallicFactor") == 0)
3617     Операция — ++i
3618     Записывает в out_pbr->metallic_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3620     Операция — ++i
3622   Иначе
3622     Если (cgltf_json_strcmp(tokens+i, json_chunk, "roughnessFactor") == 0)
3624       Операция — ++i
3625       Записывает в out_pbr->roughness_factor значение cgltf_json_to_float(tokens+i, json_chunk)
3627       Операция — ++i
3629     Иначе
3629       Если (cgltf_json_strcmp(tokens+i, json_chunk, "baseColorFactor") == 0)
3631         Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_pbr->base_color_factor, 4)
3633       Иначе
3633         Если (cgltf_json_strcmp(tokens+i, json_chunk, "baseColorTexture") == 0)
3635           Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_pbr->base_color_texture)
3638         Иначе
3638           Если (cgltf_json_strcmp(tokens + i, json_chunk, "metallicRoughnessTexture") == 0)
3640             Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_pbr->metallic_roughness_texture)
3643           Иначе
3643             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
3645               Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_pbr->extras)
3647             Иначе
3649               Записывает в i значение cgltf_skip_json(tokens, i+1)
3652   Если (i < 0)
3654     Возвращает i
3658 Возвращает i
```

<a id="sym-1838077"></a>

## cgltf_parse_json_pbr_specular_glossiness

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3661 · function

```
int cgltf_parse_json_pbr_specular_glossiness(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_pbr_specular_glossiness * out_pbr)
```

AST · строки 3661–3705

```
3663 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3664 Объявляет — int size = tokens[i].size;
3665 Операция — ++i
3667 Цикл — for (int j = 0; j < size; ++j)
3669   Вызывает CGLTF_CHECK_KEY(tokens[i])
3671   Если (cgltf_json_strcmp(tokens+i, json_chunk, "diffuseFactor") == 0)
3673     Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_pbr->diffuse_factor, 4)
3675   Иначе
3675     Если (cgltf_json_strcmp(tokens+i, json_chunk, "specularFactor") == 0)
3677       Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_pbr->specular_factor, 3)
3679     Иначе
3679       Если (cgltf_json_strcmp(tokens+i, json_chunk, "glossinessFactor") == 0)
3681         Операция — ++i
3682         Записывает в out_pbr->glossiness_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3683         Операция — ++i
3685       Иначе
3685         Если (cgltf_json_strcmp(tokens+i, json_chunk, "diffuseTexture") == 0)
3687           Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_pbr->diffuse_texture)
3689         Иначе
3689           Если (cgltf_json_strcmp(tokens+i, json_chunk, "specularGlossinessTexture") == 0)
3691             Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_pbr->specular_glossiness_texture)
3693           Иначе
3695             Записывает в i значение cgltf_skip_json(tokens, i+1)
3698   Если (i < 0)
3700     Возвращает i
3704 Возвращает i
```

<a id="sym-1838078"></a>

## cgltf_parse_json_clearcoat

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3707 · function

```
int cgltf_parse_json_clearcoat(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_clearcoat * out_clearcoat)
```

AST · строки 3707–3753

```
3709 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3710 Объявляет — int size = tokens[i].size;
3711 Операция — ++i
3713 Цикл — for (int j = 0; j < size; ++j)
3715   Вызывает CGLTF_CHECK_KEY(tokens[i])
3717   Если (cgltf_json_strcmp(tokens+i, json_chunk, "clearcoatFactor") == 0)
3719     Операция — ++i
3720     Записывает в out_clearcoat->clearcoat_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3721     Операция — ++i
3723   Иначе
3723     Если (cgltf_json_strcmp(tokens+i, json_chunk, "clearcoatRoughnessFactor") == 0)
3725       Операция — ++i
3726       Записывает в out_clearcoat->clearcoat_roughness_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3727       Операция — ++i
3729     Иначе
3729       Если (cgltf_json_strcmp(tokens+i, json_chunk, "clearcoatTexture") == 0)
3731         Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_clearcoat->clearcoat_texture)
3733       Иначе
3733         Если (cgltf_json_strcmp(tokens+i, json_chunk, "clearcoatRoughnessTexture") == 0)
3735           Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_clearcoat->clearcoat_roughness_texture)
3737         Иначе
3737           Если (cgltf_json_strcmp(tokens+i, json_chunk, "clearcoatNormalTexture") == 0)
3739             Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_clearcoat->clearcoat_normal_texture)
3741           Иначе
3743             Записывает в i значение cgltf_skip_json(tokens, i+1)
3746   Если (i < 0)
3748     Возвращает i
3752 Возвращает i
```

<a id="sym-1838079"></a>

## cgltf_parse_json_ior

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3755 · function

```
int cgltf_parse_json_ior(jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_ior * out_ior)
```

AST · строки 3755–3786

```
3757 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3758 Объявляет — int size = tokens[i].size;
3759 Операция — ++i
3762 Записывает в out_ior->ior значение 1.5f
3764 Цикл — for (int j = 0; j < size; ++j)
3766   Вызывает CGLTF_CHECK_KEY(tokens[i])
3768   Если (cgltf_json_strcmp(tokens+i, json_chunk, "ior") == 0)
3770     Операция — ++i
3771     Записывает в out_ior->ior значение cgltf_json_to_float(tokens + i, json_chunk)
3772     Операция — ++i
3774   Иначе
3776     Записывает в i значение cgltf_skip_json(tokens, i+1)
3779   Если (i < 0)
3781     Возвращает i
3785 Возвращает i
```

<a id="sym-1838080"></a>

## cgltf_parse_json_specular

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3788 · function

```
int cgltf_parse_json_specular(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_specular * out_specular)
```

AST · строки 3788–3832

```
3790 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3791 Объявляет — int size = tokens[i].size;
3792 Операция — ++i
3795 Записывает в out_specular->specular_factor значение 1.0f
3796 Вызывает cgltf_fill_float_array(out_specular->specular_color_factor, 3, 1.0f)
3798 Цикл — for (int j = 0; j < size; ++j)
3800   Вызывает CGLTF_CHECK_KEY(tokens[i])
3802   Если (cgltf_json_strcmp(tokens+i, json_chunk, "specularFactor") == 0)
3804     Операция — ++i
3805     Записывает в out_specular->specular_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3806     Операция — ++i
3808   Иначе
3808     Если (cgltf_json_strcmp(tokens+i, json_chunk, "specularColorFactor") == 0)
3810       Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_specular->specular_color_factor, 3)
3812     Иначе
3812       Если (cgltf_json_strcmp(tokens+i, json_chunk, "specularTexture") == 0)
3814         Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_specular->specular_texture)
3816       Иначе
3816         Если (cgltf_json_strcmp(tokens + i, json_chunk, "specularColorTexture") == 0)
3818           Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_specular->specular_color_texture)
3820         Иначе
3822           Записывает в i значение cgltf_skip_json(tokens, i+1)
3825   Если (i < 0)
3827     Возвращает i
3831 Возвращает i
```

<a id="sym-1838081"></a>

## cgltf_parse_json_transmission

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3834 · function

```
int cgltf_parse_json_transmission(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_transmission * out_transmission)
```

AST · строки 3834–3866

```
3836 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3837 Объявляет — int size = tokens[i].size;
3838 Операция — ++i
3840 Цикл — for (int j = 0; j < size; ++j)
3842   Вызывает CGLTF_CHECK_KEY(tokens[i])
3844   Если (cgltf_json_strcmp(tokens+i, json_chunk, "transmissionFactor") == 0)
3846     Операция — ++i
3847     Записывает в out_transmission->transmission_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3848     Операция — ++i
3850   Иначе
3850     Если (cgltf_json_strcmp(tokens+i, json_chunk, "transmissionTexture") == 0)
3852       Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_transmission->transmission_texture)
3854     Иначе
3856       Записывает в i значение cgltf_skip_json(tokens, i+1)
3859   Если (i < 0)
3861     Возвращает i
3865 Возвращает i
```

<a id="sym-1838082"></a>

## cgltf_parse_json_volume

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3868 · function

```
int cgltf_parse_json_volume(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_volume * out_volume)
```

AST · строки 3868–3910

```
3870 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3871 Объявляет — int size = tokens[i].size;
3872 Операция — ++i
3874 Цикл — for (int j = 0; j < size; ++j)
3876   Вызывает CGLTF_CHECK_KEY(tokens[i])
3878   Если (cgltf_json_strcmp(tokens + i, json_chunk, "thicknessFactor") == 0)
3880     Операция — ++i
3881     Записывает в out_volume->thickness_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3882     Операция — ++i
3884   Иначе
3884     Если (cgltf_json_strcmp(tokens + i, json_chunk, "thicknessTexture") == 0)
3886       Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_volume->thickness_texture)
3888     Иначе
3888       Если (cgltf_json_strcmp(tokens + i, json_chunk, "attenuationColor") == 0)
3890         Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_volume->attenuation_color, 3)
3892       Иначе
3892         Если (cgltf_json_strcmp(tokens + i, json_chunk, "attenuationDistance") == 0)
3894           Операция — ++i
3895           Записывает в out_volume->attenuation_distance значение cgltf_json_to_float(tokens + i, json_chunk)
3896           Операция — ++i
3898         Иначе
3900           Записывает в i значение cgltf_skip_json(tokens, i + 1)
3903   Если (i < 0)
3905     Возвращает i
3909 Возвращает i
```

<a id="sym-1838083"></a>

## cgltf_parse_json_sheen

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3912 · function

```
int cgltf_parse_json_sheen(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_sheen * out_sheen)
```

AST · строки 3912–3952

```
3914 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3915 Объявляет — int size = tokens[i].size;
3916 Операция — ++i
3918 Цикл — for (int j = 0; j < size; ++j)
3920   Вызывает CGLTF_CHECK_KEY(tokens[i])
3922   Если (cgltf_json_strcmp(tokens+i, json_chunk, "sheenColorFactor") == 0)
3924     Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_sheen->sheen_color_factor, 3)
3926   Иначе
3926     Если (cgltf_json_strcmp(tokens+i, json_chunk, "sheenColorTexture") == 0)
3928       Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_sheen->sheen_color_texture)
3930     Иначе
3930       Если (cgltf_json_strcmp(tokens+i, json_chunk, "sheenRoughnessFactor") == 0)
3932         Операция — ++i
3933         Записывает в out_sheen->sheen_roughness_factor значение cgltf_json_to_float(tokens + i, json_chunk)
3934         Операция — ++i
3936       Иначе
3936         Если (cgltf_json_strcmp(tokens+i, json_chunk, "sheenRoughnessTexture") == 0)
3938           Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_sheen->sheen_roughness_texture)
3940         Иначе
3942           Записывает в i значение cgltf_skip_json(tokens, i+1)
3945   Если (i < 0)
3947     Возвращает i
3951 Возвращает i
```

<a id="sym-1838084"></a>

## cgltf_parse_json_emissive_strength

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3954 · function

```
int cgltf_parse_json_emissive_strength(jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_emissive_strength * out_emissive_strength)
```

AST · строки 3954–3985

```
3956 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3957 Объявляет — int size = tokens[i].size;
3958 Операция — ++i
3961 Записывает в out_emissive_strength->emissive_strength значение 1.f
3963 Цикл — for (int j = 0; j < size; ++j)
3965   Вызывает CGLTF_CHECK_KEY(tokens[i])
3967   Если (cgltf_json_strcmp(tokens + i, json_chunk, "emissiveStrength") == 0)
3969     Операция — ++i
3970     Записывает в out_emissive_strength->emissive_strength значение cgltf_json_to_float(tokens + i, json_chunk)
3971     Операция — ++i
3973   Иначе
3975     Записывает в i значение cgltf_skip_json(tokens, i + 1)
3978   Если (i < 0)
3980     Возвращает i
3984 Возвращает i
```

<a id="sym-1838085"></a>

## cgltf_parse_json_iridescence

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 3987 · function

```
int cgltf_parse_json_iridescence(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_iridescence * out_iridescence)
```

AST · строки 3987–4046

```
3989 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
3990 Объявляет — int size = tokens[i].size;
3991 Операция — ++i
3994 Записывает в out_iridescence->iridescence_ior значение 1.3f
3995 Записывает в out_iridescence->iridescence_thickness_min значение 100.f
3996 Записывает в out_iridescence->iridescence_thickness_max значение 400.f
3998 Цикл — for (int j = 0; j < size; ++j)
4000   Вызывает CGLTF_CHECK_KEY(tokens[i])
4002   Если (cgltf_json_strcmp(tokens + i, json_chunk, "iridescenceFactor") == 0)
4004     Операция — ++i
4005     Записывает в out_iridescence->iridescence_factor значение cgltf_json_to_float(tokens + i, json_chunk)
4006     Операция — ++i
4008   Иначе
4008     Если (cgltf_json_strcmp(tokens + i, json_chunk, "iridescenceTexture") == 0)
4010       Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_iridescence->iridescence_texture)
4012     Иначе
4012       Если (cgltf_json_strcmp(tokens + i, json_chunk, "iridescenceIor") == 0)
4014         Операция — ++i
4015         Записывает в out_iridescence->iridescence_ior значение cgltf_json_to_float(tokens + i, json_chunk)
4016         Операция — ++i
4018       Иначе
4018         Если (cgltf_json_strcmp(tokens + i, json_chunk, "iridescenceThicknessMinimum") == 0)
4020           Операция — ++i
4021           Записывает в out_iridescence->iridescence_thickness_min значение cgltf_json_to_float(tokens + i, json_chunk)
4022           Операция — ++i
4024         Иначе
4024           Если (cgltf_json_strcmp(tokens + i, json_chunk, "iridescenceThicknessMaximum") == 0)
4026             Операция — ++i
4027             Записывает в out_iridescence->iridescence_thickness_max значение cgltf_json_to_float(tokens + i, json_chunk)
4028             Операция — ++i
4030           Иначе
4030             Если (cgltf_json_strcmp(tokens + i, json_chunk, "iridescenceThicknessTexture") == 0)
4032               Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_iridescence->iridescence_thickness_texture)
4034             Иначе
4036               Записывает в i значение cgltf_skip_json(tokens, i + 1)
4039   Если (i < 0)
4041     Возвращает i
4045 Возвращает i
```

<a id="sym-1838086"></a>

## cgltf_parse_json_image

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4048 · function

```
int cgltf_parse_json_image(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_image * out_image)
```

AST · строки 4048–4097

```
4050 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4052 Объявляет — int size = tokens[i].size;
4053 Операция — ++i
4055 Цикл — for (int j = 0; j < size; ++j)
4057   Вызывает CGLTF_CHECK_KEY(tokens[i])
4059   Если (cgltf_json_strcmp(tokens + i, json_chunk, "uri") == 0)
4061     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_image->uri)
4063   Иначе
4063     Если (cgltf_json_strcmp(tokens+i, json_chunk, "bufferView") == 0)
4065       Операция — ++i
4066       Записывает в out_image->buffer_view значение CGLTF_PTRINDEX(cgltf_buffer_view, cgltf_json_to_int(tokens + i, json_chunk))
4067       Операция — ++i
4069     Иначе
4069       Если (cgltf_json_strcmp(tokens + i, json_chunk, "mimeType") == 0)
4071         Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_image->mime_type)
4073       Иначе
4073         Если (cgltf_json_strcmp(tokens + i, json_chunk, "name") == 0)
4075           Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_image->name)
4077         Иначе
4077           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4079             Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_image->extras)
4081           Иначе
4081             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4083               Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_image->extensions_count, &out_image->extensions)
4085             Иначе
4087               Записывает в i значение cgltf_skip_json(tokens, i + 1)
4090   Если (i < 0)
4092     Возвращает i
4096 Возвращает i
```

<a id="sym-1838087"></a>

## cgltf_parse_json_sampler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4099 · function

```
int cgltf_parse_json_sampler(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_sampler * out_sampler)
```

AST · строки 4099–4166

```
4101 Операция — (void)options
4102 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4104 Записывает в out_sampler->wrap_s значение 10497
4105 Записывает в out_sampler->wrap_t значение 10497
4107 Объявляет — int size = tokens[i].size;
4108 Операция — ++i
4110 Цикл — for (int j = 0; j < size; ++j)
4112   Вызывает CGLTF_CHECK_KEY(tokens[i])
4114   Если (cgltf_json_strcmp(tokens + i, json_chunk, "name") == 0)
4116     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_sampler->name)
4118   Иначе
4118     Если (cgltf_json_strcmp(tokens + i, json_chunk, "magFilter") == 0)
4120       Операция — ++i
4121       Записывает в out_sampler->mag_filter значение cgltf_json_to_int(tokens + i, json_chunk)
4123       Операция — ++i
4125     Иначе
4125       Если (cgltf_json_strcmp(tokens + i, json_chunk, "minFilter") == 0)
4127         Операция — ++i
4128         Записывает в out_sampler->min_filter значение cgltf_json_to_int(tokens + i, json_chunk)
4130         Операция — ++i
4132       Иначе
4132         Если (cgltf_json_strcmp(tokens + i, json_chunk, "wrapS") == 0)
4134           Операция — ++i
4135           Записывает в out_sampler->wrap_s значение cgltf_json_to_int(tokens + i, json_chunk)
4137           Операция — ++i
4139         Иначе
4139           Если (cgltf_json_strcmp(tokens + i, json_chunk, "wrapT") == 0)
4141             Операция — ++i
4142             Записывает в out_sampler->wrap_t значение cgltf_json_to_int(tokens + i, json_chunk)
4144             Операция — ++i
4146           Иначе
4146             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4148               Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_sampler->extras)
4150             Иначе
4150               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4152                 Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_sampler->extensions_count, &out_sampler->extensions)
4154               Иначе
4156                 Записывает в i значение cgltf_skip_json(tokens, i + 1)
4159   Если (i < 0)
4161     Возвращает i
4165 Возвращает i
```

<a id="sym-1838088"></a>

## cgltf_parse_json_texture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4168 · function

```
int cgltf_parse_json_texture(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_texture * out_texture)
```

AST · строки 4168–4274

```
4170 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4172 Объявляет — int size = tokens[i].size;
4173 Операция — ++i
4175 Цикл — for (int j = 0; j < size; ++j)
4177   Вызывает CGLTF_CHECK_KEY(tokens[i])
4179   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
4181     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_texture->name)
4183   Иначе
4183     Если (cgltf_json_strcmp(tokens + i, json_chunk, "sampler") == 0)
4185       Операция — ++i
4186       Записывает в out_texture->sampler значение CGLTF_PTRINDEX(cgltf_sampler, cgltf_json_to_int(tokens + i, json_chunk))
4187       Операция — ++i
4189     Иначе
4189       Если (cgltf_json_strcmp(tokens + i, json_chunk, "source") == 0)
4191         Операция — ++i
4192         Записывает в out_texture->image значение CGLTF_PTRINDEX(cgltf_image, cgltf_json_to_int(tokens + i, json_chunk))
4193         Операция — ++i
4195       Иначе
4195         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4197           Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_texture->extras)
4199         Иначе
4199           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4201             Операция — ++i
4203             Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4204             Если (out_texture->extensions)
4206               Возвращает CGLTF_ERROR_JSON
4209             Объявляет — int extensions_size = tokens[i].size;
4210             Операция — ++i
4211             Записывает в out_texture->extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
4212             Записывает в out_texture->extensions_count значение 0
4214             Если (!out_texture->extensions)
4216               Возвращает CGLTF_ERROR_NOMEM
4219             Цикл — for (int k = 0; k < extensions_size; ++k)
4221               Вызывает CGLTF_CHECK_KEY(tokens[i])
4223               Если (cgltf_json_strcmp(tokens + i, json_chunk, "KHR_texture_basisu") == 0)
4225                 Записывает в out_texture->has_basisu значение 1
4226                 Операция — ++i
4227                 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4228                 Объявляет — int num_properties = tokens[i].size;
4229                 Операция — ++i
4231                 Цикл — for (int t = 0; t < num_properties; ++t)
4233                   Вызывает CGLTF_CHECK_KEY(tokens[i])
4235                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "source") == 0)
4237                     Операция — ++i
4238                     Записывает в out_texture->basisu_image значение CGLTF_PTRINDEX(cgltf_image, cgltf_json_to_int(tokens + i, json_chunk))
4239                     Операция — ++i
4241                   Иначе
4243                     Записывает в i значение cgltf_skip_json(tokens, i + 1)
4245                   Если (i < 0)
4247                     Возвращает i
4251               Иначе
4253                 Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_texture->extensions[out_texture->extensions_count++]))
4256               Если (i < 0)
4258                 Возвращает i
4262           Иначе
4264             Записывает в i значение cgltf_skip_json(tokens, i + 1)
4267   Если (i < 0)
4269     Возвращает i
4273 Возвращает i
```

<a id="sym-1838089"></a>

## cgltf_parse_json_material

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4276 · function

```
int cgltf_parse_json_material(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_material * out_material)
```

AST · строки 4276–4459

```
4278 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4280 Вызывает cgltf_fill_float_array(out_material->pbr_metallic_roughness.base_color_factor, 4, 1.0f)
4281 Записывает в out_material->pbr_metallic_roughness.metallic_factor значение 1.0f
4282 Записывает в out_material->pbr_metallic_roughness.roughness_factor значение 1.0f
4284 Вызывает cgltf_fill_float_array(out_material->pbr_specular_glossiness.diffuse_factor, 4, 1.0f)
4285 Вызывает cgltf_fill_float_array(out_material->pbr_specular_glossiness.specular_factor, 3, 1.0f)
4286 Записывает в out_material->pbr_specular_glossiness.glossiness_factor значение 1.0f
4288 Вызывает cgltf_fill_float_array(out_material->volume.attenuation_color, 3, 1.0f)
4289 Записывает в out_material->volume.attenuation_distance значение FLT_MAX
4291 Записывает в out_material->alpha_cutoff значение 0.5f
4293 Объявляет — int size = tokens[i].size;
4294 Операция — ++i
4296 Цикл — for (int j = 0; j < size; ++j)
4298   Вызывает CGLTF_CHECK_KEY(tokens[i])
4300   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
4302     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_material->name)
4304   Иначе
4304     Если (cgltf_json_strcmp(tokens+i, json_chunk, "pbrMetallicRoughness") == 0)
4306       Записывает в out_material->has_pbr_metallic_roughness значение 1
4307       Записывает в i значение cgltf_parse_json_pbr_metallic_roughness(options, tokens, i + 1, json_chunk, &out_material->pbr_metallic_roughness)
4309     Иначе
4309       Если (cgltf_json_strcmp(tokens+i, json_chunk, "emissiveFactor") == 0)
4311         Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_material->emissive_factor, 3)
4313       Иначе
4313         Если (cgltf_json_strcmp(tokens + i, json_chunk, "normalTexture") == 0)
4315           Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_material->normal_texture)
4318         Иначе
4318           Если (cgltf_json_strcmp(tokens + i, json_chunk, "occlusionTexture") == 0)
4320             Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_material->occlusion_texture)
4323           Иначе
4323             Если (cgltf_json_strcmp(tokens + i, json_chunk, "emissiveTexture") == 0)
4325               Записывает в i значение cgltf_parse_json_texture_view(options, tokens, i + 1, json_chunk, &out_material->emissive_texture)
4328             Иначе
4328               Если (cgltf_json_strcmp(tokens + i, json_chunk, "alphaMode") == 0)
4330                 Операция — ++i
4331                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "OPAQUE") == 0)
4333                   Записывает в out_material->alpha_mode значение cgltf_alpha_mode_opaque
4335                 Иначе
4335                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "MASK") == 0)
4337                     Записывает в out_material->alpha_mode значение cgltf_alpha_mode_mask
4339                   Иначе
4339                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "BLEND") == 0)
4341                       Записывает в out_material->alpha_mode значение cgltf_alpha_mode_blend
4343                 Операция — ++i
4345               Иначе
4345                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "alphaCutoff") == 0)
4347                   Операция — ++i
4348                   Записывает в out_material->alpha_cutoff значение cgltf_json_to_float(tokens + i, json_chunk)
4349                   Операция — ++i
4351                 Иначе
4351                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "doubleSided") == 0)
4353                     Операция — ++i
4354                     Записывает в out_material->double_sided значение cgltf_json_to_bool(tokens + i, json_chunk)
4356                     Операция — ++i
4358                   Иначе
4358                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4360                       Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_material->extras)
4362                     Иначе
4362                       Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4364                         Операция — ++i
4366                         Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4367                         Если (out_material->extensions)
4369                           Возвращает CGLTF_ERROR_JSON
4372                         Объявляет — int extensions_size = tokens[i].size;
4373                         Операция — ++i
4374                         Записывает в out_material->extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
4375                         Записывает в out_material->extensions_count значение 0
4377                         Если (!out_material->extensions)
4379                           Возвращает CGLTF_ERROR_NOMEM
4382                         Цикл — for (int k = 0; k < extensions_size; ++k)
4384                           Вызывает CGLTF_CHECK_KEY(tokens[i])
4386                           Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_pbrSpecularGlossiness") == 0)
4388                             Записывает в out_material->has_pbr_specular_glossiness значение 1
4389                             Записывает в i значение cgltf_parse_json_pbr_specular_glossiness(options, tokens, i + 1, json_chunk, &out_material->pbr_specular_glossiness)
4391                           Иначе
4391                             Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_unlit") == 0)
4393                               Записывает в out_material->unlit значение 1
4394                               Записывает в i значение cgltf_skip_json(tokens, i+1)
4396                             Иначе
4396                               Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_clearcoat") == 0)
4398                                 Записывает в out_material->has_clearcoat значение 1
4399                                 Записывает в i значение cgltf_parse_json_clearcoat(options, tokens, i + 1, json_chunk, &out_material->clearcoat)
4401                               Иначе
4401                                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_ior") == 0)
4403                                   Записывает в out_material->has_ior значение 1
4404                                   Записывает в i значение cgltf_parse_json_ior(tokens, i + 1, json_chunk, &out_material->ior)
4406                                 Иначе
4406                                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_specular") == 0)
4408                                     Записывает в out_material->has_specular значение 1
4409                                     Записывает в i значение cgltf_parse_json_specular(options, tokens, i + 1, json_chunk, &out_material->specular)
4411                                   Иначе
4411                                     Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_transmission") == 0)
4413                                       Записывает в out_material->has_transmission значение 1
4414                                       Записывает в i значение cgltf_parse_json_transmission(options, tokens, i + 1, json_chunk, &out_material->transmission)
4416                                     Иначе
4416                                       Если (cgltf_json_strcmp(tokens + i, json_chunk, "KHR_materials_volume") == 0)
4418                                         Записывает в out_material->has_volume значение 1
4419                                         Записывает в i значение cgltf_parse_json_volume(options, tokens, i + 1, json_chunk, &out_material->volume)
4421                                       Иначе
4421                                         Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_sheen") == 0)
4423                                           Записывает в out_material->has_sheen значение 1
4424                                           Записывает в i значение cgltf_parse_json_sheen(options, tokens, i + 1, json_chunk, &out_material->sheen)
4426                                         Иначе
4426                                           Если (cgltf_json_strcmp(tokens + i, json_chunk, "KHR_materials_emissive_strength") == 0)
4428                                             Записывает в out_material->has_emissive_strength значение 1
4429                                             Записывает в i значение cgltf_parse_json_emissive_strength(tokens, i + 1, json_chunk, &out_material->emissive_strength)
4431                                           Иначе
4431                                             Если (cgltf_json_strcmp(tokens + i, json_chunk, "KHR_materials_iridescence") == 0)
4433                                               Записывает в out_material->has_iridescence значение 1
4434                                               Записывает в i значение cgltf_parse_json_iridescence(options, tokens, i + 1, json_chunk, &out_material->iridescence)
4436                                             Иначе
4438                                               Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_material->extensions[out_material->extensions_count++]))
4441                           Если (i < 0)
4443                             Возвращает i
4447                       Иначе
4449                         Записывает в i значение cgltf_skip_json(tokens, i+1)
4452   Если (i < 0)
4454     Возвращает i
4458 Возвращает i
```

<a id="sym-1838090"></a>

## cgltf_parse_json_accessors

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4461 · function

```
int cgltf_parse_json_accessors(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4461–4478

```
4463 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_accessor), (void**)&out_data->accessors, &out_data->accessors_count)
4464 Если (i < 0)
4466   Возвращает i
4469 Цикл — for (cgltf_size j = 0; j < out_data->accessors_count; ++j)
4471   Записывает в i значение cgltf_parse_json_accessor(options, tokens, i, json_chunk, &out_data->accessors[j])
4472   Если (i < 0)
4474     Возвращает i
4477 Возвращает i
```

<a id="sym-1838091"></a>

## cgltf_parse_json_materials

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4480 · function

```
int cgltf_parse_json_materials(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4480–4497

```
4482 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_material), (void**)&out_data->materials, &out_data->materials_count)
4483 Если (i < 0)
4485   Возвращает i
4488 Цикл — for (cgltf_size j = 0; j < out_data->materials_count; ++j)
4490   Записывает в i значение cgltf_parse_json_material(options, tokens, i, json_chunk, &out_data->materials[j])
4491   Если (i < 0)
4493     Возвращает i
4496 Возвращает i
```

<a id="sym-1838092"></a>

## cgltf_parse_json_images

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4499 · function

```
int cgltf_parse_json_images(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4499–4516

```
4501 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_image), (void**)&out_data->images, &out_data->images_count)
4502 Если (i < 0)
4504   Возвращает i
4507 Цикл — for (cgltf_size j = 0; j < out_data->images_count; ++j)
4509   Записывает в i значение cgltf_parse_json_image(options, tokens, i, json_chunk, &out_data->images[j])
4510   Если (i < 0)
4512     Возвращает i
4515 Возвращает i
```

<a id="sym-1838093"></a>

## cgltf_parse_json_textures

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4518 · function

```
int cgltf_parse_json_textures(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4518–4535

```
4520 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_texture), (void**)&out_data->textures, &out_data->textures_count)
4521 Если (i < 0)
4523   Возвращает i
4526 Цикл — for (cgltf_size j = 0; j < out_data->textures_count; ++j)
4528   Записывает в i значение cgltf_parse_json_texture(options, tokens, i, json_chunk, &out_data->textures[j])
4529   Если (i < 0)
4531     Возвращает i
4534 Возвращает i
```

<a id="sym-1838094"></a>

## cgltf_parse_json_samplers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4537 · function

```
int cgltf_parse_json_samplers(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4537–4554

```
4539 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_sampler), (void**)&out_data->samplers, &out_data->samplers_count)
4540 Если (i < 0)
4542   Возвращает i
4545 Цикл — for (cgltf_size j = 0; j < out_data->samplers_count; ++j)
4547   Записывает в i значение cgltf_parse_json_sampler(options, tokens, i, json_chunk, &out_data->samplers[j])
4548   Если (i < 0)
4550     Возвращает i
4553 Возвращает i
```

<a id="sym-1838095"></a>

## cgltf_parse_json_meshopt_compression

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4556 · function

```
int cgltf_parse_json_meshopt_compression(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_meshopt_compression * out_meshopt_compression)
```

AST · строки 4556–4648

```
4558 Операция — (void)options
4559 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4561 Объявляет — int size = tokens[i].size;
4562 Операция — ++i
4564 Цикл — for (int j = 0; j < size; ++j)
4566   Вызывает CGLTF_CHECK_KEY(tokens[i])
4568   Если (cgltf_json_strcmp(tokens+i, json_chunk, "buffer") == 0)
4570     Операция — ++i
4571     Записывает в out_meshopt_compression->buffer значение CGLTF_PTRINDEX(cgltf_buffer, cgltf_json_to_int(tokens + i, json_chunk))
4572     Операция — ++i
4574   Иначе
4574     Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteOffset") == 0)
4576       Операция — ++i
4577       Записывает в out_meshopt_compression->offset значение cgltf_json_to_size(tokens+i, json_chunk)
4578       Операция — ++i
4580     Иначе
4580       Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteLength") == 0)
4582         Операция — ++i
4583         Записывает в out_meshopt_compression->size значение cgltf_json_to_size(tokens+i, json_chunk)
4584         Операция — ++i
4586       Иначе
4586         Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteStride") == 0)
4588           Операция — ++i
4589           Записывает в out_meshopt_compression->stride значение cgltf_json_to_size(tokens+i, json_chunk)
4590           Операция — ++i
4592         Иначе
4592           Если (cgltf_json_strcmp(tokens+i, json_chunk, "count") == 0)
4594             Операция — ++i
4595             Записывает в out_meshopt_compression->count значение cgltf_json_to_int(tokens+i, json_chunk)
4596             Операция — ++i
4598           Иначе
4598             Если (cgltf_json_strcmp(tokens+i, json_chunk, "mode") == 0)
4600               Операция — ++i
4601               Если (cgltf_json_strcmp(tokens+i, json_chunk, "ATTRIBUTES") == 0)
4603                 Записывает в out_meshopt_compression->mode значение cgltf_meshopt_compression_mode_attributes
4605               Иначе
4605                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "TRIANGLES") == 0)
4607                   Записывает в out_meshopt_compression->mode значение cgltf_meshopt_compression_mode_triangles
4609                 Иначе
4609                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "INDICES") == 0)
4611                     Записывает в out_meshopt_compression->mode значение cgltf_meshopt_compression_mode_indices
4613               Операция — ++i
4615             Иначе
4615               Если (cgltf_json_strcmp(tokens+i, json_chunk, "filter") == 0)
4617                 Операция — ++i
4618                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "NONE") == 0)
4620                   Записывает в out_meshopt_compression->filter значение cgltf_meshopt_compression_filter_none
4622                 Иначе
4622                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "OCTAHEDRAL") == 0)
4624                     Записывает в out_meshopt_compression->filter значение cgltf_meshopt_compression_filter_octahedral
4626                   Иначе
4626                     Если (cgltf_json_strcmp(tokens+i, json_chunk, "QUATERNION") == 0)
4628                       Записывает в out_meshopt_compression->filter значение cgltf_meshopt_compression_filter_quaternion
4630                     Иначе
4630                       Если (cgltf_json_strcmp(tokens+i, json_chunk, "EXPONENTIAL") == 0)
4632                         Записывает в out_meshopt_compression->filter значение cgltf_meshopt_compression_filter_exponential
4634                 Операция — ++i
4636               Иначе
4638                 Записывает в i значение cgltf_skip_json(tokens, i+1)
4641   Если (i < 0)
4643     Возвращает i
4647 Возвращает i
```

<a id="sym-1838096"></a>

## cgltf_parse_json_buffer_view

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4650 · function

```
int cgltf_parse_json_buffer_view(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_buffer_view * out_buffer_view)
```

AST · строки 4650–4767

```
4652 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4654 Объявляет — int size = tokens[i].size;
4655 Операция — ++i
4657 Цикл — for (int j = 0; j < size; ++j)
4659   Вызывает CGLTF_CHECK_KEY(tokens[i])
4661   Если (cgltf_json_strcmp(tokens + i, json_chunk, "name") == 0)
4663     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_buffer_view->name)
4665   Иначе
4665     Если (cgltf_json_strcmp(tokens+i, json_chunk, "buffer") == 0)
4667       Операция — ++i
4668       Записывает в out_buffer_view->buffer значение CGLTF_PTRINDEX(cgltf_buffer, cgltf_json_to_int(tokens + i, json_chunk))
4669       Операция — ++i
4671     Иначе
4671       Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteOffset") == 0)
4673         Операция — ++i
4674         Записывает в out_buffer_view->offset значение cgltf_json_to_size(tokens+i, json_chunk)
4676         Операция — ++i
4678       Иначе
4678         Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteLength") == 0)
4680           Операция — ++i
4681           Записывает в out_buffer_view->size значение cgltf_json_to_size(tokens+i, json_chunk)
4683           Операция — ++i
4685         Иначе
4685           Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteStride") == 0)
4687             Операция — ++i
4688             Записывает в out_buffer_view->stride значение cgltf_json_to_size(tokens+i, json_chunk)
4690             Операция — ++i
4692           Иначе
4692             Если (cgltf_json_strcmp(tokens+i, json_chunk, "target") == 0)
4694               Операция — ++i
4695               Объявляет — int type = cgltf_json_to_int(tokens+i, json_chunk);
4696               Выбор ветви — switch (type)
4698                 Ветка 34962
4699                   Записывает в type значение cgltf_buffer_view_type_vertices
4700                   Выходит из ближайшего цикла или switch — break;
4701                 Ветка 34963
4702                   Записывает в type значение cgltf_buffer_view_type_indices
4703                   Выходит из ближайшего цикла или switch — break;
4704                 Ветка default
4705                   Записывает в type значение cgltf_buffer_view_type_invalid
4706                   Выходит из ближайшего цикла или switch — break;
4708               Записывает в out_buffer_view->type значение (cgltf_buffer_view_type)type
4709               Операция — ++i
4711             Иначе
4711               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4713                 Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_buffer_view->extras)
4715               Иначе
4715                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4717                   Операция — ++i
4719                   Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4720                   Если (out_buffer_view->extensions)
4722                     Возвращает CGLTF_ERROR_JSON
4725                   Объявляет — int extensions_size = tokens[i].size;
4726                   Записывает в out_buffer_view->extensions_count значение 0
4727                   Записывает в out_buffer_view->extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
4729                   Если (!out_buffer_view->extensions)
4731                     Возвращает CGLTF_ERROR_NOMEM
4734                   Операция — ++i
4735                   Цикл — for (int k = 0; k < extensions_size; ++k)
4737                     Вызывает CGLTF_CHECK_KEY(tokens[i])
4739                     Если (cgltf_json_strcmp(tokens+i, json_chunk, "EXT_meshopt_compression") == 0)
4741                       Записывает в out_buffer_view->has_meshopt_compression значение 1
4742                       Записывает в i значение cgltf_parse_json_meshopt_compression(options, tokens, i + 1, json_chunk, &out_buffer_view->meshopt_compression)
4744                     Иначе
4746                       Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_buffer_view->extensions[out_buffer_view->extensions_count++]))
4749                     Если (i < 0)
4751                       Возвращает i
4755                 Иначе
4757                   Записывает в i значение cgltf_skip_json(tokens, i+1)
4760   Если (i < 0)
4762     Возвращает i
4766 Возвращает i
```

<a id="sym-1838097"></a>

## cgltf_parse_json_buffer_views

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4769 · function

```
int cgltf_parse_json_buffer_views(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4769–4786

```
4771 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_buffer_view), (void**)&out_data->buffer_views, &out_data->buffer_views_count)
4772 Если (i < 0)
4774   Возвращает i
4777 Цикл — for (cgltf_size j = 0; j < out_data->buffer_views_count; ++j)
4779   Записывает в i значение cgltf_parse_json_buffer_view(options, tokens, i, json_chunk, &out_data->buffer_views[j])
4780   Если (i < 0)
4782     Возвращает i
4785 Возвращает i
```

<a id="sym-1838098"></a>

## cgltf_parse_json_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4788 · function

```
int cgltf_parse_json_buffer(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_buffer * out_buffer)
```

AST · строки 4788–4834

```
4790 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4792 Объявляет — int size = tokens[i].size;
4793 Операция — ++i
4795 Цикл — for (int j = 0; j < size; ++j)
4797   Вызывает CGLTF_CHECK_KEY(tokens[i])
4799   Если (cgltf_json_strcmp(tokens + i, json_chunk, "name") == 0)
4801     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_buffer->name)
4803   Иначе
4803     Если (cgltf_json_strcmp(tokens+i, json_chunk, "byteLength") == 0)
4805       Операция — ++i
4806       Записывает в out_buffer->size значение cgltf_json_to_size(tokens+i, json_chunk)
4808       Операция — ++i
4810     Иначе
4810       Если (cgltf_json_strcmp(tokens+i, json_chunk, "uri") == 0)
4812         Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_buffer->uri)
4814       Иначе
4814         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4816           Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_buffer->extras)
4818         Иначе
4818           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4820             Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_buffer->extensions_count, &out_buffer->extensions)
4822           Иначе
4824             Записывает в i значение cgltf_skip_json(tokens, i+1)
4827   Если (i < 0)
4829     Возвращает i
4833 Возвращает i
```

<a id="sym-1838099"></a>

## cgltf_parse_json_buffers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4836 · function

```
int cgltf_parse_json_buffers(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4836–4853

```
4838 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_buffer), (void**)&out_data->buffers, &out_data->buffers_count)
4839 Если (i < 0)
4841   Возвращает i
4844 Цикл — for (cgltf_size j = 0; j < out_data->buffers_count; ++j)
4846   Записывает в i значение cgltf_parse_json_buffer(options, tokens, i, json_chunk, &out_data->buffers[j])
4847   Если (i < 0)
4849     Возвращает i
4852 Возвращает i
```

<a id="sym-1838100"></a>

## cgltf_parse_json_skin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4855 · function

```
int cgltf_parse_json_skin(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_skin * out_skin)
```

AST · строки 4855–4918

```
4857 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4859 Объявляет — int size = tokens[i].size;
4860 Операция — ++i
4862 Цикл — for (int j = 0; j < size; ++j)
4864   Вызывает CGLTF_CHECK_KEY(tokens[i])
4866   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
4868     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_skin->name)
4870   Иначе
4870     Если (cgltf_json_strcmp(tokens+i, json_chunk, "joints") == 0)
4872       Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_node*), (void**)&out_skin->joints, &out_skin->joints_count)
4873       Если (i < 0)
4875         Возвращает i
4878       Цикл — for (cgltf_size k = 0; k < out_skin->joints_count; ++k)
4880         Записывает в out_skin->joints[k] значение CGLTF_PTRINDEX(cgltf_node, cgltf_json_to_int(tokens + i, json_chunk))
4881         Операция — ++i
4884     Иначе
4884       Если (cgltf_json_strcmp(tokens+i, json_chunk, "skeleton") == 0)
4886         Операция — ++i
4887         Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
4888         Записывает в out_skin->skeleton значение CGLTF_PTRINDEX(cgltf_node, cgltf_json_to_int(tokens + i, json_chunk))
4889         Операция — ++i
4891       Иначе
4891         Если (cgltf_json_strcmp(tokens+i, json_chunk, "inverseBindMatrices") == 0)
4893           Операция — ++i
4894           Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
4895           Записывает в out_skin->inverse_bind_matrices значение CGLTF_PTRINDEX(cgltf_accessor, cgltf_json_to_int(tokens + i, json_chunk))
4896           Операция — ++i
4898         Иначе
4898           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
4900             Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_skin->extras)
4902           Иначе
4902             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
4904               Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_skin->extensions_count, &out_skin->extensions)
4906             Иначе
4908               Записывает в i значение cgltf_skip_json(tokens, i+1)
4911   Если (i < 0)
4913     Возвращает i
4917 Возвращает i
```

<a id="sym-1838101"></a>

## cgltf_parse_json_skins

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4920 · function

```
int cgltf_parse_json_skins(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 4920–4937

```
4922 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_skin), (void**)&out_data->skins, &out_data->skins_count)
4923 Если (i < 0)
4925   Возвращает i
4928 Цикл — for (cgltf_size j = 0; j < out_data->skins_count; ++j)
4930   Записывает в i значение cgltf_parse_json_skin(options, tokens, i, json_chunk, &out_data->skins[j])
4931   Если (i < 0)
4933     Возвращает i
4936 Возвращает i
```

<a id="sym-1838102"></a>

## cgltf_parse_json_camera

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 4939 · function

```
int cgltf_parse_json_camera(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_camera * out_camera)
```

AST · строки 4939–5097

```
4941 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4943 Объявляет — int size = tokens[i].size;
4944 Операция — ++i
4946 Цикл — for (int j = 0; j < size; ++j)
4948   Вызывает CGLTF_CHECK_KEY(tokens[i])
4950   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
4952     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_camera->name)
4954   Иначе
4954     Если (cgltf_json_strcmp(tokens+i, json_chunk, "type") == 0)
4956       Операция — ++i
4957       Если (cgltf_json_strcmp(tokens + i, json_chunk, "perspective") == 0)
4959         Записывает в out_camera->type значение cgltf_camera_type_perspective
4961       Иначе
4961         Если (cgltf_json_strcmp(tokens + i, json_chunk, "orthographic") == 0)
4963           Записывает в out_camera->type значение cgltf_camera_type_orthographic
4965       Операция — ++i
4967     Иначе
4967       Если (cgltf_json_strcmp(tokens+i, json_chunk, "perspective") == 0)
4969         Операция — ++i
4971         Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
4973         Объявляет — int data_size = tokens[i].size;
4974         Операция — ++i
4976         Записывает в out_camera->type значение cgltf_camera_type_perspective
4978         Цикл — for (int k = 0; k < data_size; ++k)
4980           Вызывает CGLTF_CHECK_KEY(tokens[i])
4982           Если (cgltf_json_strcmp(tokens+i, json_chunk, "aspectRatio") == 0)
4984             Операция — ++i
4985             Записывает в out_camera->data.perspective.has_aspect_ratio значение 1
4986             Записывает в out_camera->data.perspective.aspect_ratio значение cgltf_json_to_float(tokens + i, json_chunk)
4987             Операция — ++i
4989           Иначе
4989             Если (cgltf_json_strcmp(tokens+i, json_chunk, "yfov") == 0)
4991               Операция — ++i
4992               Записывает в out_camera->data.perspective.yfov значение cgltf_json_to_float(tokens + i, json_chunk)
4993               Операция — ++i
4995             Иначе
4995               Если (cgltf_json_strcmp(tokens+i, json_chunk, "zfar") == 0)
4997                 Операция — ++i
4998                 Записывает в out_camera->data.perspective.has_zfar значение 1
4999                 Записывает в out_camera->data.perspective.zfar значение cgltf_json_to_float(tokens + i, json_chunk)
5000                 Операция — ++i
5002               Иначе
5002                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "znear") == 0)
5004                   Операция — ++i
5005                   Записывает в out_camera->data.perspective.znear значение cgltf_json_to_float(tokens + i, json_chunk)
5006                   Операция — ++i
5008                 Иначе
5008                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5010                     Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_camera->data.perspective.extras)
5012                   Иначе
5014                     Записывает в i значение cgltf_skip_json(tokens, i+1)
5017           Если (i < 0)
5019             Возвращает i
5023       Иначе
5023         Если (cgltf_json_strcmp(tokens+i, json_chunk, "orthographic") == 0)
5025           Операция — ++i
5027           Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5029           Объявляет — int data_size = tokens[i].size;
5030           Операция — ++i
5032           Записывает в out_camera->type значение cgltf_camera_type_orthographic
5034           Цикл — for (int k = 0; k < data_size; ++k)
5036             Вызывает CGLTF_CHECK_KEY(tokens[i])
5038             Если (cgltf_json_strcmp(tokens+i, json_chunk, "xmag") == 0)
5040               Операция — ++i
5041               Записывает в out_camera->data.orthographic.xmag значение cgltf_json_to_float(tokens + i, json_chunk)
5042               Операция — ++i
5044             Иначе
5044               Если (cgltf_json_strcmp(tokens+i, json_chunk, "ymag") == 0)
5046                 Операция — ++i
5047                 Записывает в out_camera->data.orthographic.ymag значение cgltf_json_to_float(tokens + i, json_chunk)
5048                 Операция — ++i
5050               Иначе
5050                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "zfar") == 0)
5052                   Операция — ++i
5053                   Записывает в out_camera->data.orthographic.zfar значение cgltf_json_to_float(tokens + i, json_chunk)
5054                   Операция — ++i
5056                 Иначе
5056                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "znear") == 0)
5058                     Операция — ++i
5059                     Записывает в out_camera->data.orthographic.znear значение cgltf_json_to_float(tokens + i, json_chunk)
5060                     Операция — ++i
5062                   Иначе
5062                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5064                       Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_camera->data.orthographic.extras)
5066                     Иначе
5068                       Записывает в i значение cgltf_skip_json(tokens, i+1)
5071             Если (i < 0)
5073               Возвращает i
5077         Иначе
5077           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5079             Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_camera->extras)
5081           Иначе
5081             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5083               Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_camera->extensions_count, &out_camera->extensions)
5085             Иначе
5087               Записывает в i значение cgltf_skip_json(tokens, i+1)
5090   Если (i < 0)
5092     Возвращает i
5096 Возвращает i
```

<a id="sym-1838103"></a>

## cgltf_parse_json_cameras

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5099 · function

```
int cgltf_parse_json_cameras(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5099–5116

```
5101 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_camera), (void**)&out_data->cameras, &out_data->cameras_count)
5102 Если (i < 0)
5104   Возвращает i
5107 Цикл — for (cgltf_size j = 0; j < out_data->cameras_count; ++j)
5109   Записывает в i значение cgltf_parse_json_camera(options, tokens, i, json_chunk, &out_data->cameras[j])
5110   Если (i < 0)
5112     Возвращает i
5115 Возвращает i
```

<a id="sym-1838104"></a>

## cgltf_parse_json_light

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5118 · function

```
int cgltf_parse_json_light(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_light * out_light)
```

AST · строки 5118–5226

```
5120 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5122 Записывает в out_light->color[0] значение 1.f
5123 Записывает в out_light->color[1] значение 1.f
5124 Записывает в out_light->color[2] значение 1.f
5125 Записывает в out_light->intensity значение 1.f
5127 Записывает в out_light->spot_inner_cone_angle значение 0.f
5128 Записывает в out_light->spot_outer_cone_angle значение 3.1415926535f / 4.0f
5130 Объявляет — int size = tokens[i].size;
5131 Операция — ++i
5133 Цикл — for (int j = 0; j < size; ++j)
5135   Вызывает CGLTF_CHECK_KEY(tokens[i])
5137   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
5139     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_light->name)
5141   Иначе
5141     Если (cgltf_json_strcmp(tokens + i, json_chunk, "color") == 0)
5143       Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_light->color, 3)
5145     Иначе
5145       Если (cgltf_json_strcmp(tokens + i, json_chunk, "intensity") == 0)
5147         Операция — ++i
5148         Записывает в out_light->intensity значение cgltf_json_to_float(tokens + i, json_chunk)
5149         Операция — ++i
5151       Иначе
5151         Если (cgltf_json_strcmp(tokens+i, json_chunk, "type") == 0)
5153           Операция — ++i
5154           Если (cgltf_json_strcmp(tokens + i, json_chunk, "directional") == 0)
5156             Записывает в out_light->type значение cgltf_light_type_directional
5158           Иначе
5158             Если (cgltf_json_strcmp(tokens + i, json_chunk, "point") == 0)
5160               Записывает в out_light->type значение cgltf_light_type_point
5162             Иначе
5162               Если (cgltf_json_strcmp(tokens + i, json_chunk, "spot") == 0)
5164                 Записывает в out_light->type значение cgltf_light_type_spot
5166           Операция — ++i
5168         Иначе
5168           Если (cgltf_json_strcmp(tokens + i, json_chunk, "range") == 0)
5170             Операция — ++i
5171             Записывает в out_light->range значение cgltf_json_to_float(tokens + i, json_chunk)
5172             Операция — ++i
5174           Иначе
5174             Если (cgltf_json_strcmp(tokens+i, json_chunk, "spot") == 0)
5176               Операция — ++i
5178               Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5180               Объявляет — int data_size = tokens[i].size;
5181               Операция — ++i
5183               Цикл — for (int k = 0; k < data_size; ++k)
5185                 Вызывает CGLTF_CHECK_KEY(tokens[i])
5187                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "innerConeAngle") == 0)
5189                   Операция — ++i
5190                   Записывает в out_light->spot_inner_cone_angle значение cgltf_json_to_float(tokens + i, json_chunk)
5191                   Операция — ++i
5193                 Иначе
5193                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "outerConeAngle") == 0)
5195                     Операция — ++i
5196                     Записывает в out_light->spot_outer_cone_angle значение cgltf_json_to_float(tokens + i, json_chunk)
5197                     Операция — ++i
5199                   Иначе
5201                     Записывает в i значение cgltf_skip_json(tokens, i+1)
5204                 Если (i < 0)
5206                   Возвращает i
5210             Иначе
5210               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5212                 Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_light->extras)
5214               Иначе
5216                 Записывает в i значение cgltf_skip_json(tokens, i+1)
5219   Если (i < 0)
5221     Возвращает i
5225 Возвращает i
```

<a id="sym-1838105"></a>

## cgltf_parse_json_lights

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5228 · function

```
int cgltf_parse_json_lights(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5228–5245

```
5230 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_light), (void**)&out_data->lights, &out_data->lights_count)
5231 Если (i < 0)
5233   Возвращает i
5236 Цикл — for (cgltf_size j = 0; j < out_data->lights_count; ++j)
5238   Записывает в i значение cgltf_parse_json_light(options, tokens, i, json_chunk, &out_data->lights[j])
5239   Если (i < 0)
5241     Возвращает i
5244 Возвращает i
```

<a id="sym-1838106"></a>

## cgltf_parse_json_node

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5247 · function

```
int cgltf_parse_json_node(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_node * out_node)
```

AST · строки 5247–5424

```
5249 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5251 Записывает в out_node->rotation[3] значение 1.0f
5252 Записывает в out_node->scale[0] значение 1.0f
5253 Записывает в out_node->scale[1] значение 1.0f
5254 Записывает в out_node->scale[2] значение 1.0f
5255 Записывает в out_node->matrix[0] значение 1.0f
5256 Записывает в out_node->matrix[5] значение 1.0f
5257 Записывает в out_node->matrix[10] значение 1.0f
5258 Записывает в out_node->matrix[15] значение 1.0f
5260 Объявляет — int size = tokens[i].size;
5261 Операция — ++i
5263 Цикл — for (int j = 0; j < size; ++j)
5265   Вызывает CGLTF_CHECK_KEY(tokens[i])
5267   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
5269     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_node->name)
5271   Иначе
5271     Если (cgltf_json_strcmp(tokens+i, json_chunk, "children") == 0)
5273       Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_node*), (void**)&out_node->children, &out_node->children_count)
5274       Если (i < 0)
5276         Возвращает i
5279       Цикл — for (cgltf_size k = 0; k < out_node->children_count; ++k)
5281         Записывает в out_node->children[k] значение CGLTF_PTRINDEX(cgltf_node, cgltf_json_to_int(tokens + i, json_chunk))
5282         Операция — ++i
5285     Иначе
5285       Если (cgltf_json_strcmp(tokens+i, json_chunk, "mesh") == 0)
5287         Операция — ++i
5288         Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
5289         Записывает в out_node->mesh значение CGLTF_PTRINDEX(cgltf_mesh, cgltf_json_to_int(tokens + i, json_chunk))
5290         Операция — ++i
5292       Иначе
5292         Если (cgltf_json_strcmp(tokens+i, json_chunk, "skin") == 0)
5294           Операция — ++i
5295           Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
5296           Записывает в out_node->skin значение CGLTF_PTRINDEX(cgltf_skin, cgltf_json_to_int(tokens + i, json_chunk))
5297           Операция — ++i
5299         Иначе
5299           Если (cgltf_json_strcmp(tokens+i, json_chunk, "camera") == 0)
5301             Операция — ++i
5302             Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
5303             Записывает в out_node->camera значение CGLTF_PTRINDEX(cgltf_camera, cgltf_json_to_int(tokens + i, json_chunk))
5304             Операция — ++i
5306           Иначе
5306             Если (cgltf_json_strcmp(tokens+i, json_chunk, "translation") == 0)
5308               Записывает в out_node->has_translation значение 1
5309               Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_node->translation, 3)
5311             Иначе
5311               Если (cgltf_json_strcmp(tokens+i, json_chunk, "rotation") == 0)
5313                 Записывает в out_node->has_rotation значение 1
5314                 Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_node->rotation, 4)
5316               Иначе
5316                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "scale") == 0)
5318                   Записывает в out_node->has_scale значение 1
5319                   Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_node->scale, 3)
5321                 Иначе
5321                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "matrix") == 0)
5323                     Записывает в out_node->has_matrix значение 1
5324                     Записывает в i значение cgltf_parse_json_float_array(tokens, i + 1, json_chunk, out_node->matrix, 16)
5326                   Иначе
5326                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "weights") == 0)
5328                       Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_float), (void**)&out_node->weights, &out_node->weights_count)
5329                       Если (i < 0)
5331                         Возвращает i
5334                       Записывает в i значение cgltf_parse_json_float_array(tokens, i - 1, json_chunk, out_node->weights, (int)out_node->weights_count)
5336                     Иначе
5336                       Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5338                         Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_node->extras)
5340                       Иначе
5340                         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5342                           Операция — ++i
5344                           Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5345                           Если (out_node->extensions)
5347                             Возвращает CGLTF_ERROR_JSON
5350                           Объявляет — int extensions_size = tokens[i].size;
5351                           Записывает в out_node->extensions_count значение 0
5352                           Записывает в out_node->extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
5354                           Если (!out_node->extensions)
5356                             Возвращает CGLTF_ERROR_NOMEM
5359                           Операция — ++i
5361                           Цикл — for (int k = 0; k < extensions_size; ++k)
5363                             Вызывает CGLTF_CHECK_KEY(tokens[i])
5365                             Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_lights_punctual") == 0)
5367                               Операция — ++i
5369                               Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5371                               Объявляет — int data_size = tokens[i].size;
5372                               Операция — ++i
5374                               Цикл — for (int m = 0; m < data_size; ++m)
5376                                 Вызывает CGLTF_CHECK_KEY(tokens[i])
5378                                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "light") == 0)
5380                                   Операция — ++i
5381                                   Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_PRIMITIVE)
5382                                   Записывает в out_node->light значение CGLTF_PTRINDEX(cgltf_light, cgltf_json_to_int(tokens + i, json_chunk))
5383                                   Операция — ++i
5385                                 Иначе
5387                                   Записывает в i значение cgltf_skip_json(tokens, i + 1)
5390                                 Если (i < 0)
5392                                   Возвращает i
5396                             Иначе
5396                               Если (cgltf_json_strcmp(tokens + i, json_chunk, "EXT_mesh_gpu_instancing") == 0)
5398                                 Записывает в out_node->has_mesh_gpu_instancing значение 1
5399                                 Записывает в i значение cgltf_parse_json_mesh_gpu_instancing(options, tokens, i + 1, json_chunk, &out_node->mesh_gpu_instancing)
5401                               Иначе
5403                                 Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_node->extensions[out_node->extensions_count++]))
5406                             Если (i < 0)
5408                               Возвращает i
5412                         Иначе
5414                           Записывает в i значение cgltf_skip_json(tokens, i+1)
5417   Если (i < 0)
5419     Возвращает i
5423 Возвращает i
```

<a id="sym-1838107"></a>

## cgltf_parse_json_nodes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5426 · function

```
int cgltf_parse_json_nodes(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5426–5443

```
5428 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_node), (void**)&out_data->nodes, &out_data->nodes_count)
5429 Если (i < 0)
5431   Возвращает i
5434 Цикл — for (cgltf_size j = 0; j < out_data->nodes_count; ++j)
5436   Записывает в i значение cgltf_parse_json_node(options, tokens, i, json_chunk, &out_data->nodes[j])
5437   Если (i < 0)
5439     Возвращает i
5442 Возвращает i
```

<a id="sym-1838108"></a>

## cgltf_parse_json_scene

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5445 · function

```
int cgltf_parse_json_scene(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_scene * out_scene)
```

AST · строки 5445–5494

```
5447 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5449 Объявляет — int size = tokens[i].size;
5450 Операция — ++i
5452 Цикл — for (int j = 0; j < size; ++j)
5454   Вызывает CGLTF_CHECK_KEY(tokens[i])
5456   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
5458     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_scene->name)
5460   Иначе
5460     Если (cgltf_json_strcmp(tokens+i, json_chunk, "nodes") == 0)
5462       Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_node*), (void**)&out_scene->nodes, &out_scene->nodes_count)
5463       Если (i < 0)
5465         Возвращает i
5468       Цикл — for (cgltf_size k = 0; k < out_scene->nodes_count; ++k)
5470         Записывает в out_scene->nodes[k] значение CGLTF_PTRINDEX(cgltf_node, cgltf_json_to_int(tokens + i, json_chunk))
5471         Операция — ++i
5474     Иначе
5474       Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5476         Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_scene->extras)
5478       Иначе
5478         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5480           Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_scene->extensions_count, &out_scene->extensions)
5482         Иначе
5484           Записывает в i значение cgltf_skip_json(tokens, i+1)
5487   Если (i < 0)
5489     Возвращает i
5493 Возвращает i
```

<a id="sym-1838109"></a>

## cgltf_parse_json_scenes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5496 · function

```
int cgltf_parse_json_scenes(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5496–5513

```
5498 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_scene), (void**)&out_data->scenes, &out_data->scenes_count)
5499 Если (i < 0)
5501   Возвращает i
5504 Цикл — for (cgltf_size j = 0; j < out_data->scenes_count; ++j)
5506   Записывает в i значение cgltf_parse_json_scene(options, tokens, i, json_chunk, &out_data->scenes[j])
5507   Если (i < 0)
5509     Возвращает i
5512 Возвращает i
```

<a id="sym-1838110"></a>

## cgltf_parse_json_animation_sampler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5515 · function

```
int cgltf_parse_json_animation_sampler(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_animation_sampler * out_sampler)
```

AST · строки 5515–5576

```
5517 Операция — (void)options
5518 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5520 Объявляет — int size = tokens[i].size;
5521 Операция — ++i
5523 Цикл — for (int j = 0; j < size; ++j)
5525   Вызывает CGLTF_CHECK_KEY(tokens[i])
5527   Если (cgltf_json_strcmp(tokens+i, json_chunk, "input") == 0)
5529     Операция — ++i
5530     Записывает в out_sampler->input значение CGLTF_PTRINDEX(cgltf_accessor, cgltf_json_to_int(tokens + i, json_chunk))
5531     Операция — ++i
5533   Иначе
5533     Если (cgltf_json_strcmp(tokens+i, json_chunk, "output") == 0)
5535       Операция — ++i
5536       Записывает в out_sampler->output значение CGLTF_PTRINDEX(cgltf_accessor, cgltf_json_to_int(tokens + i, json_chunk))
5537       Операция — ++i
5539     Иначе
5539       Если (cgltf_json_strcmp(tokens+i, json_chunk, "interpolation") == 0)
5541         Операция — ++i
5542         Если (cgltf_json_strcmp(tokens + i, json_chunk, "LINEAR") == 0)
5544           Записывает в out_sampler->interpolation значение cgltf_interpolation_type_linear
5546         Иначе
5546           Если (cgltf_json_strcmp(tokens + i, json_chunk, "STEP") == 0)
5548             Записывает в out_sampler->interpolation значение cgltf_interpolation_type_step
5550           Иначе
5550             Если (cgltf_json_strcmp(tokens + i, json_chunk, "CUBICSPLINE") == 0)
5552               Записывает в out_sampler->interpolation значение cgltf_interpolation_type_cubic_spline
5554         Операция — ++i
5556       Иначе
5556         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5558           Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_sampler->extras)
5560         Иначе
5560           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5562             Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_sampler->extensions_count, &out_sampler->extensions)
5564           Иначе
5566             Записывает в i значение cgltf_skip_json(tokens, i+1)
5569   Если (i < 0)
5571     Возвращает i
5575 Возвращает i
```

<a id="sym-1838111"></a>

## cgltf_parse_json_animation_channel

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5578 · function

```
int cgltf_parse_json_animation_channel(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_animation_channel * out_channel)
```

AST · строки 5578–5667

```
5580 Операция — (void)options
5581 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5583 Объявляет — int size = tokens[i].size;
5584 Операция — ++i
5586 Цикл — for (int j = 0; j < size; ++j)
5588   Вызывает CGLTF_CHECK_KEY(tokens[i])
5590   Если (cgltf_json_strcmp(tokens+i, json_chunk, "sampler") == 0)
5592     Операция — ++i
5593     Записывает в out_channel->sampler значение CGLTF_PTRINDEX(cgltf_animation_sampler, cgltf_json_to_int(tokens + i, json_chunk))
5594     Операция — ++i
5596   Иначе
5596     Если (cgltf_json_strcmp(tokens+i, json_chunk, "target") == 0)
5598       Операция — ++i
5600       Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5602       Объявляет — int target_size = tokens[i].size;
5603       Операция — ++i
5605       Цикл — for (int k = 0; k < target_size; ++k)
5607         Вызывает CGLTF_CHECK_KEY(tokens[i])
5609         Если (cgltf_json_strcmp(tokens+i, json_chunk, "node") == 0)
5611           Операция — ++i
5612           Записывает в out_channel->target_node значение CGLTF_PTRINDEX(cgltf_node, cgltf_json_to_int(tokens + i, json_chunk))
5613           Операция — ++i
5615         Иначе
5615           Если (cgltf_json_strcmp(tokens+i, json_chunk, "path") == 0)
5617             Операция — ++i
5618             Если (cgltf_json_strcmp(tokens+i, json_chunk, "translation") == 0)
5620               Записывает в out_channel->target_path значение cgltf_animation_path_type_translation
5622             Иначе
5622               Если (cgltf_json_strcmp(tokens+i, json_chunk, "rotation") == 0)
5624                 Записывает в out_channel->target_path значение cgltf_animation_path_type_rotation
5626               Иначе
5626                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "scale") == 0)
5628                   Записывает в out_channel->target_path значение cgltf_animation_path_type_scale
5630                 Иначе
5630                   Если (cgltf_json_strcmp(tokens+i, json_chunk, "weights") == 0)
5632                     Записывает в out_channel->target_path значение cgltf_animation_path_type_weights
5634             Операция — ++i
5636           Иначе
5636             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5638               Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_channel->extras)
5640             Иначе
5640               Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5642                 Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_channel->extensions_count, &out_channel->extensions)
5644               Иначе
5646                 Записывает в i значение cgltf_skip_json(tokens, i+1)
5649         Если (i < 0)
5651           Возвращает i
5655     Иначе
5657       Записывает в i значение cgltf_skip_json(tokens, i+1)
5660   Если (i < 0)
5662     Возвращает i
5666 Возвращает i
```

<a id="sym-1838112"></a>

## cgltf_parse_json_animation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5669 · function

```
int cgltf_parse_json_animation(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_animation * out_animation)
```

AST · строки 5669–5738

```
5671 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5673 Объявляет — int size = tokens[i].size;
5674 Операция — ++i
5676 Цикл — for (int j = 0; j < size; ++j)
5678   Вызывает CGLTF_CHECK_KEY(tokens[i])
5680   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
5682     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_animation->name)
5684   Иначе
5684     Если (cgltf_json_strcmp(tokens+i, json_chunk, "samplers") == 0)
5686       Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_animation_sampler), (void**)&out_animation->samplers, &out_animation->samplers_count)
5687       Если (i < 0)
5689         Возвращает i
5692       Цикл — for (cgltf_size k = 0; k < out_animation->samplers_count; ++k)
5694         Записывает в i значение cgltf_parse_json_animation_sampler(options, tokens, i, json_chunk, &out_animation->samplers[k])
5695         Если (i < 0)
5697           Возвращает i
5701     Иначе
5701       Если (cgltf_json_strcmp(tokens+i, json_chunk, "channels") == 0)
5703         Записывает в i значение cgltf_parse_json_array(options, tokens, i + 1, json_chunk, sizeof(cgltf_animation_channel), (void**)&out_animation->channels, &out_animation->channels_count)
5704         Если (i < 0)
5706           Возвращает i
5709         Цикл — for (cgltf_size k = 0; k < out_animation->channels_count; ++k)
5711           Записывает в i значение cgltf_parse_json_animation_channel(options, tokens, i, json_chunk, &out_animation->channels[k])
5712           Если (i < 0)
5714             Возвращает i
5718       Иначе
5718         Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5720           Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_animation->extras)
5722         Иначе
5722           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5724             Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_animation->extensions_count, &out_animation->extensions)
5726           Иначе
5728             Записывает в i значение cgltf_skip_json(tokens, i+1)
5731   Если (i < 0)
5733     Возвращает i
5737 Возвращает i
```

<a id="sym-1838113"></a>

## cgltf_parse_json_animations

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5740 · function

```
int cgltf_parse_json_animations(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5740–5757

```
5742 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_animation), (void**)&out_data->animations, &out_data->animations_count)
5743 Если (i < 0)
5745   Возвращает i
5748 Цикл — for (cgltf_size j = 0; j < out_data->animations_count; ++j)
5750   Записывает в i значение cgltf_parse_json_animation(options, tokens, i, json_chunk, &out_data->animations[j])
5751   Если (i < 0)
5753     Возвращает i
5756 Возвращает i
```

<a id="sym-1838114"></a>

## cgltf_parse_json_variant

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5759 · function

```
int cgltf_parse_json_variant(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_material_variant * out_variant)
```

AST · строки 5759–5790

```
5761 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5763 Объявляет — int size = tokens[i].size;
5764 Операция — ++i
5766 Цикл — for (int j = 0; j < size; ++j)
5768   Вызывает CGLTF_CHECK_KEY(tokens[i])
5770   Если (cgltf_json_strcmp(tokens+i, json_chunk, "name") == 0)
5772     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_variant->name)
5774   Иначе
5774     Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5776       Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_variant->extras)
5778     Иначе
5780       Записывает в i значение cgltf_skip_json(tokens, i+1)
5783   Если (i < 0)
5785     Возвращает i
5789 Возвращает i
```

<a id="sym-1838115"></a>

## cgltf_parse_json_variants

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5792 · function

```
int cgltf_parse_json_variants(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5792–5809

```
5794 Записывает в i значение cgltf_parse_json_array(options, tokens, i, json_chunk, sizeof(cgltf_material_variant), (void**)&out_data->variants, &out_data->variants_count)
5795 Если (i < 0)
5797   Возвращает i
5800 Цикл — for (cgltf_size j = 0; j < out_data->variants_count; ++j)
5802   Записывает в i значение cgltf_parse_json_variant(options, tokens, i, json_chunk, &out_data->variants[j])
5803   Если (i < 0)
5805     Возвращает i
5808 Возвращает i
```

<a id="sym-1838116"></a>

## cgltf_parse_json_asset

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5811 · function

```
int cgltf_parse_json_asset(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_asset * out_asset)
```

AST · строки 5811–5863

```
5813 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5815 Объявляет — int size = tokens[i].size;
5816 Операция — ++i
5818 Цикл — for (int j = 0; j < size; ++j)
5820   Вызывает CGLTF_CHECK_KEY(tokens[i])
5822   Если (cgltf_json_strcmp(tokens+i, json_chunk, "copyright") == 0)
5824     Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_asset->copyright)
5826   Иначе
5826     Если (cgltf_json_strcmp(tokens+i, json_chunk, "generator") == 0)
5828       Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_asset->generator)
5830     Иначе
5830       Если (cgltf_json_strcmp(tokens+i, json_chunk, "version") == 0)
5832         Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_asset->version)
5834       Иначе
5834         Если (cgltf_json_strcmp(tokens+i, json_chunk, "minVersion") == 0)
5836           Записывает в i значение cgltf_parse_json_string(options, tokens, i + 1, json_chunk, &out_asset->min_version)
5838         Иначе
5838           Если (cgltf_json_strcmp(tokens + i, json_chunk, "extras") == 0)
5840             Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_asset->extras)
5842           Иначе
5842             Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
5844               Записывает в i значение cgltf_parse_json_unprocessed_extensions(options, tokens, i, json_chunk, &out_asset->extensions_count, &out_asset->extensions)
5846             Иначе
5848               Записывает в i значение cgltf_skip_json(tokens, i+1)
5851   Если (i < 0)
5853     Возвращает i
5857 Если (out_asset->version && CGLTF_ATOF(out_asset->version) < 2)
5859   Возвращает CGLTF_ERROR_LEGACY
5862 Возвращает i
```

<a id="sym-1838117"></a>

## cgltf_num_components

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5865 · function

```
cgltf_size cgltf_num_components(cgltf_type type)
```

AST · строки 5865–5885

```
5866 Выбор ветви — switch (type)
5868   Ветка cgltf_type_vec2
5869     Возвращает 2
5870   Ветка cgltf_type_vec3
5871     Возвращает 3
5872   Ветка cgltf_type_vec4
5873     Возвращает 4
5874   Ветка cgltf_type_mat2
5875     Возвращает 4
5876   Ветка cgltf_type_mat3
5877     Возвращает 9
5878   Ветка cgltf_type_mat4
5879     Возвращает 16
5880   Ветка cgltf_type_invalid
5881   Ветка cgltf_type_scalar
5882   Ветка default
5883     Возвращает 1
```

<a id="sym-1838118"></a>

## cgltf_component_size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5887 · function

```
cgltf_size cgltf_component_size(cgltf_component_type component_type)
```

AST · строки 5887–5903

```
5888 Выбор ветви — switch (component_type)
5890   Ветка cgltf_component_type_r_8
5891   Ветка cgltf_component_type_r_8u
5892     Возвращает 1
5893   Ветка cgltf_component_type_r_16
5894   Ветка cgltf_component_type_r_16u
5895     Возвращает 2
5896   Ветка cgltf_component_type_r_32u
5897   Ветка cgltf_component_type_r_32f
5898     Возвращает 4
5899   Ветка cgltf_component_type_invalid
5900   Ветка default
5901     Возвращает 0
```

<a id="sym-1838119"></a>

## cgltf_calc_size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5905 · function

```
cgltf_size cgltf_calc_size(cgltf_type type,cgltf_component_type component_type)
```

AST · строки 5905–5917

```
5907 Объявляет — cgltf_size component_size = cgltf_component_size(component_type);
5908 Если (type == cgltf_type_mat2 && component_size == 1)
5910   Возвращает 8 * component_size
5912 Иначе
5912   Если (type == cgltf_type_mat3 && (component_size == 1 || component_size == 2))
5914     Возвращает 12 * component_size
5916 Возвращает component_size * cgltf_num_components(type)
```

<a id="sym-1838120"></a>

## cgltf_fixup_pointers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5919 · prototype

```
int cgltf_fixup_pointers(cgltf_data * out_data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838123)

<a id="sym-1838121"></a>

## cgltf_parse_json_root

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 5921 · function

```
int cgltf_parse_json_root(cgltf_options * options,jsmntok_t const * tokens,int i,const uint8_t * json_chunk,cgltf_data * out_data)
```

AST · строки 5921–6110

```
5923 Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
5925 Объявляет — int size = tokens[i].size;
5926 Операция — ++i
5928 Цикл — for (int j = 0; j < size; ++j)
5930   Вызывает CGLTF_CHECK_KEY(tokens[i])
5932   Если (cgltf_json_strcmp(tokens + i, json_chunk, "asset") == 0)
5934     Записывает в i значение cgltf_parse_json_asset(options, tokens, i + 1, json_chunk, &out_data->asset)
5936   Иначе
5936     Если (cgltf_json_strcmp(tokens + i, json_chunk, "meshes") == 0)
5938       Записывает в i значение cgltf_parse_json_meshes(options, tokens, i + 1, json_chunk, out_data)
5940     Иначе
5940       Если (cgltf_json_strcmp(tokens + i, json_chunk, "accessors") == 0)
5942         Записывает в i значение cgltf_parse_json_accessors(options, tokens, i + 1, json_chunk, out_data)
5944       Иначе
5944         Если (cgltf_json_strcmp(tokens + i, json_chunk, "bufferViews") == 0)
5946           Записывает в i значение cgltf_parse_json_buffer_views(options, tokens, i + 1, json_chunk, out_data)
5948         Иначе
5948           Если (cgltf_json_strcmp(tokens + i, json_chunk, "buffers") == 0)
5950             Записывает в i значение cgltf_parse_json_buffers(options, tokens, i + 1, json_chunk, out_data)
5952           Иначе
5952             Если (cgltf_json_strcmp(tokens + i, json_chunk, "materials") == 0)
5954               Записывает в i значение cgltf_parse_json_materials(options, tokens, i + 1, json_chunk, out_data)
5956             Иначе
5956               Если (cgltf_json_strcmp(tokens + i, json_chunk, "images") == 0)
5958                 Записывает в i значение cgltf_parse_json_images(options, tokens, i + 1, json_chunk, out_data)
5960               Иначе
5960                 Если (cgltf_json_strcmp(tokens + i, json_chunk, "textures") == 0)
5962                   Записывает в i значение cgltf_parse_json_textures(options, tokens, i + 1, json_chunk, out_data)
5964                 Иначе
5964                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "samplers") == 0)
5966                     Записывает в i значение cgltf_parse_json_samplers(options, tokens, i + 1, json_chunk, out_data)
5968                   Иначе
5968                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "skins") == 0)
5970                       Записывает в i значение cgltf_parse_json_skins(options, tokens, i + 1, json_chunk, out_data)
5972                     Иначе
5972                       Если (cgltf_json_strcmp(tokens + i, json_chunk, "cameras") == 0)
5974                         Записывает в i значение cgltf_parse_json_cameras(options, tokens, i + 1, json_chunk, out_data)
5976                       Иначе
5976                         Если (cgltf_json_strcmp(tokens + i, json_chunk, "nodes") == 0)
5978                           Записывает в i значение cgltf_parse_json_nodes(options, tokens, i + 1, json_chunk, out_data)
5980                         Иначе
5980                           Если (cgltf_json_strcmp(tokens + i, json_chunk, "scenes") == 0)
5982                             Записывает в i значение cgltf_parse_json_scenes(options, tokens, i + 1, json_chunk, out_data)
5984                           Иначе
5984                             Если (cgltf_json_strcmp(tokens + i, json_chunk, "scene") == 0)
5986                               Операция — ++i
5987                               Записывает в out_data->scene значение CGLTF_PTRINDEX(cgltf_scene, cgltf_json_to_int(tokens + i, json_chunk))
5988                               Операция — ++i
5990                             Иначе
5990                               Если (cgltf_json_strcmp(tokens + i, json_chunk, "animations") == 0)
5992                                 Записывает в i значение cgltf_parse_json_animations(options, tokens, i + 1, json_chunk, out_data)
5994                               Иначе
5994                                 Если (cgltf_json_strcmp(tokens+i, json_chunk, "extras") == 0)
5996                                   Записывает в i значение cgltf_parse_json_extras(tokens, i + 1, json_chunk, &out_data->extras)
5998                                 Иначе
5998                                   Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensions") == 0)
6000                                     Операция — ++i
6002                                     Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
6003                                     Если (out_data->data_extensions)
6005                                       Возвращает CGLTF_ERROR_JSON
6008                                     Объявляет — int extensions_size = tokens[i].size;
6009                                     Записывает в out_data->data_extensions_count значение 0
6010                                     Записывает в out_data->data_extensions значение (cgltf_extension*)cgltf_calloc(options, sizeof(cgltf_extension), extensions_size)
6012                                     Если (!out_data->data_extensions)
6014                                       Возвращает CGLTF_ERROR_NOMEM
6017                                     Операция — ++i
6019                                     Цикл — for (int k = 0; k < extensions_size; ++k)
6021                                       Вызывает CGLTF_CHECK_KEY(tokens[i])
6023                                       Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_lights_punctual") == 0)
6025                                         Операция — ++i
6027                                         Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
6029                                         Объявляет — int data_size = tokens[i].size;
6030                                         Операция — ++i
6032                                         Цикл — for (int m = 0; m < data_size; ++m)
6034                                           Вызывает CGLTF_CHECK_KEY(tokens[i])
6036                                           Если (cgltf_json_strcmp(tokens + i, json_chunk, "lights") == 0)
6038                                             Записывает в i значение cgltf_parse_json_lights(options, tokens, i + 1, json_chunk, out_data)
6040                                           Иначе
6042                                             Записывает в i значение cgltf_skip_json(tokens, i + 1)
6045                                           Если (i < 0)
6047                                             Возвращает i
6051                                       Иначе
6051                                         Если (cgltf_json_strcmp(tokens+i, json_chunk, "KHR_materials_variants") == 0)
6053                                           Операция — ++i
6055                                           Вызывает CGLTF_CHECK_TOKTYPE(tokens[i], JSMN_OBJECT)
6057                                           Объявляет — int data_size = tokens[i].size;
6058                                           Операция — ++i
6060                                           Цикл — for (int m = 0; m < data_size; ++m)
6062                                             Вызывает CGLTF_CHECK_KEY(tokens[i])
6064                                             Если (cgltf_json_strcmp(tokens + i, json_chunk, "variants") == 0)
6066                                               Записывает в i значение cgltf_parse_json_variants(options, tokens, i + 1, json_chunk, out_data)
6068                                             Иначе
6070                                               Записывает в i значение cgltf_skip_json(tokens, i + 1)
6073                                             Если (i < 0)
6075                                               Возвращает i
6079                                         Иначе
6081                                           Записывает в i значение cgltf_parse_json_unprocessed_extension(options, tokens, i, json_chunk, &(out_data->data_extensions[out_data->data_extensions_count++]))
6084                                       Если (i < 0)
6086                                         Возвращает i
6090                                   Иначе
6090                                     Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensionsUsed") == 0)
6092                                       Записывает в i значение cgltf_parse_json_string_array(options, tokens, i + 1, json_chunk, &out_data->extensions_used, &out_data->extensions_used_count)
6094                                     Иначе
6094                                       Если (cgltf_json_strcmp(tokens + i, json_chunk, "extensionsRequired") == 0)
6096                                         Записывает в i значение cgltf_parse_json_string_array(options, tokens, i + 1, json_chunk, &out_data->extensions_required, &out_data->extensions_required_count)
6098                                       Иначе
6100                                         Записывает в i значение cgltf_skip_json(tokens, i + 1)
6103   Если (i < 0)
6105     Возвращает i
6109 Возвращает i
```

<a id="sym-1838122"></a>

## cgltf_parse_json

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6112 · function

```
cgltf_result cgltf_parse_json(cgltf_options * options,const uint8_t * json_chunk,cgltf_size size,cgltf_data ** out_data)
```

AST · строки 6112–6189

```
6114 Объявляет — jsmn_parser parser = { 0, 0, 0 };
6116 Если (options->json_token_count == 0)
6118   Объявляет — int token_count = jsmn_parse(&parser, (const char*)json_chunk, size, NULL, 0);
6120   Если (token_count <= 0)
6122     Возвращает cgltf_result_invalid_json
6125   Записывает в options->json_token_count значение token_count
6128 Объявляет — jsmntok_t* tokens = (jsmntok_t*)options->memory.alloc_func(options->memory.user_data, sizeof(jsmntok_t) * (options->json_token_count + 1));
6130 Если (!tokens)
6132   Возвращает cgltf_result_out_of_memory
6135 Вызывает jsmn_init(&parser)
6137 Объявляет — int token_count = jsmn_parse(&parser, (const char*)json_chunk, size, tokens, options->json_token_count);
6139 Если (token_count <= 0)
6141   Вызывает options->memory.free_func(options->memory.user_data, tokens)
6142   Возвращает cgltf_result_invalid_json
6147 Записывает в tokens[token_count].type значение JSMN_UNDEFINED
6149 Объявляет — cgltf_data* data = (cgltf_data*)options->memory.alloc_func(options->memory.user_data, sizeof(cgltf_data));
6151 Если (!data)
6153   Вызывает options->memory.free_func(options->memory.user_data, tokens)
6154   Возвращает cgltf_result_out_of_memory
6157 Вызывает memset(data, 0, sizeof(cgltf_data))
6158 Записывает в data->memory значение options->memory
6159 Записывает в data->file значение options->file
6161 Объявляет — int i = cgltf_parse_json_root(options, tokens, 0, json_chunk, data);
6163 Вызывает options->memory.free_func(options->memory.user_data, tokens)
6165 Если (i < 0)
6167   Вызывает cgltf_free(data)
6169   Выбор ветви — switch (i)
6171     Ветка CGLTF_ERROR_NOMEM
6171       Возвращает cgltf_result_out_of_memory
6172     Ветка CGLTF_ERROR_LEGACY
6172       Возвращает cgltf_result_legacy_gltf
6173     Ветка default
6173       Возвращает cgltf_result_invalid_gltf
6177 Если (cgltf_fixup_pointers(data) < 0)
6179   Вызывает cgltf_free(data)
6180   Возвращает cgltf_result_invalid_gltf
6183 Записывает в data->json значение (const char*)json_chunk
6184 Записывает в data->json_size значение size
6186 Записывает в *out_data значение data
6188 Возвращает cgltf_result_success
```

<a id="sym-1838123"></a>

## cgltf_fixup_pointers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6191 · function

```
int cgltf_fixup_pointers(cgltf_data * data)
```

AST · строки 6191–6373

```
6193 Цикл — for (cgltf_size i = 0; i < data->meshes_count; ++i)
6195   Цикл — for (cgltf_size j = 0; j < data->meshes[i].primitives_count; ++j)
6197     Вызывает CGLTF_PTRFIXUP(data->meshes[i].primitives[j].indices, data->accessors, data->accessors_count)
6198     Вызывает CGLTF_PTRFIXUP(data->meshes[i].primitives[j].material, data->materials, data->materials_count)
6200     Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].attributes_count; ++k)
6202       Вызывает CGLTF_PTRFIXUP_REQ(data->meshes[i].primitives[j].attributes[k].data, data->accessors, data->accessors_count)
6205     Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].targets_count; ++k)
6207       Цикл — for (cgltf_size m = 0; m < data->meshes[i].primitives[j].targets[k].attributes_count; ++m)
6209         Вызывает CGLTF_PTRFIXUP_REQ(data->meshes[i].primitives[j].targets[k].attributes[m].data, data->accessors, data->accessors_count)
6213     Если (data->meshes[i].primitives[j].has_draco_mesh_compression)
6215       Вызывает CGLTF_PTRFIXUP_REQ(data->meshes[i].primitives[j].draco_mesh_compression.buffer_view, data->buffer_views, data->buffer_views_count)
6216       Цикл — for (cgltf_size m = 0; m < data->meshes[i].primitives[j].draco_mesh_compression.attributes_count; ++m)
6218         Вызывает CGLTF_PTRFIXUP_REQ(data->meshes[i].primitives[j].draco_mesh_compression.attributes[m].data, data->accessors, data->accessors_count)
6222     Цикл — for (cgltf_size k = 0; k < data->meshes[i].primitives[j].mappings_count; ++k)
6224       Вызывает CGLTF_PTRFIXUP_REQ(data->meshes[i].primitives[j].mappings[k].material, data->materials, data->materials_count)
6229 Цикл — for (cgltf_size i = 0; i < data->accessors_count; ++i)
6231   Вызывает CGLTF_PTRFIXUP(data->accessors[i].buffer_view, data->buffer_views, data->buffer_views_count)
6233   Если (data->accessors[i].is_sparse)
6235     Вызывает CGLTF_PTRFIXUP_REQ(data->accessors[i].sparse.indices_buffer_view, data->buffer_views, data->buffer_views_count)
6236     Вызывает CGLTF_PTRFIXUP_REQ(data->accessors[i].sparse.values_buffer_view, data->buffer_views, data->buffer_views_count)
6239   Если (data->accessors[i].buffer_view)
6241     Записывает в data->accessors[i].stride значение data->accessors[i].buffer_view->stride
6244   Если (data->accessors[i].stride == 0)
6246     Записывает в data->accessors[i].stride значение cgltf_calc_size(data->accessors[i].type, data->accessors[i].component_type)
6250 Цикл — for (cgltf_size i = 0; i < data->textures_count; ++i)
6252   Вызывает CGLTF_PTRFIXUP(data->textures[i].image, data->images, data->images_count)
6253   Вызывает CGLTF_PTRFIXUP(data->textures[i].basisu_image, data->images, data->images_count)
6254   Вызывает CGLTF_PTRFIXUP(data->textures[i].sampler, data->samplers, data->samplers_count)
6257 Цикл — for (cgltf_size i = 0; i < data->images_count; ++i)
6259   Вызывает CGLTF_PTRFIXUP(data->images[i].buffer_view, data->buffer_views, data->buffer_views_count)
6262 Цикл — for (cgltf_size i = 0; i < data->materials_count; ++i)
6264   Вызывает CGLTF_PTRFIXUP(data->materials[i].normal_texture.texture, data->textures, data->textures_count)
6265   Вызывает CGLTF_PTRFIXUP(data->materials[i].emissive_texture.texture, data->textures, data->textures_count)
6266   Вызывает CGLTF_PTRFIXUP(data->materials[i].occlusion_texture.texture, data->textures, data->textures_count)
6268   Вызывает CGLTF_PTRFIXUP(data->materials[i].pbr_metallic_roughness.base_color_texture.texture, data->textures, data->textures_count)
6269   Вызывает CGLTF_PTRFIXUP(data->materials[i].pbr_metallic_roughness.metallic_roughness_texture.texture, data->textures, data->textures_count)
6271   Вызывает CGLTF_PTRFIXUP(data->materials[i].pbr_specular_glossiness.diffuse_texture.texture, data->textures, data->textures_count)
6272   Вызывает CGLTF_PTRFIXUP(data->materials[i].pbr_specular_glossiness.specular_glossiness_texture.texture, data->textures, data->textures_count)
6274   Вызывает CGLTF_PTRFIXUP(data->materials[i].clearcoat.clearcoat_texture.texture, data->textures, data->textures_count)
6275   Вызывает CGLTF_PTRFIXUP(data->materials[i].clearcoat.clearcoat_roughness_texture.texture, data->textures, data->textures_count)
6276   Вызывает CGLTF_PTRFIXUP(data->materials[i].clearcoat.clearcoat_normal_texture.texture, data->textures, data->textures_count)
6278   Вызывает CGLTF_PTRFIXUP(data->materials[i].specular.specular_texture.texture, data->textures, data->textures_count)
6279   Вызывает CGLTF_PTRFIXUP(data->materials[i].specular.specular_color_texture.texture, data->textures, data->textures_count)
6281   Вызывает CGLTF_PTRFIXUP(data->materials[i].transmission.transmission_texture.texture, data->textures, data->textures_count)
6283   Вызывает CGLTF_PTRFIXUP(data->materials[i].volume.thickness_texture.texture, data->textures, data->textures_count)
6285   Вызывает CGLTF_PTRFIXUP(data->materials[i].sheen.sheen_color_texture.texture, data->textures, data->textures_count)
6286   Вызывает CGLTF_PTRFIXUP(data->materials[i].sheen.sheen_roughness_texture.texture, data->textures, data->textures_count)
6288   Вызывает CGLTF_PTRFIXUP(data->materials[i].iridescence.iridescence_texture.texture, data->textures, data->textures_count)
6289   Вызывает CGLTF_PTRFIXUP(data->materials[i].iridescence.iridescence_thickness_texture.texture, data->textures, data->textures_count)
6292 Цикл — for (cgltf_size i = 0; i < data->buffer_views_count; ++i)
6294   Вызывает CGLTF_PTRFIXUP_REQ(data->buffer_views[i].buffer, data->buffers, data->buffers_count)
6296   Если (data->buffer_views[i].has_meshopt_compression)
6298     Вызывает CGLTF_PTRFIXUP_REQ(data->buffer_views[i].meshopt_compression.buffer, data->buffers, data->buffers_count)
6302 Цикл — for (cgltf_size i = 0; i < data->skins_count; ++i)
6304   Цикл — for (cgltf_size j = 0; j < data->skins[i].joints_count; ++j)
6306     Вызывает CGLTF_PTRFIXUP_REQ(data->skins[i].joints[j], data->nodes, data->nodes_count)
6309   Вызывает CGLTF_PTRFIXUP(data->skins[i].skeleton, data->nodes, data->nodes_count)
6310   Вызывает CGLTF_PTRFIXUP(data->skins[i].inverse_bind_matrices, data->accessors, data->accessors_count)
6313 Цикл — for (cgltf_size i = 0; i < data->nodes_count; ++i)
6315   Цикл — for (cgltf_size j = 0; j < data->nodes[i].children_count; ++j)
6317     Вызывает CGLTF_PTRFIXUP_REQ(data->nodes[i].children[j], data->nodes, data->nodes_count)
6319     Если (data->nodes[i].children[j]->parent)
6321       Возвращает CGLTF_ERROR_JSON
6324     Записывает в data->nodes[i].children[j]->parent значение &data->nodes[i]
6327   Вызывает CGLTF_PTRFIXUP(data->nodes[i].mesh, data->meshes, data->meshes_count)
6328   Вызывает CGLTF_PTRFIXUP(data->nodes[i].skin, data->skins, data->skins_count)
6329   Вызывает CGLTF_PTRFIXUP(data->nodes[i].camera, data->cameras, data->cameras_count)
6330   Вызывает CGLTF_PTRFIXUP(data->nodes[i].light, data->lights, data->lights_count)
6332   Если (data->nodes[i].has_mesh_gpu_instancing)
6334     Вызывает CGLTF_PTRFIXUP_REQ(data->nodes[i].mesh_gpu_instancing.buffer_view, data->buffer_views, data->buffer_views_count)
6335     Цикл — for (cgltf_size m = 0; m < data->nodes[i].mesh_gpu_instancing.attributes_count; ++m)
6337       Вызывает CGLTF_PTRFIXUP_REQ(data->nodes[i].mesh_gpu_instancing.attributes[m].data, data->accessors, data->accessors_count)
6342 Цикл — for (cgltf_size i = 0; i < data->scenes_count; ++i)
6344   Цикл — for (cgltf_size j = 0; j < data->scenes[i].nodes_count; ++j)
6346     Вызывает CGLTF_PTRFIXUP_REQ(data->scenes[i].nodes[j], data->nodes, data->nodes_count)
6348     Если (data->scenes[i].nodes[j]->parent)
6350       Возвращает CGLTF_ERROR_JSON
6355 Вызывает CGLTF_PTRFIXUP(data->scene, data->scenes, data->scenes_count)
6357 Цикл — for (cgltf_size i = 0; i < data->animations_count; ++i)
6359   Цикл — for (cgltf_size j = 0; j < data->animations[i].samplers_count; ++j)
6361     Вызывает CGLTF_PTRFIXUP_REQ(data->animations[i].samplers[j].input, data->accessors, data->accessors_count)
6362     Вызывает CGLTF_PTRFIXUP_REQ(data->animations[i].samplers[j].output, data->accessors, data->accessors_count)
6365   Цикл — for (cgltf_size j = 0; j < data->animations[i].channels_count; ++j)
6367     Вызывает CGLTF_PTRFIXUP_REQ(data->animations[i].channels[j].sampler, data->animations[i].samplers, data->animations[i].samplers_count)
6368     Вызывает CGLTF_PTRFIXUP(data->animations[i].channels[j].target_node, data->nodes, data->nodes_count)
6372 Возвращает 0
```

<a id="sym-1838124"></a>

## jsmn_alloc_token

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6404 · function

```
jsmntok_t * jsmn_alloc_token(jsmn_parser * parser,jsmntok_t * tokens,size_t num_tokens)
```

AST · строки 6404–6417

```
6406 Объявляет — jsmntok_t *tok;
6407 Если (parser->toknext >= num_tokens)
6408   Возвращает NULL
6410 Записывает в tok значение &tokens[parser->toknext++]
6411 Записывает в tok->start значение tok->end = -1
6412 Записывает в tok->size значение 0
6413 Ветка препроцессора — #ifdef JSMN_PARENT_LINKS
6414   Записывает в tok->parent значение -1
6416 Возвращает tok
```

<a id="sym-1838125"></a>

## jsmn_fill_token

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6422 · function

```
void jsmn_fill_token(jsmntok_t * token,jsmntype_t type,int start,int end)
```

AST · строки 6422–6428

```
6424 Записывает в token->type значение type
6425 Записывает в token->start значение start
6426 Записывает в token->end значение end
6427 Записывает в token->size значение 0
```

<a id="sym-1838126"></a>

## jsmn_parse_primitive

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6433 · function

```
int jsmn_parse_primitive(jsmn_parser * parser,const char * js,size_t len,jsmntok_t * tokens,size_t num_tokens)
```

AST · строки 6433–6477

```
6435 Объявляет — jsmntok_t *token;
6436 Объявляет — int start;
6438 Записывает в start значение parser->pos
6440 Цикл — for (; parser->pos < len && js[parser->pos] != '\0'; parser->pos++)
6441   Выбор ветви — switch (js[parser->pos])
6442     Ветка препроцессора — #ifndef JSMN_STRICT
6444       Ветка ':'
6446     Ветка '\t'
6446     Ветка '\r'
6446     Ветка '\n'
6446     Ветка ' '
6447     Ветка ','
6447     Ветка ']'
6447     Ветка '}'
6448       Переходит к метке — goto found;
6450   Если (js[parser->pos] < 32 || js[parser->pos] >= 127)
6451     Записывает в parser->pos значение start
6452     Возвращает JSMN_ERROR_INVAL
6455 Ветка препроцессора — #ifdef JSMN_STRICT
6457   Записывает в parser->pos значение start
6458   Возвращает JSMN_ERROR_PART
6461 Операция — found: if (tokens == NULL) { parser->pos--; return 0; }
6466 Записывает в token значение jsmn_alloc_token(parser, tokens, num_tokens)
6467 Если (token == NULL)
6468   Записывает в parser->pos значение start
6469   Возвращает JSMN_ERROR_NOMEM
6471 Вызывает jsmn_fill_token(token, JSMN_PRIMITIVE, start, parser->pos)
6472 Ветка препроцессора — #ifdef JSMN_PARENT_LINKS
6473   Записывает в token->parent значение parser->toksuper
6475 Операция — parser->pos--
6476 Возвращает 0
```

<a id="sym-1838127"></a>

## jsmn_parse_string

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6482 · function

```
int jsmn_parse_string(jsmn_parser * parser,const char * js,size_t len,jsmntok_t * tokens,size_t num_tokens)
```

AST · строки 6482–6544

```
6484 Объявляет — jsmntok_t *token;
6486 Объявляет — int start = parser->pos;
6488 Операция — parser->pos++
6491 Цикл — for (; parser->pos < len && js[parser->pos] != '\0'; parser->pos++)
6492   Объявляет — char c = js[parser->pos];
6495   Если (c == '\"')
6496     Если (tokens == NULL)
6497       Возвращает 0
6499     Записывает в token значение jsmn_alloc_token(parser, tokens, num_tokens)
6500     Если (token == NULL)
6501       Записывает в parser->pos значение start
6502       Возвращает JSMN_ERROR_NOMEM
6504     Вызывает jsmn_fill_token(token, JSMN_STRING, start+1, parser->pos)
6505     Ветка препроцессора — #ifdef JSMN_PARENT_LINKS
6506       Записывает в token->parent значение parser->toksuper
6508     Возвращает 0
6512   Если (c == '\\' && parser->pos + 1 < len)
6513     Объявляет — int i;
6514     Операция — parser->pos++
6515     Выбор ветви — switch (js[parser->pos])
6517       Ветка '\"'
6517       Ветка '/'
6517       Ветка '\\'
6517       Ветка 'b'
6518       Ветка 'f'
6518       Ветка 'r'
6518       Ветка 'n'
6518       Ветка 't'
6519         Выходит из ближайшего цикла или switch — break;
6521       Ветка 'u'
6522         Операция — parser->pos++
6523         Цикл — for(i = 0; i < 4 && parser->pos < len && js[parser->pos] != '\0'; i++)
6525           Если (!((js[parser->pos] >= 48 && js[parser->pos] <= 57) || /* 0-9 */ (js[parser->pos] >= 65 && js[parser->pos] <= 70) || /* A-F */ (js[parser->pos] >= 97 && js[parser->pos] <= 102)))
6528             Записывает в parser->pos значение start
6529             Возвращает JSMN_ERROR_INVAL
6531           Операция — parser->pos++
6533         Операция — parser->pos--
6534         Выходит из ближайшего цикла или switch — break;
6536       Ветка default
6537         Записывает в parser->pos значение start
6538         Возвращает JSMN_ERROR_INVAL
6542 Записывает в parser->pos значение start
6543 Возвращает JSMN_ERROR_PART
```

<a id="sym-1838128"></a>

## jsmn_parse

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6549 · function

```
int jsmn_parse(jsmn_parser * parser,const char * js,size_t len,jsmntok_t * tokens,size_t num_tokens)
```

AST · строки 6549–6701

```
6551 Объявляет — int r;
6552 Объявляет — int i;
6553 Объявляет — jsmntok_t *token;
6554 Объявляет — int count = parser->toknext;
6556 Цикл — for (; parser->pos < len && js[parser->pos] != '\0'; parser->pos++)
6557   Объявляет — char c;
6558   Объявляет — jsmntype_t type;
6560   Записывает в c значение js[parser->pos]
6561   Выбор ветви — switch (c)
6562     Ветка '{'
6562     Ветка '['
6563       Операция — count++
6564       Если (tokens == NULL)
6565         Выходит из ближайшего цикла или switch — break;
6567       Записывает в token значение jsmn_alloc_token(parser, tokens, num_tokens)
6568       Если (token == NULL)
6569         Возвращает JSMN_ERROR_NOMEM
6570       Если (parser->toksuper != -1)
6571         Операция — tokens[parser->toksuper].size++
6572         Ветка препроцессора — #ifdef JSMN_PARENT_LINKS
6573           Записывает в token->parent значение parser->toksuper
6576       Записывает в token->type значение (c == '{' ? JSMN_OBJECT : JSMN_ARRAY)
6577       Записывает в token->start значение parser->pos
6578       Записывает в parser->toksuper значение parser->toknext - 1
6579       Выходит из ближайшего цикла или switch — break;
6580     Ветка '}'
6580     Ветка ']'
6581       Если (tokens == NULL)
6582         Выходит из ближайшего цикла или switch — break;
6583       Записывает в type значение (c == '}' ? JSMN_OBJECT : JSMN_ARRAY)
6584     Ветка препроцессора — #ifdef JSMN_PARENT_LINKS
6585       Если (parser->toknext < 1)
6586         Возвращает JSMN_ERROR_INVAL
6588       Записывает в token значение &tokens[parser->toknext - 1]
6589       Цикл — for (;;)
6590         Если (token->start != -1 && token->end == -1)
6591           Если (token->type != type)
6592             Возвращает JSMN_ERROR_INVAL
6594           Записывает в token->end значение parser->pos + 1
6595           Записывает в parser->toksuper значение token->parent
6596           Выходит из ближайшего цикла или switch — break;
6598         Если (token->parent == -1)
6599           Если (token->type != type || parser->toksuper == -1)
6600             Возвращает JSMN_ERROR_INVAL
6602           Выходит из ближайшего цикла или switch — break;
6604         Записывает в token значение &tokens[token->parent]
6606       Ветка препроцессора — #else
6607         Цикл — for (i = parser->toknext - 1; i >= 0; i--)
6608           Записывает в token значение &tokens[i]
6609           Если (token->start != -1 && token->end == -1)
6610             Если (token->type != type)
6611               Возвращает JSMN_ERROR_INVAL
6613             Записывает в parser->toksuper значение -1
6614             Записывает в token->end значение parser->pos + 1
6615             Выходит из ближайшего цикла или switch — break;
6619         Если (i == -1)
6619           Возвращает JSMN_ERROR_INVAL
6620         Цикл — for (; i >= 0; i--)
6621           Записывает в token значение &tokens[i]
6622           Если (token->start != -1 && token->end == -1)
6623             Записывает в parser->toksuper значение i
6624             Выходит из ближайшего цикла или switch — break;
6628     Выходит из ближайшего цикла или switch — break;
6629     Ветка '\"'
6630       Записывает в r значение jsmn_parse_string(parser, js, len, tokens, num_tokens)
6631       Если (r < 0)
6631         Возвращает r
6632       Операция — count++
6633       Если (parser->toksuper != -1 && tokens != NULL)
6634         Операция — tokens[parser->toksuper].size++
6635       Выходит из ближайшего цикла или switch — break;
6636     Ветка '\t'
6636     Ветка '\r'
6636     Ветка '\n'
6636     Ветка ' '
6637       Выходит из ближайшего цикла или switch — break;
6638     Ветка ':'
6639       Записывает в parser->toksuper значение parser->toknext - 1
6640       Выходит из ближайшего цикла или switch — break;
6641     Ветка ','
6642       Если (tokens != NULL && parser->toksuper != -1 && tokens[parser->toksuper].type != JSMN_ARRAY && tokens[parser->toksuper].type != JSMN_OBJECT)
6645         Ветка препроцессора — #ifdef JSMN_PARENT_LINKS
6646           Записывает в parser->toksuper значение tokens[parser->toksuper].parent
6647           Ветка препроцессора — #else
6648             Цикл — for (i = parser->toknext - 1; i >= 0; i--)
6649               Если (tokens[i].type == JSMN_ARRAY || tokens[i].type == JSMN_OBJECT)
6650                 Если (tokens[i].start != -1 && tokens[i].end == -1)
6651                   Записывает в parser->toksuper значение i
6652                   Выходит из ближайшего цикла или switch — break;
6658       Выходит из ближайшего цикла или switch — break;
6659     Ветка препроцессора — #ifdef JSMN_STRICT
6661       Ветка '-'
6661       Ветка '0'
6661       Ветка '1'
6661       Ветка '2'
6661       Ветка '3'
6661       Ветка '4'
6662       Ветка '5'
6662       Ветка '6'
6662       Ветка '7'
6662       Ветка '8'
6662       Ветка '9'
6663       Ветка 't'
6663       Ветка 'f'
6663       Ветка 'n'
6665         Если (tokens != NULL && parser->toksuper != -1)
6666           Объявляет — jsmntok_t *t = &tokens[parser->toksuper];
6667           Если (t->type == JSMN_OBJECT || (t->type == JSMN_STRING && t->size != 0))
6669             Возвращает JSMN_ERROR_INVAL
6672       Ветка препроцессора — #else
6674         Ветка default
6676     Записывает в r значение jsmn_parse_primitive(parser, js, len, tokens, num_tokens)
6677     Если (r < 0)
6677       Возвращает r
6678     Операция — count++
6679     Если (parser->toksuper != -1 && tokens != NULL)
6680       Операция — tokens[parser->toksuper].size++
6681     Выходит из ближайшего цикла или switch — break;
6683     Ветка препроцессора — #ifdef JSMN_STRICT
6685       Ветка default
6686         Возвращает JSMN_ERROR_INVAL
6691 Если (tokens != NULL)
6692   Цикл — for (i = parser->toknext - 1; i >= 0; i--)
6694     Если (tokens[i].start != -1 && tokens[i].end == -1)
6695       Возвращает JSMN_ERROR_PART
6700 Возвращает count
```

<a id="sym-1838129"></a>

## jsmn_init

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 6707 · function

```
void jsmn_init(jsmn_parser * parser)
```

AST · строки 6707–6711

```
6708 Записывает в parser->pos значение 0
6709 Записывает в parser->toknext значение 0
6710 Записывает в parser->toksuper значение -1
```

<a id="sym-1838130"></a>

## stbi_load_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 373 · prototype

```
STBIDEF stbi_uc * stbi_load_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838246)

<a id="sym-1838131"></a>

## stbi_load_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 374 · prototype

```
STBIDEF stbi_uc * stbi_load_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838247)

<a id="sym-1838132"></a>

## stbi_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 377 · prototype

```
STBIDEF stbi_uc * stbi_load(char const * filename,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838240)

<a id="sym-1838133"></a>

## stbi_load_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 378 · prototype

```
STBIDEF stbi_uc * stbi_load_from_file(FILE * f,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838241)

<a id="sym-1838134"></a>

## stbi_load_gif_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 383 · prototype

```
STBIDEF stbi_uc * stbi_load_gif_from_memory(stbi_uc const * buffer,int len,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838248)

<a id="sym-1838135"></a>

## stbi_convert_wchar_to_utf8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 387 · prototype

```
STBIDEF int stbi_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838238)

<a id="sym-1838136"></a>

## stbi_load_16_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 395 · prototype

```
STBIDEF stbi_us * stbi_load_16_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838244)

<a id="sym-1838137"></a>

## stbi_load_16_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 396 · prototype

```
STBIDEF stbi_us * stbi_load_16_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838245)

<a id="sym-1838138"></a>

## stbi_load_16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 399 · prototype

```
STBIDEF stbi_us * stbi_load_16(char const * filename,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838243)

<a id="sym-1838139"></a>

## stbi_load_from_file_16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 400 · prototype

```
STBIDEF stbi_us * stbi_load_from_file_16(FILE * f,int * x,int * y,int * channels_in_file,int desired_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838140"></a>

## stbi_loadf_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 408 · prototype

```
STBIDEF float * stbi_loadf_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838250)

<a id="sym-1838141"></a>

## stbi_loadf_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 409 · prototype

```
STBIDEF float * stbi_loadf_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838251)

<a id="sym-1838142"></a>

## stbi_loadf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 412 · prototype

```
STBIDEF float * stbi_loadf(char const * filename,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838252)

<a id="sym-1838143"></a>

## stbi_loadf_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 413 · prototype

```
STBIDEF float * stbi_loadf_from_file(FILE * f,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838253)

<a id="sym-1838144"></a>

## stbi_hdr_to_ldr_gamma

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 418 · prototype

```
STBIDEF void stbi_hdr_to_ldr_gamma(float gamma)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838260)

<a id="sym-1838145"></a>

## stbi_hdr_to_ldr_scale

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 419 · prototype

```
STBIDEF void stbi_hdr_to_ldr_scale(float scale)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838261)

<a id="sym-1838146"></a>

## stbi_ldr_to_hdr_gamma

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 423 · prototype

```
STBIDEF void stbi_ldr_to_hdr_gamma(float gamma)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838258)

<a id="sym-1838147"></a>

## stbi_ldr_to_hdr_scale

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 424 · prototype

```
STBIDEF void stbi_ldr_to_hdr_scale(float scale)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838259)

<a id="sym-1838148"></a>

## stbi_is_hdr_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 428 · prototype

```
STBIDEF int stbi_is_hdr_from_callbacks(stbi_io_callbacks const * clbk,void * user)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838257)

Комментарий исходника

```
stbi_is_hdr is always defined, but always returns false if STBI_NO_HDR
```

<a id="sym-1838149"></a>

## stbi_is_hdr_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 429 · prototype

```
STBIDEF int stbi_is_hdr_from_memory(stbi_uc const * buffer,int len)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838254)

<a id="sym-1838150"></a>

## stbi_is_hdr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 431 · prototype

```
STBIDEF int stbi_is_hdr(char const * filename)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838255)

<a id="sym-1838151"></a>

## stbi_is_hdr_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 432 · prototype

```
STBIDEF int stbi_is_hdr_from_file(FILE * f)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838256)

<a id="sym-1838152"></a>

## stbi_failure_reason

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 438 · prototype

```
STBIDEF const char * stbi_failure_reason(void)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838213)

Комментарий исходника

```
get a VERY brief reason for failure
NOT THREADSAFE
```

<a id="sym-1838153"></a>

## stbi_image_free

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 441 · prototype

```
STBIDEF void stbi_image_free(void * retval_from_stbi_load)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838224)

Комментарий исходника

```
free the loaded image -- this is just free()
```

<a id="sym-1838154"></a>

## stbi_info_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 444 · prototype

```
STBIDEF int stbi_info_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838413)

Комментарий исходника

```
get image dimensions & components without fully decoding
```

<a id="sym-1838155"></a>

## stbi_info_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 445 · prototype

```
STBIDEF int stbi_info_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838414)

<a id="sym-1838156"></a>

## stbi_is_16_bit_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 446 · prototype

```
STBIDEF int stbi_is_16_bit_from_memory(stbi_uc const * buffer,int len)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838415)

<a id="sym-1838157"></a>

## stbi_is_16_bit_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 447 · prototype

```
STBIDEF int stbi_is_16_bit_from_callbacks(stbi_io_callbacks const * clbk,void * user)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838416)

<a id="sym-1838158"></a>

## stbi_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 450 · prototype

```
STBIDEF int stbi_info(char const * filename,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838409)

<a id="sym-1838159"></a>

## stbi_info_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 451 · prototype

```
STBIDEF int stbi_info_from_file(FILE * f,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838410)

<a id="sym-1838160"></a>

## stbi_is_16_bit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 452 · prototype

```
STBIDEF int stbi_is_16_bit(char const * filename)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838411)

<a id="sym-1838161"></a>

## stbi_is_16_bit_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 453 · prototype

```
STBIDEF int stbi_is_16_bit_from_file(FILE * f)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838412)

<a id="sym-1838162"></a>

## stbi_set_unpremultiply_on_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 461 · prototype

```
STBIDEF void stbi_set_unpremultiply_on_load(int flag_true_if_should_unpremultiply)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838347)

Комментарий исходника

```
for image formats that explicitly notate that they have premultiplied alpha,
we just return the colors as stored in the file. set this flag to force
unpremultiplication. results are undefined if the unpremultiply overflow.
```

<a id="sym-1838163"></a>

## stbi_convert_iphone_png_to_rgb

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 465 · prototype

```
STBIDEF void stbi_convert_iphone_png_to_rgb(int flag_true_if_should_convert)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838348)

Комментарий исходника

```
indicate whether we should process iphone images back to canonical format,
or just pass them through "as-is"
```

<a id="sym-1838164"></a>

## stbi_set_flip_vertically_on_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 468 · prototype

```
STBIDEF void stbi_set_flip_vertically_on_load(int flag_true_if_should_flip)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838227)

Комментарий исходника

```
flip the image vertically, so the first pixel in the output array is the bottom left
```

<a id="sym-1838165"></a>

## stbi_zlib_decode_malloc_guesssize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 472 · prototype

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize(const char * buffer,int len,int initial_size,int * outlen)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838333)

<a id="sym-1838166"></a>

## stbi_zlib_decode_malloc_guesssize_headerflag

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 473 · prototype

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize_headerflag(const char * buffer,int len,int initial_size,int * outlen,int parse_header)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838335)

<a id="sym-1838167"></a>

## stbi_zlib_decode_malloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 474 · prototype

```
STBIDEF char * stbi_zlib_decode_malloc(const char * buffer,int len,int * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838168"></a>

## stbi_zlib_decode_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 475 · prototype

```
STBIDEF int stbi_zlib_decode_buffer(char * obuffer,int olen,const char * ibuffer,int ilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838169"></a>

## stbi_zlib_decode_noheader_malloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 477 · prototype

```
STBIDEF char * stbi_zlib_decode_noheader_malloc(const char * buffer,int len,int * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838170"></a>

## stbi_zlib_decode_noheader_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 478 · prototype

```
STBIDEF int stbi_zlib_decode_noheader_buffer(char * obuffer,int olen,const char * ibuffer,int ilen)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838338)

<a id="sym-1838171"></a>

## stbi__cpuid3

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 658 · function

```
int stbi__cpuid3(void)
```

AST · строки 658–663

```
660 Объявляет — int info[4];
661 Вызывает __cpuid(info,1)
662 Возвращает info[3]
```

<a id="sym-1838172"></a>

## stbi__cpuid3

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 665 · function

```
int stbi__cpuid3(void)
```

AST с фрагментами · строки 665–674

```
667 Объявляет — int res;
668 Фрагмент с неоднозначным синтаксисом — __asm
669 Объявляет — mov eax,1 cpuid mov res,edx
673 Возвращает res
```

<a id="sym-1838173"></a>

## stbi__sse2_available

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 680 · function

```
int stbi__sse2_available(void)
```

AST · строки 680–684

```
682 Объявляет — int info3 = stbi__cpuid3();
683 Возвращает ((info3 >> 26) & 1) != 0
```

<a id="sym-1838174"></a>

## stbi__sse2_available

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 691 · function

```
int stbi__sse2_available(void)
```

AST · строки 691–697

```
696 Возвращает 1
```

<a id="sym-1838175"></a>

## stbi__refill_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 741 · prototype

```
void stbi__refill_buffer(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838262)

<a id="sym-1838176"></a>

## stbi__start_mem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 744 · function

```
void stbi__start_mem(stbi__context * s,stbi_uc const * buffer,int len)
```

AST · строки 744–750

```
746 Записывает в s->io.read значение NULL
747 Записывает в s->read_from_callbacks значение 0
748 Записывает в s->img_buffer значение s->img_buffer_original = (stbi_uc *) buffer
749 Записывает в s->img_buffer_end значение s->img_buffer_original_end = (stbi_uc *) buffer+len
```

<a id="sym-1838177"></a>

## stbi__start_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 753 · function

```
void stbi__start_callbacks(stbi__context * s,stbi_io_callbacks * c,void * user)
```

AST · строки 753–762

```
755 Записывает в s->io значение *c
756 Записывает в s->io_user_data значение user
757 Записывает в s->buflen значение sizeof(s->buffer_start)
758 Записывает в s->read_from_callbacks значение 1
759 Записывает в s->img_buffer_original значение s->buffer_start
760 Вызывает stbi__refill_buffer(s)
761 Записывает в s->img_buffer_original_end значение s->img_buffer_end
```

<a id="sym-1838178"></a>

## stbi__stdio_read

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 766 · function

```
int stbi__stdio_read(void * user,char * data,int size)
```

AST · строки 766–769

```
768 Возвращает (int) fread(data,1,size,(FILE*) user)
```

<a id="sym-1838179"></a>

## stbi__stdio_skip

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 771 · function

```
void stbi__stdio_skip(void * user,int n)
```

AST · строки 771–774

```
773 Вызывает fseek((FILE*) user, n, SEEK_CUR)
```

<a id="sym-1838180"></a>

## stbi__stdio_eof

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 776 · function

```
int stbi__stdio_eof(void * user)
```

AST · строки 776–779

```
778 Возвращает feof((FILE*) user)
```

<a id="sym-1838181"></a>

## stbi__start_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 788 · function

```
void stbi__start_file(stbi__context * s,FILE * f)
```

AST · строки 788–791

```
790 Вызывает stbi__start_callbacks(s, &stbi__stdio_callbacks, (void *) f)
```

<a id="sym-1838182"></a>

## stbi__rewind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 797 · function

```
void stbi__rewind(stbi__context * s)
```

AST · строки 797–804

```
802 Записывает в s->img_buffer значение s->img_buffer_original
803 Записывает в s->img_buffer_end значение s->img_buffer_original_end
```

<a id="sym-1838183"></a>

## stbi__jpeg_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 820 · prototype

```
int stbi__jpeg_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838315)

<a id="sym-1838184"></a>

## stbi__jpeg_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 821 · prototype

```
void * stbi__jpeg_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838314)

<a id="sym-1838185"></a>

## stbi__jpeg_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 822 · prototype

```
int stbi__jpeg_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838317)

<a id="sym-1838186"></a>

## stbi__png_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 826 · prototype

```
int stbi__png_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838353)

<a id="sym-1838187"></a>

## stbi__png_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 827 · prototype

```
void * stbi__png_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838352)

<a id="sym-1838188"></a>

## stbi__png_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 828 · prototype

```
int stbi__png_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838355)

<a id="sym-1838189"></a>

## stbi__png_is16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 829 · prototype

```
int stbi__png_is16(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838356)

<a id="sym-1838190"></a>

## stbi__bmp_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 833 · prototype

```
int stbi__bmp_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838358)

<a id="sym-1838191"></a>

## stbi__bmp_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 834 · prototype

```
void * stbi__bmp_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838363)

<a id="sym-1838192"></a>

## stbi__bmp_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 835 · prototype

```
int stbi__bmp_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838396)

<a id="sym-1838193"></a>

## stbi__tga_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 839 · prototype

```
int stbi__tga_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838366)

<a id="sym-1838194"></a>

## stbi__tga_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 840 · prototype

```
void * stbi__tga_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838368)

<a id="sym-1838195"></a>

## stbi__tga_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 841 · prototype

```
int stbi__tga_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838365)

<a id="sym-1838196"></a>

## stbi__psd_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 845 · prototype

```
int stbi__psd_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838369)

<a id="sym-1838197"></a>

## stbi__psd_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 846 · prototype

```
void * stbi__psd_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri,int bpc)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838371)

<a id="sym-1838198"></a>

## stbi__psd_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 847 · prototype

```
int stbi__psd_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838397)

<a id="sym-1838199"></a>

## stbi__psd_is16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 848 · prototype

```
int stbi__psd_is16(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838398)

<a id="sym-1838200"></a>

## stbi__hdr_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 852 · prototype

```
int stbi__hdr_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838391)

<a id="sym-1838201"></a>

## stbi__hdr_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 853 · prototype

```
float * stbi__hdr_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838394)

<a id="sym-1838202"></a>

## stbi__hdr_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 854 · prototype

```
int stbi__hdr_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838395)

<a id="sym-1838203"></a>

## stbi__pic_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 858 · prototype

```
int stbi__pic_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838378)

<a id="sym-1838204"></a>

## stbi__pic_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 859 · prototype

```
void * stbi__pic_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838377)

<a id="sym-1838205"></a>

## stbi__pic_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 860 · prototype

```
int stbi__pic_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838399)

<a id="sym-1838206"></a>

## stbi__gif_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 864 · prototype

```
int stbi__gif_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838380)

<a id="sym-1838207"></a>

## stbi__gif_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 865 · prototype

```
void * stbi__gif_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838388)

<a id="sym-1838208"></a>

## stbi__load_gif_main

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 866 · prototype

```
void * stbi__load_gif_main(stbi__context * s,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838387)

<a id="sym-1838209"></a>

## stbi__gif_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 867 · prototype

```
int stbi__gif_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838389)

<a id="sym-1838210"></a>

## stbi__pnm_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 871 · prototype

```
int stbi__pnm_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838400)

<a id="sym-1838211"></a>

## stbi__pnm_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 872 · prototype

```
void * stbi__pnm_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838401)

<a id="sym-1838212"></a>

## stbi__pnm_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 873 · prototype

```
int stbi__pnm_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838406)

<a id="sym-1838213"></a>

## stbi_failure_reason

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 879 · function

```
STBIDEF const char * stbi_failure_reason(void)
```

AST · строки 879–882

```
881 Возвращает stbi__g_failure_reason
```

<a id="sym-1838214"></a>

## stbi__err

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 884 · function

```
int stbi__err(const char * str)
```

AST · строки 884–888

```
886 Записывает в stbi__g_failure_reason значение str
887 Возвращает 0
```

<a id="sym-1838215"></a>

## stbi__malloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 890 · function

```
void * stbi__malloc(size_t size)
```

Возвращает результат STBI_MALLOC с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–893

```
892 Возвращает STBI_MALLOC(size)
```

<a id="sym-1838216"></a>

## stbi__addsizes_valid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 907 · function

```
int stbi__addsizes_valid(int a,int b)
```

AST · строки 907–915

```
909 Если (b < 0)
909   Возвращает 0
914 Возвращает a <= INT_MAX - b
```

<a id="sym-1838217"></a>

## stbi__mul2sizes_valid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 919 · function

```
int stbi__mul2sizes_valid(int a,int b)
```

AST · строки 919–925

```
921 Если (a < 0 || b < 0)
921   Возвращает 0
922 Если (b == 0)
922   Возвращает 1
924 Возвращает a <= INT_MAX/b
```

<a id="sym-1838218"></a>

## stbi__mad2sizes_valid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 928 · function

```
int stbi__mad2sizes_valid(int a,int b,int add)
```

AST · строки 928–931

```
930 Возвращает stbi__mul2sizes_valid(a, b) && stbi__addsizes_valid(a*b, add)
```

<a id="sym-1838219"></a>

## stbi__mad3sizes_valid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 934 · function

```
int stbi__mad3sizes_valid(int a,int b,int c,int add)
```

AST · строки 934–938

```
936 Возвращает stbi__mul2sizes_valid(a, b) && stbi__mul2sizes_valid(a*b, c) && stbi__addsizes_valid(a*b*c, add)
```

<a id="sym-1838220"></a>

## stbi__mad4sizes_valid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 942 · function

```
int stbi__mad4sizes_valid(int a,int b,int c,int d,int add)
```

AST · строки 942–946

```
944 Возвращает stbi__mul2sizes_valid(a, b) && stbi__mul2sizes_valid(a*b, c) && stbi__mul2sizes_valid(a*b*c, d) && stbi__addsizes_valid(a*b*c*d, add)
```

<a id="sym-1838221"></a>

## stbi__malloc_mad2

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 950 · function

```
void * stbi__malloc_mad2(int a,int b,int add)
```

AST · строки 950–954

```
952 Если (!stbi__mad2sizes_valid(a, b, add))
952   Возвращает NULL
953 Возвращает stbi__malloc(a*b + add)
```

<a id="sym-1838222"></a>

## stbi__malloc_mad3

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 956 · function

```
void * stbi__malloc_mad3(int a,int b,int c,int add)
```

AST · строки 956–960

```
958 Если (!stbi__mad3sizes_valid(a, b, c, add))
958   Возвращает NULL
959 Возвращает stbi__malloc(a*b*c + add)
```

<a id="sym-1838223"></a>

## stbi__malloc_mad4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 963 · function

```
void * stbi__malloc_mad4(int a,int b,int c,int d,int add)
```

AST · строки 963–967

```
965 Если (!stbi__mad4sizes_valid(a, b, c, d, add))
965   Возвращает NULL
966 Возвращает stbi__malloc(a*b*c*d + add)
```

<a id="sym-1838224"></a>

## stbi_image_free

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 985 · function

```
STBIDEF void stbi_image_free(void * retval_from_stbi_load)
```

Передаёт управление STBI_FREE с аргументами retval_from_stbi_load. Сам вызов записан как отдельная инструкция.

AST · строки 985–988

```
987 Вызывает STBI_FREE(retval_from_stbi_load)
```

<a id="sym-1838225"></a>

## stbi__ldr_to_hdr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 991 · prototype

```
float * stbi__ldr_to_hdr(stbi_uc * data,int x,int y,int comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838275)

<a id="sym-1838226"></a>

## stbi__hdr_to_ldr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 995 · prototype

```
stbi_uc * stbi__hdr_to_ldr(float * data,int x,int y,int comp)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838276)

<a id="sym-1838227"></a>

## stbi_set_flip_vertically_on_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1000 · function

```
STBIDEF void stbi_set_flip_vertically_on_load(int flag_true_if_should_flip)
```

Выполняет присваивание stbi__vertically_flip_on_load из flag_true_if_should_flip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1000–1003

```
1002 Записывает в stbi__vertically_flip_on_load значение flag_true_if_should_flip
```

<a id="sym-1838228"></a>

## stbi__load_main

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1005 · function

```
void * stbi__load_main(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri,int bpc)
```

AST · строки 1005–1048

```
1007 Вызывает memset(ri, 0, sizeof(*ri))
1008 Записывает в ri->bits_per_channel значение 8
1009 Записывает в ri->channel_order значение STBI_ORDER_RGB
1010 Записывает в ri->num_channels значение 0
1012 Ветка препроцессора — #ifndef STBI_NO_JPEG
1013   Если (stbi__jpeg_test(s))
1013     Возвращает stbi__jpeg_load(s,x,y,comp,req_comp, ri)
1015 Ветка препроцессора — #ifndef STBI_NO_PNG
1016   Если (stbi__png_test(s))
1016     Возвращает stbi__png_load(s,x,y,comp,req_comp, ri)
1018 Ветка препроцессора — #ifndef STBI_NO_BMP
1019   Если (stbi__bmp_test(s))
1019     Возвращает stbi__bmp_load(s,x,y,comp,req_comp, ri)
1021 Ветка препроцессора — #ifndef STBI_NO_GIF
1022   Если (stbi__gif_test(s))
1022     Возвращает stbi__gif_load(s,x,y,comp,req_comp, ri)
1024 Ветка препроцессора — #ifndef STBI_NO_PSD
1025   Если (stbi__psd_test(s))
1025     Возвращает stbi__psd_load(s,x,y,comp,req_comp, ri, bpc)
1027 Ветка препроцессора — #ifndef STBI_NO_PIC
1028   Если (stbi__pic_test(s))
1028     Возвращает stbi__pic_load(s,x,y,comp,req_comp, ri)
1030 Ветка препроцессора — #ifndef STBI_NO_PNM
1031   Если (stbi__pnm_test(s))
1031     Возвращает stbi__pnm_load(s,x,y,comp,req_comp, ri)
1034 Ветка препроцессора — #ifndef STBI_NO_HDR
1035   Если (stbi__hdr_test(s))
1036     Объявляет — float *hdr = stbi__hdr_load(s, x,y,comp,req_comp, ri);
1037     Возвращает stbi__hdr_to_ldr(hdr, *x, *y, req_comp ? req_comp : *comp)
1041 Ветка препроцессора — #ifndef STBI_NO_TGA
1043   Если (stbi__tga_test(s))
1044     Возвращает stbi__tga_load(s,x,y,comp,req_comp, ri)
1047 Возвращает stbi__errpuc("unknown image type", "Image not of any known type, or corrupt")
```

<a id="sym-1838229"></a>

## stbi__convert_16_to_8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1050 · function

```
stbi_uc * stbi__convert_16_to_8(stbi__uint16 * orig,int w,int h,int channels)
```

AST · строки 1050–1064

```
1052 Объявляет — int i;
1053 Объявляет — int img_len = w * h * channels;
1054 Объявляет — stbi_uc *reduced;
1056 Записывает в reduced значение (stbi_uc *) stbi__malloc(img_len)
1057 Если (reduced == NULL)
1057   Возвращает stbi__errpuc("outofmem", "Out of memory")
1059 Цикл — for (i = 0; i < img_len; ++i)
1060   Записывает в reduced[i] значение (stbi_uc)((orig[i] >> 8) & 0xFF)
1062 Вызывает STBI_FREE(orig)
1063 Возвращает reduced
```

<a id="sym-1838230"></a>

## stbi__convert_8_to_16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1066 · function

```
stbi__uint16 * stbi__convert_8_to_16(stbi_uc * orig,int w,int h,int channels)
```

AST · строки 1066–1080

```
1068 Объявляет — int i;
1069 Объявляет — int img_len = w * h * channels;
1070 Объявляет — stbi__uint16 *enlarged;
1072 Записывает в enlarged значение (stbi__uint16 *) stbi__malloc(img_len*2)
1073 Если (enlarged == NULL)
1073   Возвращает (stbi__uint16 *) stbi__errpuc("outofmem", "Out of memory")
1075 Цикл — for (i = 0; i < img_len; ++i)
1076   Записывает в enlarged[i] значение (stbi__uint16)((orig[i] << 8) + orig[i])
1078 Вызывает STBI_FREE(orig)
1079 Возвращает enlarged
```

<a id="sym-1838231"></a>

## stbi__vertical_flip

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1082 · function

```
void stbi__vertical_flip(void * image,int w,int h,int bytes_per_pixel)
```

AST · строки 1082–1104

```
1084 Объявляет — int row;
1085 Объявляет — size_t bytes_per_row = (size_t)w * bytes_per_pixel;
1086 Объявляет — stbi_uc temp[2048];
1087 Объявляет — stbi_uc *bytes = (stbi_uc *)image;
1089 Цикл — for (row = 0; row < (h>>1); row++)
1090   Объявляет — stbi_uc *row0 = bytes + row*bytes_per_row;
1091   Объявляет — stbi_uc *row1 = bytes + (h - row - 1)*bytes_per_row;
1093   Объявляет — size_t bytes_left = bytes_per_row;
1094   Цикл с условием — while (bytes_left)
1095     Объявляет — size_t bytes_copy = (bytes_left < sizeof(temp)) ? bytes_left : sizeof(temp);
1096     Вызывает memcpy(temp, row0, bytes_copy)
1097     Вызывает memcpy(row0, row1, bytes_copy)
1098     Вызывает memcpy(row1, temp, bytes_copy)
1099     Обновляет row0 операцией += с bytes_copy
1100     Обновляет row1 операцией += с bytes_copy
1101     Обновляет bytes_left операцией -= с bytes_copy
```

<a id="sym-1838232"></a>

## stbi__vertical_flip_slices

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1107 · function

```
void stbi__vertical_flip_slices(void * image,int w,int h,int z,int bytes_per_pixel)
```

AST · строки 1107–1117

```
1109 Объявляет — int slice;
1110 Объявляет — int slice_size = w * h * bytes_per_pixel;
1112 Объявляет — stbi_uc *bytes = (stbi_uc *)image;
1113 Цикл — for (slice = 0; slice < z; ++slice)
1114   Вызывает stbi__vertical_flip(bytes, w, h, bytes_per_pixel)
1115   Обновляет bytes операцией += с slice_size
```

<a id="sym-1838233"></a>

## stbi__load_and_postprocess_8bit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1120 · function

```
unsigned char * stbi__load_and_postprocess_8bit(stbi__context * s,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1120–1142

```
1122 Объявляет — stbi__result_info ri;
1123 Объявляет — void *result = stbi__load_main(s, x, y, comp, req_comp, &ri, 8);
1125 Если (result == NULL)
1126   Возвращает NULL
1128 Если (ri.bits_per_channel != 8)
1129   Вызывает STBI_ASSERT(ri.bits_per_channel == 16)
1130   Записывает в result значение stbi__convert_16_to_8((stbi__uint16 *) result, *x, *y, req_comp == 0 ? *comp : req_comp)
1131   Записывает в ri.bits_per_channel значение 8
1136 Если (stbi__vertically_flip_on_load)
1137   Объявляет — int channels = req_comp ? req_comp : *comp;
1138   Вызывает stbi__vertical_flip(result, *x, *y, channels * sizeof(stbi_uc))
1141 Возвращает (unsigned char *) result
```

<a id="sym-1838234"></a>

## stbi__load_and_postprocess_16bit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1144 · function

```
stbi__uint16 * stbi__load_and_postprocess_16bit(stbi__context * s,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1144–1167

```
1146 Объявляет — stbi__result_info ri;
1147 Объявляет — void *result = stbi__load_main(s, x, y, comp, req_comp, &ri, 16);
1149 Если (result == NULL)
1150   Возвращает NULL
1152 Если (ri.bits_per_channel != 16)
1153   Вызывает STBI_ASSERT(ri.bits_per_channel == 8)
1154   Записывает в result значение stbi__convert_8_to_16((stbi_uc *) result, *x, *y, req_comp == 0 ? *comp : req_comp)
1155   Записывает в ri.bits_per_channel значение 16
1161 Если (stbi__vertically_flip_on_load)
1162   Объявляет — int channels = req_comp ? req_comp : *comp;
1163   Вызывает stbi__vertical_flip(result, *x, *y, channels * sizeof(stbi__uint16))
1166 Возвращает (stbi__uint16 *) result
```

<a id="sym-1838235"></a>

## stbi__float_postprocess

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1170 · function

```
void stbi__float_postprocess(float * result,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1170–1176

```
1172 Если (stbi__vertically_flip_on_load && result != NULL)
1173   Объявляет — int channels = req_comp ? req_comp : *comp;
1174   Вызывает stbi__vertical_flip(result, *x, *y, channels * sizeof(float))
```

<a id="sym-1838236"></a>

## MultiByteToWideChar

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1182 · prototype

```
STBI_EXTERN int __stdcall MultiByteToWideChar(unsigned int cp,unsigned long flags,const char * str,int cbmb,wchar_t * widestr,int cchwide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838237"></a>

## WideCharToMultiByte

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1183 · prototype

```
STBI_EXTERN int __stdcall WideCharToMultiByte(unsigned int cp,unsigned long flags,const wchar_t * widestr,int cchwide,char * str,int cbmb,const char * defchar,int * used_default)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1189](symbols-1839.md#sym-1838238) · [строка 297](symbols-1839.md#sym-1838434)

<a id="sym-1838238"></a>

## stbi_convert_wchar_to_utf8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1187 · function

```
STBIDEF int stbi_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

AST · строки 1187–1190

```
1189 Возвращает WideCharToMultiByte(65001 /* UTF8 */, 0, input, -1, buffer, (int) bufferlen, NULL, NULL)
```

<a id="sym-1838239"></a>

## stbi__fopen

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1193 · function

```
FILE * stbi__fopen(char const * filename,char const * mode)
```

AST · строки 1193–1219

```
1195 Объявляет — FILE *f;
1196 Ветка препроцессора — #if defined(_MSC_VER) && defined(STBI_WINDOWS_UTF8)
1197   Объявляет — wchar_t wMode[64];
1198   Объявляет — wchar_t wFilename[1024];
1199   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, filename, -1, wFilename, sizeof(wFilename)))
1200     Возвращает 0
1202   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, mode, -1, wMode, sizeof(wMode)))
1203     Возвращает 0
1205   Ветка препроцессора — #if _MSC_VER >= 1400
1206     Если (0 != _wfopen_s(&f, wFilename, wMode))
1207       Записывает в f значение 0
1208     Ветка препроцессора — #else
1209       Записывает в f значение _wfopen(wFilename, wMode)
1212   Ветка препроцессора — #elif defined(_MSC_VER) && _MSC_VER >= 1400
1213     Если (0 != fopen_s(&f, filename, mode))
1214       Записывает в f значение 0
1215     Ветка препроцессора — #else
1216       Записывает в f значение fopen(filename, mode)
1218 Возвращает f
```

<a id="sym-1838240"></a>

## stbi_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1222 · function

```
STBIDEF stbi_uc * stbi_load(char const * filename,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1222–1230

```
1224 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1225 Объявляет — unsigned char *result;
1226 Если (!f)
1226   Возвращает stbi__errpuc("can't fopen", "Unable to open file")
1227 Записывает в result значение stbi_load_from_file(f,x,y,comp,req_comp)
1228 Вызывает fclose(f)
1229 Возвращает result
```

<a id="sym-1838241"></a>

## stbi_load_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1232 · function

```
STBIDEF stbi_uc * stbi_load_from_file(FILE * f,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1232–1243

```
1234 Объявляет — unsigned char *result;
1235 Объявляет — stbi__context s;
1236 Вызывает stbi__start_file(&s,f)
1237 Записывает в result значение stbi__load_and_postprocess_8bit(&s,x,y,comp,req_comp)
1238 Если (result)
1240   Вызывает fseek(f, - (int) (s.img_buffer_end - s.img_buffer), SEEK_CUR)
1242 Возвращает result
```

<a id="sym-1838242"></a>

## stbi_load_from_file_16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1245 · function

```
STBIDEF stbi__uint16 * stbi_load_from_file_16(FILE * f,int * x,int * y,int * comp,int req_comp)
```

Границы Ctags · строки 1245–1256

```
1247 Объявляет — stbi__uint16 *result;
1248 Объявляет — stbi__context s;
1249 Вызывает stbi__start_file(&s,f)
1250 Записывает в result значение stbi__load_and_postprocess_16bit(&s,x,y,comp,req_comp)
1251 Если (result)
1253   Вызывает fseek(f, - (int) (s.img_buffer_end - s.img_buffer), SEEK_CUR)
1255 Возвращает result
```

<a id="sym-1838243"></a>

## stbi_load_16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1258 · function

```
STBIDEF stbi_us * stbi_load_16(char const * filename,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1258–1266

```
1260 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1261 Объявляет — stbi__uint16 *result;
1262 Если (!f)
1262   Возвращает (stbi_us *) stbi__errpuc("can't fopen", "Unable to open file")
1263 Записывает в result значение stbi_load_from_file_16(f,x,y,comp,req_comp)
1264 Вызывает fclose(f)
1265 Возвращает result
```

<a id="sym-1838244"></a>

## stbi_load_16_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1271 · function

```
STBIDEF stbi_us * stbi_load_16_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

AST · строки 1271–1276

```
1273 Объявляет — stbi__context s;
1274 Вызывает stbi__start_mem(&s,buffer,len)
1275 Возвращает stbi__load_and_postprocess_16bit(&s,x,y,channels_in_file,desired_channels)
```

<a id="sym-1838245"></a>

## stbi_load_16_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1278 · function

```
STBIDEF stbi_us * stbi_load_16_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

AST · строки 1278–1283

```
1280 Объявляет — stbi__context s;
1281 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *)clbk, user)
1282 Возвращает stbi__load_and_postprocess_16bit(&s,x,y,channels_in_file,desired_channels)
```

<a id="sym-1838246"></a>

## stbi_load_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1285 · function

```
STBIDEF stbi_uc * stbi_load_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1285–1290

```
1287 Объявляет — stbi__context s;
1288 Вызывает stbi__start_mem(&s,buffer,len)
1289 Возвращает stbi__load_and_postprocess_8bit(&s,x,y,comp,req_comp)
```

<a id="sym-1838247"></a>

## stbi_load_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1292 · function

```
STBIDEF stbi_uc * stbi_load_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1292–1297

```
1294 Объявляет — stbi__context s;
1295 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) clbk, user)
1296 Возвращает stbi__load_and_postprocess_8bit(&s,x,y,comp,req_comp)
```

<a id="sym-1838248"></a>

## stbi_load_gif_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1300 · function

```
STBIDEF stbi_uc * stbi_load_gif_from_memory(stbi_uc const * buffer,int len,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

AST · строки 1300–1312

```
1302 Объявляет — unsigned char *result;
1303 Объявляет — stbi__context s;
1304 Вызывает stbi__start_mem(&s,buffer,len)
1306 Записывает в result значение (unsigned char*) stbi__load_gif_main(&s, delays, x, y, z, comp, req_comp)
1307 Если (stbi__vertically_flip_on_load)
1308   Вызывает stbi__vertical_flip_slices( result, *x, *y, *z, *comp )
1311 Возвращает result
```

<a id="sym-1838249"></a>

## stbi__loadf_main

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1316 · function

```
float * stbi__loadf_main(stbi__context * s,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1316–1332

```
1318 Объявляет — unsigned char *data;
1319 Ветка препроцессора — #ifndef STBI_NO_HDR
1320   Если (stbi__hdr_test(s))
1321     Объявляет — stbi__result_info ri;
1322     Объявляет — float *hdr_data = stbi__hdr_load(s,x,y,comp,req_comp, &ri);
1323     Если (hdr_data)
1324       Вызывает stbi__float_postprocess(hdr_data,x,y,comp,req_comp)
1325     Возвращает hdr_data
1328 Записывает в data значение stbi__load_and_postprocess_8bit(s, x, y, comp, req_comp)
1329 Если (data)
1330   Возвращает stbi__ldr_to_hdr(data, *x, *y, req_comp ? req_comp : *comp)
1331 Возвращает stbi__errpf("unknown image type", "Image not of any known type, or corrupt")
```

<a id="sym-1838250"></a>

## stbi_loadf_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1334 · function

```
STBIDEF float * stbi_loadf_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1334–1339

```
1336 Объявляет — stbi__context s;
1337 Вызывает stbi__start_mem(&s,buffer,len)
1338 Возвращает stbi__loadf_main(&s,x,y,comp,req_comp)
```

<a id="sym-1838251"></a>

## stbi_loadf_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1341 · function

```
STBIDEF float * stbi_loadf_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1341–1346

```
1343 Объявляет — stbi__context s;
1344 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) clbk, user)
1345 Возвращает stbi__loadf_main(&s,x,y,comp,req_comp)
```

<a id="sym-1838252"></a>

## stbi_loadf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1349 · function

```
STBIDEF float * stbi_loadf(char const * filename,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1349–1357

```
1351 Объявляет — float *result;
1352 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1353 Если (!f)
1353   Возвращает stbi__errpf("can't fopen", "Unable to open file")
1354 Записывает в result значение stbi_loadf_from_file(f,x,y,comp,req_comp)
1355 Вызывает fclose(f)
1356 Возвращает result
```

<a id="sym-1838253"></a>

## stbi_loadf_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1359 · function

```
STBIDEF float * stbi_loadf_from_file(FILE * f,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1359–1364

```
1361 Объявляет — stbi__context s;
1362 Вызывает stbi__start_file(&s,f)
1363 Возвращает stbi__loadf_main(&s,x,y,comp,req_comp)
```

<a id="sym-1838254"></a>

## stbi_is_hdr_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1373 · function

```
STBIDEF int stbi_is_hdr_from_memory(stbi_uc const * buffer,int len)
```

AST · строки 1373–1384

```
1375 Ветка препроцессора — #ifndef STBI_NO_HDR
1376   Объявляет — stbi__context s;
1377   Вызывает stbi__start_mem(&s,buffer,len)
1378   Возвращает stbi__hdr_test(&s)
1379   Ветка препроцессора — #else
1380     Вызывает STBI_NOTUSED(buffer)
1381     Вызывает STBI_NOTUSED(len)
1382     Возвращает 0
```

<a id="sym-1838255"></a>

## stbi_is_hdr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1387 · function

```
STBIDEF int stbi_is_hdr(char const * filename)
```

AST · строки 1387–1396

```
1389 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1390 Объявляет — int result=0;
1391 Если (f)
1392   Записывает в result значение stbi_is_hdr_from_file(f)
1393   Вызывает fclose(f)
1395 Возвращает result
```

<a id="sym-1838256"></a>

## stbi_is_hdr_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1398 · function

```
STBIDEF int stbi_is_hdr_from_file(FILE * f)
```

AST · строки 1398–1412

```
1400 Ветка препроцессора — #ifndef STBI_NO_HDR
1401   Объявляет — long pos = ftell(f);
1402   Объявляет — int res;
1403   Объявляет — stbi__context s;
1404   Вызывает stbi__start_file(&s,f)
1405   Записывает в res значение stbi__hdr_test(&s)
1406   Вызывает fseek(f, pos, SEEK_SET)
1407   Возвращает res
1408   Ветка препроцессора — #else
1409     Вызывает STBI_NOTUSED(f)
1410     Возвращает 0
```

<a id="sym-1838257"></a>

## stbi_is_hdr_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1415 · function

```
STBIDEF int stbi_is_hdr_from_callbacks(stbi_io_callbacks const * clbk,void * user)
```

AST · строки 1415–1426

```
1417 Ветка препроцессора — #ifndef STBI_NO_HDR
1418   Объявляет — stbi__context s;
1419   Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) clbk, user)
1420   Возвращает stbi__hdr_test(&s)
1421   Ветка препроцессора — #else
1422     Вызывает STBI_NOTUSED(clbk)
1423     Вызывает STBI_NOTUSED(user)
1424     Возвращает 0
```

<a id="sym-1838258"></a>

## stbi_ldr_to_hdr_gamma

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1431 · function

```
STBIDEF void stbi_ldr_to_hdr_gamma(float gamma)
```

Выполняет присваивание stbi__l2h_gamma из gamma. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1431–1431

```
1431 Записывает в stbi__l2h_gamma значение gamma
```

<a id="sym-1838259"></a>

## stbi_ldr_to_hdr_scale

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1432 · function

```
STBIDEF void stbi_ldr_to_hdr_scale(float scale)
```

Выполняет присваивание stbi__l2h_scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1432–1432

```
1432 Записывает в stbi__l2h_scale значение scale
```

<a id="sym-1838260"></a>

## stbi_hdr_to_ldr_gamma

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1437 · function

```
STBIDEF void stbi_hdr_to_ldr_gamma(float gamma)
```

AST · строки 1437–1437

```
1437 Записывает в stbi__h2l_gamma_i значение 1/gamma
```

<a id="sym-1838261"></a>

## stbi_hdr_to_ldr_scale

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1438 · function

```
STBIDEF void stbi_hdr_to_ldr_scale(float scale)
```

AST · строки 1438–1438

```
1438 Записывает в stbi__h2l_scale_i значение 1/scale
```

<a id="sym-1838262"></a>

## stbi__refill_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1453 · function

```
void stbi__refill_buffer(stbi__context * s)
```

AST · строки 1453–1467

```
1455 Объявляет — int n = (s->io.read)(s->io_user_data,(char*)s->buffer_start,s->buflen);
1456 Если (n == 0)
1459   Записывает в s->read_from_callbacks значение 0
1460   Записывает в s->img_buffer значение s->buffer_start
1461   Записывает в s->img_buffer_end значение s->buffer_start+1
1462   Записывает в *s->img_buffer значение 0
1463 Иначе
1464   Записывает в s->img_buffer значение s->buffer_start
1465   Записывает в s->img_buffer_end значение s->buffer_start + n
```

<a id="sym-1838263"></a>

## stbi__get8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1469 · function

```
stbi_inline stbi_uc stbi__get8(stbi__context * s)
```

AST · строки 1469–1478

```
1471 Если (s->img_buffer < s->img_buffer_end)
1472   Возвращает *s->img_buffer++
1473 Если (s->read_from_callbacks)
1474   Вызывает stbi__refill_buffer(s)
1475   Возвращает *s->img_buffer++
1477 Возвращает 0
```

<a id="sym-1838264"></a>

## stbi__at_eof

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1480 · function

```
stbi_inline int stbi__at_eof(stbi__context * s)
```

AST · строки 1480–1490

```
1482 Если (s->io.read)
1483   Если (!(s->io.eof)(s->io_user_data))
1483     Возвращает 0
1486   Если (s->read_from_callbacks == 0)
1486     Возвращает 1
1489 Возвращает s->img_buffer >= s->img_buffer_end
```

<a id="sym-1838265"></a>

## stbi__skip

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1492 · function

```
void stbi__skip(stbi__context * s,int n)
```

AST · строки 1492–1507

```
1494 Если (n < 0)
1495   Записывает в s->img_buffer значение s->img_buffer_end
1496   Завершает вызов без значения
1498 Если (s->io.read)
1499   Объявляет — int blen = (int) (s->img_buffer_end - s->img_buffer);
1500   Если (blen < n)
1501     Записывает в s->img_buffer значение s->img_buffer_end
1502     Вызывает (s->io.skip)(s->io_user_data, n - blen)
1503     Завершает вызов без значения
1506 Обновляет s->img_buffer операцией += с n
```

<a id="sym-1838266"></a>

## stbi__getn

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1509 · function

```
int stbi__getn(stbi__context * s,stbi_uc * buffer,int n)
```

AST · строки 1509–1531

```
1511 Если (s->io.read)
1512   Объявляет — int blen = (int) (s->img_buffer_end - s->img_buffer);
1513   Если (blen < n)
1514     Объявляет — int res, count;
1516     Вызывает memcpy(buffer, s->img_buffer, blen)
1518     Записывает в count значение (s->io.read)(s->io_user_data, (char*) buffer + blen, n - blen)
1519     Записывает в res значение (count == (n-blen))
1520     Записывает в s->img_buffer значение s->img_buffer_end
1521     Возвращает res
1525 Если (s->img_buffer+n <= s->img_buffer_end)
1526   Вызывает memcpy(buffer, s->img_buffer, n)
1527   Обновляет s->img_buffer операцией += с n
1528   Возвращает 1
1529 Иначе
1530   Возвращает 0
```

<a id="sym-1838267"></a>

## stbi__get16be

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1533 · function

```
int stbi__get16be(stbi__context * s)
```

AST · строки 1533–1537

```
1535 Объявляет — int z = stbi__get8(s);
1536 Возвращает (z << 8) + stbi__get8(s)
```

<a id="sym-1838268"></a>

## stbi__get32be

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1539 · function

```
stbi__uint32 stbi__get32be(stbi__context * s)
```

AST · строки 1539–1543

```
1541 Объявляет — stbi__uint32 z = stbi__get16be(s);
1542 Возвращает (z << 16) + stbi__get16be(s)
```

<a id="sym-1838269"></a>

## stbi__get16le

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1548 · function

```
int stbi__get16le(stbi__context * s)
```

AST · строки 1548–1552

```
1550 Объявляет — int z = stbi__get8(s);
1551 Возвращает z + (stbi__get8(s) << 8)
```

<a id="sym-1838270"></a>

## stbi__get32le

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1556 · function

```
stbi__uint32 stbi__get32le(stbi__context * s)
```

AST · строки 1556–1560

```
1558 Объявляет — stbi__uint32 z = stbi__get16le(s);
1559 Возвращает z + (stbi__get16le(s) << 16)
```

<a id="sym-1838271"></a>

## stbi__compute_y

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1577 · function

```
stbi_uc stbi__compute_y(int r,int g,int b)
```

AST · строки 1577–1580

```
1579 Возвращает (stbi_uc) (((r*77) + (g*150) + (29*b)) >> 8)
```

<a id="sym-1838272"></a>

## stbi__convert_format

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1582 · function

```
unsigned char * stbi__convert_format(unsigned char * data,int img_n,int req_comp,unsigned int x,unsigned int y)
```

AST с фрагментами · строки 1582–1624

```
1584 Объявляет — int i,j;
1585 Объявляет — unsigned char *good;
1587 Если (req_comp == img_n)
1587   Возвращает data
1588 Вызывает STBI_ASSERT(req_comp >= 1 && req_comp <= 4)
1590 Записывает в good значение (unsigned char *) stbi__malloc_mad3(req_comp, x, y, 0)
1591 Если (good == NULL)
1592   Вызывает STBI_FREE(data)
1593   Возвращает stbi__errpuc("outofmem", "Out of memory")
1596 Цикл — for (j=0; j < (int) y; ++j)
1597   Объявляет — unsigned char *src = data + j * x * img_n ;
1598   Объявляет — unsigned char *dest = good + j * x * req_comp;
1600   Операция — #define STBI__COMBO(a,b) ((a)*8+(b))
1601   Операция — #define STBI__CASE(a,b) case STBI__COMBO(a,b): for(i=x-1; i >= 0; --i, src += a, dest += b)
1604   Выбор ветви — switch (STBI__COMBO(img_n, req_comp))
1605     Вызывает STBI__CASE(1,2)
1605     Записывает в dest[0] значение src[0]
1605     Записывает в dest[1] значение 255
1605     Выходит из ближайшего цикла или switch — break;
1606     Вызывает STBI__CASE(1,3)
1606     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1606     Выходит из ближайшего цикла или switch — break;
1607     Вызывает STBI__CASE(1,4)
1607     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1607     Записывает в dest[3] значение 255
1607     Выходит из ближайшего цикла или switch — break;
1608     Вызывает STBI__CASE(2,1)
1608     Записывает в dest[0] значение src[0]
1608     Выходит из ближайшего цикла или switch — break;
1609     Вызывает STBI__CASE(2,3)
1609     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1609     Выходит из ближайшего цикла или switch — break;
1610     Вызывает STBI__CASE(2,4)
1610     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1610     Записывает в dest[3] значение src[1]
1610     Выходит из ближайшего цикла или switch — break;
1611     Вызывает STBI__CASE(3,4)
1611     Записывает в dest[0] значение src[0]
1611     Записывает в dest[1] значение src[1]
1611     Записывает в dest[2] значение src[2]
1611     Записывает в dest[3] значение 255
1611     Выходит из ближайшего цикла или switch — break;
1612     Вызывает STBI__CASE(3,1)
1612     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1612     Выходит из ближайшего цикла или switch — break;
1613     Вызывает STBI__CASE(3,2)
1613     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1613     Записывает в dest[1] значение 255
1613     Выходит из ближайшего цикла или switch — break;
1614     Вызывает STBI__CASE(4,1)
1614     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1614     Выходит из ближайшего цикла или switch — break;
1615     Вызывает STBI__CASE(4,2)
1615     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1615     Записывает в dest[1] значение src[3]
1615     Выходит из ближайшего цикла или switch — break;
1616     Вызывает STBI__CASE(4,3)
1616     Записывает в dest[0] значение src[0]
1616     Записывает в dest[1] значение src[1]
1616     Записывает в dest[2] значение src[2]
1616     Выходит из ближайшего цикла или switch — break;
1617     Ветка default
1617       Вызывает STBI_ASSERT(0)
1619   Операция — #undef STBI__CASE
1622 Вызывает STBI_FREE(data)
1623 Возвращает good
```

<a id="sym-1838273"></a>

## stbi__compute_y_16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1626 · function

```
stbi__uint16 stbi__compute_y_16(int r,int g,int b)
```

AST · строки 1626–1629

```
1628 Возвращает (stbi__uint16) (((r*77) + (g*150) + (29*b)) >> 8)
```

<a id="sym-1838274"></a>

## stbi__convert_format16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1631 · function

```
stbi__uint16 * stbi__convert_format16(stbi__uint16 * data,int img_n,int req_comp,unsigned int x,unsigned int y)
```

AST с фрагментами · строки 1631–1673

```
1633 Объявляет — int i,j;
1634 Объявляет — stbi__uint16 *good;
1636 Если (req_comp == img_n)
1636   Возвращает data
1637 Вызывает STBI_ASSERT(req_comp >= 1 && req_comp <= 4)
1639 Записывает в good значение (stbi__uint16 *) stbi__malloc(req_comp * x * y * 2)
1640 Если (good == NULL)
1641   Вызывает STBI_FREE(data)
1642   Возвращает (stbi__uint16 *) stbi__errpuc("outofmem", "Out of memory")
1645 Цикл — for (j=0; j < (int) y; ++j)
1646   Объявляет — stbi__uint16 *src = data + j * x * img_n ;
1647   Объявляет — stbi__uint16 *dest = good + j * x * req_comp;
1649   Операция — #define STBI__COMBO(a,b) ((a)*8+(b))
1650   Операция — #define STBI__CASE(a,b) case STBI__COMBO(a,b): for(i=x-1; i >= 0; --i, src += a, dest += b)
1653   Выбор ветви — switch (STBI__COMBO(img_n, req_comp))
1654     Вызывает STBI__CASE(1,2)
1654     Записывает в dest[0] значение src[0]
1654     Записывает в dest[1] значение 0xffff
1654     Выходит из ближайшего цикла или switch — break;
1655     Вызывает STBI__CASE(1,3)
1655     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1655     Выходит из ближайшего цикла или switch — break;
1656     Вызывает STBI__CASE(1,4)
1656     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1656     Записывает в dest[3] значение 0xffff
1656     Выходит из ближайшего цикла или switch — break;
1657     Вызывает STBI__CASE(2,1)
1657     Записывает в dest[0] значение src[0]
1657     Выходит из ближайшего цикла или switch — break;
1658     Вызывает STBI__CASE(2,3)
1658     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1658     Выходит из ближайшего цикла или switch — break;
1659     Вызывает STBI__CASE(2,4)
1659     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1659     Записывает в dest[3] значение src[1]
1659     Выходит из ближайшего цикла или switch — break;
1660     Вызывает STBI__CASE(3,4)
1660     Записывает в dest[0] значение src[0]
1660     Записывает в dest[1] значение src[1]
1660     Записывает в dest[2] значение src[2]
1660     Записывает в dest[3] значение 0xffff
1660     Выходит из ближайшего цикла или switch — break;
1661     Вызывает STBI__CASE(3,1)
1661     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1661     Выходит из ближайшего цикла или switch — break;
1662     Вызывает STBI__CASE(3,2)
1662     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1662     Записывает в dest[1] значение 0xffff
1662     Выходит из ближайшего цикла или switch — break;
1663     Вызывает STBI__CASE(4,1)
1663     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1663     Выходит из ближайшего цикла или switch — break;
1664     Вызывает STBI__CASE(4,2)
1664     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1664     Записывает в dest[1] значение src[3]
1664     Выходит из ближайшего цикла или switch — break;
1665     Вызывает STBI__CASE(4,3)
1665     Записывает в dest[0] значение src[0]
1665     Записывает в dest[1] значение src[1]
1665     Записывает в dest[2] значение src[2]
1665     Выходит из ближайшего цикла или switch — break;
1666     Ветка default
1666       Вызывает STBI_ASSERT(0)
1668   Операция — #undef STBI__CASE
1671 Вызывает STBI_FREE(data)
1672 Возвращает good
```

<a id="sym-1838275"></a>

## stbi__ldr_to_hdr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1676 · function

```
float * stbi__ldr_to_hdr(stbi_uc * data,int x,int y,int comp)
```

AST · строки 1676–1697

```
1678 Объявляет — int i,k,n;
1679 Объявляет — float *output;
1680 Если (!data)
1680   Возвращает NULL
1681 Записывает в output значение (float *) stbi__malloc_mad4(x, y, comp, sizeof(float), 0)
1682 Если (output == NULL)
1682   Вызывает STBI_FREE(data)
1682   Возвращает stbi__errpf("outofmem", "Out of memory")
1684 Если (comp & 1)
1684   Записывает в n значение comp
1684 Иначе
1684   Записывает в n значение comp-1
1685 Цикл — for (i=0; i < x*y; ++i)
1686   Цикл — for (k=0; k < n; ++k)
1687     Записывает в output[i*comp + k] значение (float) (pow(data[i*comp+k]/255.0f, stbi__l2h_gamma) * stbi__l2h_scale)
1690 Если (n < comp)
1691   Цикл — for (i=0; i < x*y; ++i)
1692     Записывает в output[i*comp + n] значение data[i*comp + n]/255.0f
1695 Вызывает STBI_FREE(data)
1696 Возвращает output
```

<a id="sym-1838276"></a>

## stbi__hdr_to_ldr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1702 · function

```
stbi_uc * stbi__hdr_to_ldr(float * data,int x,int y,int comp)
```

AST · строки 1702–1727

```
1704 Объявляет — int i,k,n;
1705 Объявляет — stbi_uc *output;
1706 Если (!data)
1706   Возвращает NULL
1707 Записывает в output значение (stbi_uc *) stbi__malloc_mad3(x, y, comp, 0)
1708 Если (output == NULL)
1708   Вызывает STBI_FREE(data)
1708   Возвращает stbi__errpuc("outofmem", "Out of memory")
1710 Если (comp & 1)
1710   Записывает в n значение comp
1710 Иначе
1710   Записывает в n значение comp-1
1711 Цикл — for (i=0; i < x*y; ++i)
1712   Цикл — for (k=0; k < n; ++k)
1713     Объявляет — float z = (float) pow(data[i*comp+k]*stbi__h2l_scale_i, stbi__h2l_gamma_i) * 255 + 0.5f;
1714     Если (z < 0)
1714       Записывает в z значение 0
1715     Если (z > 255)
1715       Записывает в z значение 255
1716     Записывает в output[i*comp + k] значение (stbi_uc) stbi__float2int(z)
1718   Если (k < comp)
1719     Объявляет — float z = data[i*comp+k] * 255 + 0.5f;
1720     Если (z < 0)
1720       Записывает в z значение 0
1721     Если (z > 255)
1721       Записывает в z значение 255
1722     Записывает в output[i*comp + k] значение (stbi_uc) stbi__float2int(z)
1725 Вызывает STBI_FREE(data)
1726 Возвращает output
```

<a id="sym-1838277"></a>

## stbi__build_huffman

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1821 · function

```
int stbi__build_huffman(stbi__huffman * h,int * count)
```

AST · строки 1821–1861

```
1823 Объявляет — int i,j,k=0;
1824 Объявляет — unsigned int code;
1826 Цикл — for (i=0; i < 16; ++i)
1827   Цикл — for (j=0; j < count[i]; ++j)
1828     Записывает в h->size[k++] значение (stbi_uc) (i+1)
1829 Записывает в h->size[k] значение 0
1832 Записывает в code значение 0
1833 Записывает в k значение 0
1834 Цикл — for(j=1; j <= 16; ++j)
1836   Записывает в h->delta[j] значение k - code
1837   Если (h->size[k] == j)
1838     Цикл с условием — while (h->size[k] == j)
1839       Записывает в h->code[k++] значение (stbi__uint16) (code++)
1840     Если (code-1 >= (1u << j))
1840       Возвращает stbi__err("bad code lengths","Corrupt JPEG")
1843   Записывает в h->maxcode[j] значение code << (16-j)
1844   Обновляет code операцией <<= с 1
1846 Записывает в h->maxcode[j] значение 0xffffffff
1849 Вызывает memset(h->fast, 255, 1 << FAST_BITS)
1850 Цикл — for (i=0; i < k; ++i)
1851   Объявляет — int s = h->size[i];
1852   Если (s <= FAST_BITS)
1853     Объявляет — int c = h->code[i] << (FAST_BITS-s);
1854     Объявляет — int m = 1 << (FAST_BITS-s);
1855     Цикл — for (j=0; j < m; ++j)
1856       Записывает в h->fast[c+j] значение (stbi_uc) i
1860 Возвращает 1
```

<a id="sym-1838278"></a>

## stbi__build_fast_ac

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1865 · function

```
void stbi__build_fast_ac(stbi__int16 * fast_ac,stbi__huffman * h)
```

AST · строки 1865–1888

```
1867 Объявляет — int i;
1868 Цикл — for (i=0; i < (1 << FAST_BITS); ++i)
1869   Объявляет — stbi_uc fast = h->fast[i];
1870   Записывает в fast_ac[i] значение 0
1871   Если (fast < 255)
1872     Объявляет — int rs = h->values[fast];
1873     Объявляет — int run = (rs >> 4) & 15;
1874     Объявляет — int magbits = rs & 15;
1875     Объявляет — int len = h->size[fast];
1877     Если (magbits && len + magbits <= FAST_BITS)
1879       Объявляет — int k = ((i << len) & ((1 << FAST_BITS) - 1)) >> (FAST_BITS - magbits);
1880       Объявляет — int m = 1 << (magbits - 1);
1881       Если (k < m)
1881         Обновляет k операцией += с (~0U << magbits) + 1
1883       Если (k >= -128 && k <= 127)
1884         Записывает в fast_ac[i] значение (stbi__int16) ((k * 256) + (run * 16) + (len + magbits))
```

<a id="sym-1838279"></a>

## stbi__grow_buffer_unsafe

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1890 · function

```
void stbi__grow_buffer_unsafe(stbi__jpeg * j)
```

AST · строки 1890–1906

```
1892 Тело цикла — do
1893   Объявляет — unsigned int b = j->nomore ? 0 : stbi__get8(j->s);
1894   Если (b == 0xff)
1895     Объявляет — int c = stbi__get8(j->s);
1896     Цикл с условием — while (c == 0xff)
1896       Записывает в c значение stbi__get8(j->s)
1897     Если (c != 0)
1898       Записывает в j->marker значение (unsigned char) c
1899       Записывает в j->nomore значение 1
1900       Завершает вызов без значения
1903   Обновляет j->code_buffer операцией |= с b << (24 - j->code_bits)
1904   Обновляет j->code_bits операцией += с 8
1892 Условие продолжения — (j->code_bits <= 24)
```

<a id="sym-1838280"></a>

## stbi__jpeg_huff_decode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1912 · function

```
stbi_inline int stbi__jpeg_huff_decode(stbi__jpeg * j,stbi__huffman * h)
```

AST · строки 1912–1959

```
1914 Объявляет — unsigned int temp;
1915 Объявляет — int c,k;
1917 Если (j->code_bits < 16)
1917   Вызывает stbi__grow_buffer_unsafe(j)
1921 Записывает в c значение (j->code_buffer >> (32 - FAST_BITS)) & ((1 << FAST_BITS)-1)
1922 Записывает в k значение h->fast[c]
1923 Если (k < 255)
1924   Объявляет — int s = h->size[k];
1925   Если (s > j->code_bits)
1926     Возвращает -1
1927   Обновляет j->code_buffer операцией <<= с s
1928   Обновляет j->code_bits операцией -= с s
1929   Возвращает h->values[k]
1938 Записывает в temp значение j->code_buffer >> 16
1939 Цикл — for (k=FAST_BITS+1 ; ; ++k)
1940   Если (temp < h->maxcode[k])
1941     Выходит из ближайшего цикла или switch — break;
1942 Если (k == 17)
1944   Обновляет j->code_bits операцией -= с 16
1945   Возвращает -1
1948 Если (k > j->code_bits)
1949   Возвращает -1
1952 Записывает в c значение ((j->code_buffer >> (32 - k)) & stbi__bmask[k]) + h->delta[k]
1953 Вызывает STBI_ASSERT((((j->code_buffer) >> (32 - h->size[c])) & stbi__bmask[h->size[c]]) == h->code[c])
1956 Обновляет j->code_bits операцией -= с k
1957 Обновляет j->code_buffer операцией <<= с k
1958 Возвращает h->values[c]
```

<a id="sym-1838281"></a>

## stbi__extend_receive

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1966 · function

```
stbi_inline int stbi__extend_receive(stbi__jpeg * j,int n)
```

AST · строки 1966–1979

```
1968 Объявляет — unsigned int k;
1969 Объявляет — int sgn;
1970 Если (j->code_bits < n)
1970   Вызывает stbi__grow_buffer_unsafe(j)
1972 Записывает в sgn значение (stbi__int32)j->code_buffer >> 31
1973 Записывает в k значение stbi_lrot(j->code_buffer, n)
1974 Вызывает STBI_ASSERT(n >= 0 && n < (int) (sizeof(stbi__bmask)/sizeof(*stbi__bmask)))
1975 Записывает в j->code_buffer значение k & ~stbi__bmask[n]
1976 Обновляет k операцией &= с stbi__bmask[n]
1977 Обновляет j->code_bits операцией -= с n
1978 Возвращает k + (stbi__jbias[n] & ~sgn)
```

<a id="sym-1838282"></a>

## stbi__jpeg_get_bits

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1982 · function

```
stbi_inline int stbi__jpeg_get_bits(stbi__jpeg * j,int n)
```

AST · строки 1982–1991

```
1984 Объявляет — unsigned int k;
1985 Если (j->code_bits < n)
1985   Вызывает stbi__grow_buffer_unsafe(j)
1986 Записывает в k значение stbi_lrot(j->code_buffer, n)
1987 Записывает в j->code_buffer значение k & ~stbi__bmask[n]
1988 Обновляет k операцией &= с stbi__bmask[n]
1989 Обновляет j->code_bits операцией -= с n
1990 Возвращает k
```

<a id="sym-1838283"></a>

## stbi__jpeg_get_bit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 1993 · function

```
stbi_inline int stbi__jpeg_get_bit(stbi__jpeg * j)
```

AST · строки 1993–2001

```
1995 Объявляет — unsigned int k;
1996 Если (j->code_bits < 1)
1996   Вызывает stbi__grow_buffer_unsafe(j)
1997 Записывает в k значение j->code_buffer
1998 Обновляет j->code_buffer операцией <<= с 1
1999 Операция — --j->code_bits
2000 Возвращает k & 0x80000000
```

<a id="sym-1838284"></a>

## stbi__jpeg_decode_block

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2021 · function

```
int stbi__jpeg_decode_block(stbi__jpeg * j,short data[64],stbi__huffman * hdc,stbi__huffman * hac,stbi__int16 * fac,int b,stbi__uint16 * dequant)
```

AST · строки 2021–2071

```
2023 Объявляет — int diff,dc,k;
2024 Объявляет — int t;
2026 Если (j->code_bits < 16)
2026   Вызывает stbi__grow_buffer_unsafe(j)
2027 Записывает в t значение stbi__jpeg_huff_decode(j, hdc)
2028 Если (t < 0)
2028   Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2031 Вызывает memset(data,0,64*sizeof(data[0]))
2033 Записывает в diff значение t ? stbi__extend_receive(j, t) : 0
2034 Записывает в dc значение j->img_comp[b].dc_pred + diff
2035 Записывает в j->img_comp[b].dc_pred значение dc
2036 Записывает в data[0] значение (short) (dc * dequant[0])
2039 Записывает в k значение 1
2040 Тело цикла — do
2041   Объявляет — unsigned int zig;
2042   Объявляет — int c,r,s;
2043   Если (j->code_bits < 16)
2043     Вызывает stbi__grow_buffer_unsafe(j)
2044   Записывает в c значение (j->code_buffer >> (32 - FAST_BITS)) & ((1 << FAST_BITS)-1)
2045   Записывает в r значение fac[c]
2046   Если (r)
2047     Обновляет k операцией += с (r >> 4) & 15
2048     Записывает в s значение r & 15
2049     Обновляет j->code_buffer операцией <<= с s
2050     Обновляет j->code_bits операцией -= с s
2052     Записывает в zig значение stbi__jpeg_dezigzag[k++]
2053     Записывает в data[zig] значение (short) ((r >> 8) * dequant[zig])
2054   Иначе
2055     Объявляет — int rs = stbi__jpeg_huff_decode(j, hac);
2056     Если (rs < 0)
2056       Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2057     Записывает в s значение rs & 15
2058     Записывает в r значение rs >> 4
2059     Если (s == 0)
2060       Если (rs != 0xf0)
2060         Выходит из ближайшего цикла или switch — break;
2061       Обновляет k операцией += с 16
2062     Иначе
2063       Обновляет k операцией += с r
2065       Записывает в zig значение stbi__jpeg_dezigzag[k++]
2066       Записывает в data[zig] значение (short) (stbi__extend_receive(j,s) * dequant[zig])
2040 Условие продолжения — (k < 64)
2070 Возвращает 1
```

<a id="sym-1838285"></a>

## stbi__jpeg_decode_block_prog_dc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2073 · function

```
int stbi__jpeg_decode_block_prog_dc(stbi__jpeg * j,short data[64],stbi__huffman * hdc,int b)
```

AST · строки 2073–2096

```
2075 Объявляет — int diff,dc;
2076 Объявляет — int t;
2077 Если (j->spec_end != 0)
2077   Возвращает stbi__err("can't merge dc and ac", "Corrupt JPEG")
2079 Если (j->code_bits < 16)
2079   Вызывает stbi__grow_buffer_unsafe(j)
2081 Если (j->succ_high == 0)
2083   Вызывает memset(data,0,64*sizeof(data[0]))
2084   Записывает в t значение stbi__jpeg_huff_decode(j, hdc)
2085   Записывает в diff значение t ? stbi__extend_receive(j, t) : 0
2087   Записывает в dc значение j->img_comp[b].dc_pred + diff
2088   Записывает в j->img_comp[b].dc_pred значение dc
2089   Записывает в data[0] значение (short) (dc << j->succ_low)
2090 Иначе
2092   Если (stbi__jpeg_get_bit(j))
2093     Обновляет data[0] операцией += с (short) (1 << j->succ_low)
2095 Возвращает 1
```

<a id="sym-1838286"></a>

## stbi__jpeg_decode_block_prog_ac

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2100 · function

```
int stbi__jpeg_decode_block_prog_ac(stbi__jpeg * j,short data[64],stbi__huffman * hac,stbi__int16 * fac)
```

AST · строки 2100–2217

```
2102 Объявляет — int k;
2103 Если (j->spec_start == 0)
2103   Возвращает stbi__err("can't merge dc and ac", "Corrupt JPEG")
2105 Если (j->succ_high == 0)
2106   Объявляет — int shift = j->succ_low;
2108   Если (j->eob_run)
2109     Операция — --j->eob_run
2110     Возвращает 1
2113   Записывает в k значение j->spec_start
2114   Тело цикла — do
2115     Объявляет — unsigned int zig;
2116     Объявляет — int c,r,s;
2117     Если (j->code_bits < 16)
2117       Вызывает stbi__grow_buffer_unsafe(j)
2118     Записывает в c значение (j->code_buffer >> (32 - FAST_BITS)) & ((1 << FAST_BITS)-1)
2119     Записывает в r значение fac[c]
2120     Если (r)
2121       Обновляет k операцией += с (r >> 4) & 15
2122       Записывает в s значение r & 15
2123       Обновляет j->code_buffer операцией <<= с s
2124       Обновляет j->code_bits операцией -= с s
2125       Записывает в zig значение stbi__jpeg_dezigzag[k++]
2126       Записывает в data[zig] значение (short) ((r >> 8) << shift)
2127     Иначе
2128       Объявляет — int rs = stbi__jpeg_huff_decode(j, hac);
2129       Если (rs < 0)
2129         Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2130       Записывает в s значение rs & 15
2131       Записывает в r значение rs >> 4
2132       Если (s == 0)
2133         Если (r < 15)
2134           Записывает в j->eob_run значение (1 << r)
2135           Если (r)
2136             Обновляет j->eob_run операцией += с stbi__jpeg_get_bits(j, r)
2137           Операция — --j->eob_run
2138           Выходит из ближайшего цикла или switch — break;
2140         Обновляет k операцией += с 16
2141       Иначе
2142         Обновляет k операцией += с r
2143         Записывает в zig значение stbi__jpeg_dezigzag[k++]
2144         Записывает в data[zig] значение (short) (stbi__extend_receive(j,s) << shift)
2114   Условие продолжения — (k <= j->spec_end)
2148 Иначе
2151   Объявляет — short bit = (short) (1 << j->succ_low);
2153   Если (j->eob_run)
2154     Операция — --j->eob_run
2155     Цикл — for (k = j->spec_start; k <= j->spec_end; ++k)
2156       Объявляет — short *p = &data[stbi__jpeg_dezigzag[k]];
2157       Если (*p != 0)
2158         Если (stbi__jpeg_get_bit(j))
2159           Если ((*p & bit)==0)
2160             Если (*p > 0)
2161               Обновляет *p операцией += с bit
2162             Иначе
2163               Обновляет *p операцией -= с bit
2166   Иначе
2167     Записывает в k значение j->spec_start
2168     Тело цикла — do
2169       Объявляет — int r,s;
2170       Объявляет — int rs = stbi__jpeg_huff_decode(j, hac);
2171       Если (rs < 0)
2171         Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2172       Записывает в s значение rs & 15
2173       Записывает в r значение rs >> 4
2174       Если (s == 0)
2175         Если (r < 15)
2176           Записывает в j->eob_run значение (1 << r) - 1
2177           Если (r)
2178             Обновляет j->eob_run операцией += с stbi__jpeg_get_bits(j, r)
2179           Записывает в r значение 64
2180         Иначе
2185       Иначе
2186         Если (s != 1)
2186           Возвращает stbi__err("bad huffman code", "Corrupt JPEG")
2188         Если (stbi__jpeg_get_bit(j))
2189           Записывает в s значение bit
2190         Иначе
2191           Записывает в s значение -bit
2195       Цикл с условием — while (k <= j->spec_end)
2196         Объявляет — short *p = &data[stbi__jpeg_dezigzag[k++]];
2197         Если (*p != 0)
2198           Если (stbi__jpeg_get_bit(j))
2199             Если ((*p & bit)==0)
2200               Если (*p > 0)
2201                 Обновляет *p операцией += с bit
2202               Иначе
2203                 Обновляет *p операцией -= с bit
2205         Иначе
2206           Если (r == 0)
2207             Записывает в *p значение (short) s
2208             Выходит из ближайшего цикла или switch — break;
2210           Операция — --r
2168     Условие продолжения — (k <= j->spec_end)
2216 Возвращает 1
```

<a id="sym-1838287"></a>

## stbi__clamp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2220 · function

```
stbi_inline stbi_uc stbi__clamp(int x)
```

AST · строки 2220–2228

```
2223 Если ((unsigned int) x > 255)
2224   Если (x < 0)
2224     Возвращает 0
2225   Если (x > 255)
2225     Возвращает 255
2227 Возвращает (stbi_uc) x
```

<a id="sym-1838288"></a>

## stbi__idct_block

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2271 · function

```
void stbi__idct_block(stbi_uc * out,int out_stride,short data[64])
```

AST с фрагментами · строки 2271–2328

```
2273 Объявляет — int i,val[64],*v=val;
2274 Объявляет — stbi_uc *o;
2275 Объявляет — short *d = data;
2278 Цикл — for (i=0; i < 8; ++i,++d, ++v)
2280   Если (d[ 8]==0 && d[16]==0 && d[24]==0 && d[32]==0 && d[40]==0 && d[48]==0 && d[56]==0)
2286     Объявляет — int dcterm = d[0]*4;
2287     Записывает в v[0] значение v[8] = v[16] = v[24] = v[32] = v[40] = v[48] = v[56] = dcterm
2288   Иначе
2289     Обновляет STBI__IDCT_1D(d[ 0],d[ 8],d[16],d[24],d[32],d[40],d[48],d[56]) операцией // constants scaled things up by 1<<12; let's bring them back // down, but keep 2 extra bits of precision x0 += с 512
2292     Обновляет x1 операцией += с 512
2292     Обновляет x2 операцией += с 512
2292     Обновляет x3 операцией += с 512
2293     Записывает в v[ 0] значение (x0+t3) >> 10
2294     Записывает в v[56] значение (x0-t3) >> 10
2295     Записывает в v[ 8] значение (x1+t2) >> 10
2296     Записывает в v[48] значение (x1-t2) >> 10
2297     Записывает в v[16] значение (x2+t1) >> 10
2298     Записывает в v[40] значение (x2-t1) >> 10
2299     Записывает в v[24] значение (x3+t0) >> 10
2300     Записывает в v[32] значение (x3-t0) >> 10
2304 Цикл — for (i=0, v=val, o=out; i < 8; ++i,v+=8,o+=out_stride)
2306   Обновляет STBI__IDCT_1D(v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7]) операцией // constants scaled things up by 1<<12, plus we had 1<<2 from first // loop, plus horizontal and vertical each scale by sqrt(8) so together // we've got an extra 1<<3, so 1<<17 total we need to remove.
      // so we want to round that, which means adding 0.5 * 1<<17,
      // aka 65536. Also, we'll end up with -128 to 127 that we want // to encode as 0..255 by adding 128, so we'll add that before the shift x0 += с 65536 + (128<<17)
2314   Обновляет x1 операцией += с 65536 + (128<<17)
2315   Обновляет x2 операцией += с 65536 + (128<<17)
2316   Обновляет x3 операцией += с 65536 + (128<<17)
2319   Записывает в o[0] значение stbi__clamp((x0+t3) >> 17)
2320   Записывает в o[7] значение stbi__clamp((x0-t3) >> 17)
2321   Записывает в o[1] значение stbi__clamp((x1+t2) >> 17)
2322   Записывает в o[6] значение stbi__clamp((x1-t2) >> 17)
2323   Записывает в o[2] значение stbi__clamp((x2+t1) >> 17)
2324   Записывает в o[5] значение stbi__clamp((x2-t1) >> 17)
2325   Записывает в o[3] значение stbi__clamp((x3+t0) >> 17)
2326   Записывает в o[4] значение stbi__clamp((x3-t0) >> 17)
```

<a id="sym-1838289"></a>

## stbi__idct_simd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2334 · function

```
void stbi__idct_simd(stbi_uc * out,int out_stride,short data[64])
```

AST с фрагментами · строки 2334–2507

```
2337 Объявляет — __m128i row0, row1, row2, row3, row4, row5, row6, row7;
2338 Объявляет — __m128i tmp;
2341 Операция — #define dct_const(x,y) _mm_setr_epi16((x),(y),(x),(y),(x),(y),(x),(y))
2345 Операция — #define dct_rot(out0,out1, x,y,c0,c1) \ __m128i c0##lo = _mm_unpacklo_epi16((x),(y)); \ __m128i c0##hi = _mm_unpackhi_epi16((x),(y)); \ __m128i out0##_l = _mm_madd_epi16(c0##lo, c0); \ __m128i out0##_h = _mm_madd_epi16(c0##hi, c0); \ __m128i out1##_l = _mm_madd_epi16(c0##lo, c1); \ __m128i out1##_h = _mm_madd_epi16(c0##hi, c1)
2354 Операция — #define dct_widen(out, in) \ __m128i out##_l = _mm_srai_epi32(_mm_unpacklo_epi16(_mm_setzero_si128(), (in)), 4); \ __m128i out##_h = _mm_srai_epi32(_mm_unpackhi_epi16(_mm_setzero_si128(), (in)), 4)
2359 Операция — #define dct_wadd(out, a, b) \ __m128i out##_l = _mm_add_epi32(a##_l, b##_l); \ __m128i out##_h = _mm_add_epi32(a##_h, b##_h)
2364 Операция — #define dct_wsub(out, a, b) \ __m128i out##_l = _mm_sub_epi32(a##_l, b##_l); \ __m128i out##_h = _mm_sub_epi32(a##_h, b##_h)
2369 Операция — #define dct_bfly32o(out0, out1, a,b,bias,s) \ { \ __m128i abiased_l = _mm_add_epi32(a##_l, bias); \ __m128i abiased_h = _mm_add_epi32(a##_h, bias); \ dct_wadd(sum, abiased, b); \ dct_wsub(dif, abiased, b); \ out0 = _mm_packs_epi32(_mm_srai_epi32(sum_l, s), _mm_srai_epi32(sum_h, s)); \ out1 = _mm_packs_epi32(_mm_srai_epi32(dif_l, s), _mm_srai_epi32(dif_h, s)); \ }
2380 Операция — #define dct_interleave8(a, b) \ tmp = a; \ a = _mm_unpacklo_epi8(a, b); \ b = _mm_unpackhi_epi8(tmp, b)
2386 Операция — #define dct_interleave16(a, b) \ tmp = a; \ a = _mm_unpacklo_epi16(a, b); \ b = _mm_unpackhi_epi16(tmp, b)
2391 Операция — #define dct_pass(bias,shift) \ { \ /* even part */
2394 Вызывает dct_rot(t2e,t3e, row2,row6, rot0_0,rot0_1)
2395 Объявляет — __m128i sum04 = _mm_add_epi16(row0, row4);
2396 Объявляет — __m128i dif04 = _mm_sub_epi16(row0, row4);
2397 Вызывает dct_widen(t0e, sum04)
2398 Вызывает dct_widen(t1e, dif04)
2399 Вызывает dct_wadd(x0, t0e, t3e)
2400 Вызывает dct_wsub(x3, t0e, t3e)
2401 Вызывает dct_wadd(x1, t1e, t2e)
2402 Вызывает dct_wsub(x2, t1e, t2e)
2404 Вызывает dct_rot(y0o,y2o, row7,row3, rot2_0,rot2_1)
2405 Вызывает dct_rot(y1o,y3o, row5,row1, rot3_0,rot3_1)
2406 Объявляет — __m128i sum17 = _mm_add_epi16(row1, row7);
2407 Объявляет — __m128i sum35 = _mm_add_epi16(row3, row5);
2408 Вызывает dct_rot(y4o,y5o, sum17,sum35, rot1_0,rot1_1)
2409 Вызывает dct_wadd(x4, y0o, y4o)
2410 Вызывает dct_wadd(x5, y1o, y5o)
2411 Вызывает dct_wadd(x6, y2o, y5o)
2412 Вызывает dct_wadd(x7, y3o, y4o)
2413 Вызывает dct_bfly32o(row0,row7, x0,x7,bias,shift)
2414 Вызывает dct_bfly32o(row1,row6, x1,x6,bias,shift)
2415 Вызывает dct_bfly32o(row2,row5, x2,x5,bias,shift)
2416 Вызывает dct_bfly32o(row3,row4, x3,x4,bias,shift)
```

<a id="sym-1838290"></a>

## stbi__idct_simd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2515 · function

```
void stbi__idct_simd(stbi_uc * out,int out_stride,short data[64])
```

AST с фрагментами · строки 2515–2715

```
2517 Объявляет — int16x8_t row0, row1, row2, row3, row4, row5, row6, row7;
2519 Объявляет — int16x4_t rot0_0 = vdup_n_s16(stbi__f2f(0.5411961f));
2520 Объявляет — int16x4_t rot0_1 = vdup_n_s16(stbi__f2f(-1.847759065f));
2521 Объявляет — int16x4_t rot0_2 = vdup_n_s16(stbi__f2f( 0.765366865f));
2522 Объявляет — int16x4_t rot1_0 = vdup_n_s16(stbi__f2f( 1.175875602f));
2523 Объявляет — int16x4_t rot1_1 = vdup_n_s16(stbi__f2f(-0.899976223f));
2524 Объявляет — int16x4_t rot1_2 = vdup_n_s16(stbi__f2f(-2.562915447f));
2525 Объявляет — int16x4_t rot2_0 = vdup_n_s16(stbi__f2f(-1.961570560f));
2526 Объявляет — int16x4_t rot2_1 = vdup_n_s16(stbi__f2f(-0.390180644f));
2527 Объявляет — int16x4_t rot3_0 = vdup_n_s16(stbi__f2f( 0.298631336f));
2528 Объявляет — int16x4_t rot3_1 = vdup_n_s16(stbi__f2f( 2.053119869f));
2529 Объявляет — int16x4_t rot3_2 = vdup_n_s16(stbi__f2f( 3.072711026f));
2530 Объявляет — int16x4_t rot3_3 = vdup_n_s16(stbi__f2f( 1.501321110f));
2532 Операция — #define dct_long_mul(out, inq, coeff) \ int32x4_t out##_l = vmull_s16(vget_low_s16(inq), coeff); \ int32x4_t out##_h = vmull_s16(vget_high_s16(inq), coeff)
2536 Операция — #define dct_long_mac(out, acc, inq, coeff) \ int32x4_t out##_l = vmlal_s16(acc##_l, vget_low_s16(inq), coeff); \ int32x4_t out##_h = vmlal_s16(acc##_h, vget_high_s16(inq), coeff)
2540 Операция — #define dct_widen(out, inq) \ int32x4_t out##_l = vshll_n_s16(vget_low_s16(inq), 12); \ int32x4_t out##_h = vshll_n_s16(vget_high_s16(inq), 12)
2545 Операция — #define dct_wadd(out, a, b) \ int32x4_t out##_l = vaddq_s32(a##_l, b##_l); \ int32x4_t out##_h = vaddq_s32(a##_h, b##_h)
2550 Операция — #define dct_wsub(out, a, b) \ int32x4_t out##_l = vsubq_s32(a##_l, b##_l); \ int32x4_t out##_h = vsubq_s32(a##_h, b##_h)
2555 Операция — #define dct_bfly32o(out0,out1, a,b,shiftop,s) \ { \ dct_wadd(sum, a, b); \ dct_wsub(dif, a, b); \ out0 = vcombine_s16(shiftop(sum_l, s), shiftop(sum_h, s)); \ out1 = vcombine_s16(shiftop(dif_l, s), shiftop(dif_h, s)); \ }
2563 Операция — #define dct_pass(shiftop, shift) \ { \ /* even part */ \ int16x8_t sum26 = vaddq_s16(row2, row6); \ dct_long_mul(p1e, sum26, rot0_0); \ dct_long_mac(t2e, p1e, row6, rot0_1); \ dct_long_mac(t3e, p1e, row2, rot0_2); \ int16x8_t sum04 = vaddq_s16(row0, row4); \ int16x8_t dif04 = vsubq_s16(row0, row4); \ dct_widen(t0e, sum04); \ dct_widen(t1e, dif04); \ dct_wadd(x0, t0e, t3e); \ dct_wsub(x3, t0e, t3e); \ dct_wadd(x1, t1e, t2e); \ dct_wsub(x2, t1e, t2e); \ /* odd part */
2579 Объявляет — int16x8_t sum15 = vaddq_s16(row1, row5);
2580 Объявляет — int16x8_t sum17 = vaddq_s16(row1, row7);
2581 Объявляет — int16x8_t sum35 = vaddq_s16(row3, row5);
2582 Объявляет — int16x8_t sum37 = vaddq_s16(row3, row7);
2583 Объявляет — int16x8_t sumodd = vaddq_s16(sum17, sum35);
2584 Вызывает dct_long_mul(p5o, sumodd, rot1_0)
2585 Вызывает dct_long_mac(p1o, p5o, sum17, rot1_1)
2586 Вызывает dct_long_mac(p2o, p5o, sum35, rot1_2)
2587 Вызывает dct_long_mul(p3o, sum37, rot2_0)
2588 Вызывает dct_long_mul(p4o, sum15, rot2_1)
2589 Вызывает dct_wadd(sump13o, p1o, p3o)
2590 Вызывает dct_wadd(sump24o, p2o, p4o)
2591 Вызывает dct_wadd(sump23o, p2o, p3o)
2592 Вызывает dct_wadd(sump14o, p1o, p4o)
2593 Вызывает dct_long_mac(x4, sump13o, row7, rot3_0)
2594 Вызывает dct_long_mac(x5, sump24o, row5, rot3_1)
2595 Вызывает dct_long_mac(x6, sump23o, row3, rot3_2)
2596 Вызывает dct_long_mac(x7, sump14o, row1, rot3_3)
2597 Вызывает dct_bfly32o(row0,row7, x0,x7,shiftop,shift)
2598 Вызывает dct_bfly32o(row1,row6, x1,x6,shiftop,shift)
2599 Вызывает dct_bfly32o(row2,row5, x2,x5,shiftop,shift)
2600 Вызывает dct_bfly32o(row3,row4, x3,x4,shiftop,shift)
```

<a id="sym-1838291"></a>

## stbi__get_marker

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2723 · function

```
stbi_uc stbi__get_marker(stbi__jpeg * j)
```

AST · строки 2723–2732

```
2725 Объявляет — stbi_uc x;
2726 Если (j->marker != STBI__MARKER_none)
2726   Записывает в x значение j->marker
2726   Записывает в j->marker значение STBI__MARKER_none
2726   Возвращает x
2727 Записывает в x значение stbi__get8(j->s)
2728 Если (x != 0xff)
2728   Возвращает STBI__MARKER_none
2729 Цикл с условием — while (x == 0xff)
2730   Записывает в x значение stbi__get8(j->s)
2731 Возвращает x
```

<a id="sym-1838292"></a>

## stbi__jpeg_reset

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2740 · function

```
void stbi__jpeg_reset(stbi__jpeg * j)
```

AST · строки 2740–2751

```
2742 Записывает в j->code_bits значение 0
2743 Записывает в j->code_buffer значение 0
2744 Записывает в j->nomore значение 0
2745 Записывает в j->img_comp[0].dc_pred значение j->img_comp[1].dc_pred = j->img_comp[2].dc_pred = j->img_comp[3].dc_pred = 0
2746 Записывает в j->marker значение STBI__MARKER_none
2747 Записывает в j->todo значение j->restart_interval ? j->restart_interval : 0x7fffffff
2748 Записывает в j->eob_run значение 0
```

<a id="sym-1838293"></a>

## stbi__parse_entropy_coded_data

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2753 · function

```
int stbi__parse_entropy_coded_data(stbi__jpeg * z)
```

AST · строки 2753–2875

```
2755 Вызывает stbi__jpeg_reset(z)
2756 Если (!z->progressive)
2757   Если (z->scan_n == 1)
2758     Объявляет — int i,j;
2759     Вызывает STBI_SIMD_ALIGN(short, data[64])
2760     Объявляет — int n = z->order[0];
2765     Объявляет — int w = (z->img_comp[n].x+7) >> 3;
2766     Объявляет — int h = (z->img_comp[n].y+7) >> 3;
2767     Цикл — for (j=0; j < h; ++j)
2768       Цикл — for (i=0; i < w; ++i)
2769         Объявляет — int ha = z->img_comp[n].ha;
2770         Если (!stbi__jpeg_decode_block(z, data, z->huff_dc+z->img_comp[n].hd, z->huff_ac+ha, z->fast_ac[ha], n, z->dequant[z->img_comp[n].tq]))
2770           Возвращает 0
2771         Вызывает z->idct_block_kernel(z->img_comp[n].data+z->img_comp[n].w2*j*8+i*8, z->img_comp[n].w2, data)
2773         Если (--z->todo <= 0)
2774           Если (z->code_bits < 24)
2774             Вызывает stbi__grow_buffer_unsafe(z)
2777           Если (!STBI__RESTART(z->marker))
2777             Возвращает 1
2778           Вызывает stbi__jpeg_reset(z)
2782     Возвращает 1
2783   Иначе
2784     Объявляет — int i,j,k,x,y;
2785     Вызывает STBI_SIMD_ALIGN(short, data[64])
2786     Цикл — for (j=0; j < z->img_mcu_y; ++j)
2787       Цикл — for (i=0; i < z->img_mcu_x; ++i)
2789         Цикл — for (k=0; k < z->scan_n; ++k)
2790           Объявляет — int n = z->order[k];
2793           Цикл — for (y=0; y < z->img_comp[n].v; ++y)
2794             Цикл — for (x=0; x < z->img_comp[n].h; ++x)
2795               Объявляет — int x2 = (i*z->img_comp[n].h + x)*8;
2796               Объявляет — int y2 = (j*z->img_comp[n].v + y)*8;
2797               Объявляет — int ha = z->img_comp[n].ha;
2798               Если (!stbi__jpeg_decode_block(z, data, z->huff_dc+z->img_comp[n].hd, z->huff_ac+ha, z->fast_ac[ha], n, z->dequant[z->img_comp[n].tq]))
2798                 Возвращает 0
2799               Вызывает z->idct_block_kernel(z->img_comp[n].data+z->img_comp[n].w2*y2+x2, z->img_comp[n].w2, data)
2805         Если (--z->todo <= 0)
2806           Если (z->code_bits < 24)
2806             Вызывает stbi__grow_buffer_unsafe(z)
2807           Если (!STBI__RESTART(z->marker))
2807             Возвращает 1
2808           Вызывает stbi__jpeg_reset(z)
2812     Возвращает 1
2814 Иначе
2815   Если (z->scan_n == 1)
2816     Объявляет — int i,j;
2817     Объявляет — int n = z->order[0];
2822     Объявляет — int w = (z->img_comp[n].x+7) >> 3;
2823     Объявляет — int h = (z->img_comp[n].y+7) >> 3;
2824     Цикл — for (j=0; j < h; ++j)
2825       Цикл — for (i=0; i < w; ++i)
2826         Объявляет — short *data = z->img_comp[n].coeff + 64 * (i + j * z->img_comp[n].coeff_w);
2827         Если (z->spec_start == 0)
2828           Если (!stbi__jpeg_decode_block_prog_dc(z, data, &z->huff_dc[z->img_comp[n].hd], n))
2829             Возвращает 0
2830         Иначе
2831           Объявляет — int ha = z->img_comp[n].ha;
2832           Если (!stbi__jpeg_decode_block_prog_ac(z, data, &z->huff_ac[ha], z->fast_ac[ha]))
2833             Возвращает 0
2836         Если (--z->todo <= 0)
2837           Если (z->code_bits < 24)
2837             Вызывает stbi__grow_buffer_unsafe(z)
2838           Если (!STBI__RESTART(z->marker))
2838             Возвращает 1
2839           Вызывает stbi__jpeg_reset(z)
2843     Возвращает 1
2844   Иначе
2845     Объявляет — int i,j,k,x,y;
2846     Цикл — for (j=0; j < z->img_mcu_y; ++j)
2847       Цикл — for (i=0; i < z->img_mcu_x; ++i)
2849         Цикл — for (k=0; k < z->scan_n; ++k)
2850           Объявляет — int n = z->order[k];
2853           Цикл — for (y=0; y < z->img_comp[n].v; ++y)
2854             Цикл — for (x=0; x < z->img_comp[n].h; ++x)
2855               Объявляет — int x2 = (i*z->img_comp[n].h + x);
2856               Объявляет — int y2 = (j*z->img_comp[n].v + y);
2857               Объявляет — short *data = z->img_comp[n].coeff + 64 * (x2 + y2 * z->img_comp[n].coeff_w);
2858               Если (!stbi__jpeg_decode_block_prog_dc(z, data, &z->huff_dc[z->img_comp[n].hd], n))
2859                 Возвращает 0
2865         Если (--z->todo <= 0)
2866           Если (z->code_bits < 24)
2866             Вызывает stbi__grow_buffer_unsafe(z)
2867           Если (!STBI__RESTART(z->marker))
2867             Возвращает 1
2868           Вызывает stbi__jpeg_reset(z)
2872     Возвращает 1
```

<a id="sym-1838294"></a>

## stbi__jpeg_dequantize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2877 · function

```
void stbi__jpeg_dequantize(short * data,stbi__uint16 * dequant)
```

AST · строки 2877–2882

```
2879 Объявляет — int i;
2880 Цикл — for (i=0; i < 64; ++i)
2881   Обновляет data[i] операцией *= с dequant[i]
```

<a id="sym-1838295"></a>

## stbi__jpeg_finish

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2884 · function

```
void stbi__jpeg_finish(stbi__jpeg * z)
```

AST · строки 2884–2901

```
2886 Если (z->progressive)
2888   Объявляет — int i,j,n;
2889   Цикл — for (n=0; n < z->s->img_n; ++n)
2890     Объявляет — int w = (z->img_comp[n].x+7) >> 3;
2891     Объявляет — int h = (z->img_comp[n].y+7) >> 3;
2892     Цикл — for (j=0; j < h; ++j)
2893       Цикл — for (i=0; i < w; ++i)
2894         Объявляет — short *data = z->img_comp[n].coeff + 64 * (i + j * z->img_comp[n].coeff_w);
2895         Вызывает stbi__jpeg_dequantize(data, z->dequant[z->img_comp[n].tq])
2896         Вызывает z->idct_block_kernel(z->img_comp[n].data+z->img_comp[n].w2*j*8+i*8, z->img_comp[n].w2, data)
```

<a id="sym-1838296"></a>

## stbi__process_marker

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 2903 · function

```
int stbi__process_marker(stbi__jpeg * z,int m)
```

AST · строки 2903–3003

```
2905 Объявляет — int L;
2906 Выбор ветви — switch (m)
2907   Ветка STBI__MARKER_none
2908     Возвращает stbi__err("expected marker","Corrupt JPEG")
2910   Ветка 0xDD
2911     Если (stbi__get16be(z->s) != 4)
2911       Возвращает stbi__err("bad DRI len","Corrupt JPEG")
2912     Записывает в z->restart_interval значение stbi__get16be(z->s)
2913     Возвращает 1
2915   Ветка 0xDB
2916     Записывает в L значение stbi__get16be(z->s)-2
2917     Цикл с условием — while (L > 0)
2918       Объявляет — int q = stbi__get8(z->s);
2919       Объявляет — int p = q >> 4, sixteen = (p != 0);
2920       Объявляет — int t = q & 15,i;
2921       Если (p != 0 && p != 1)
2921         Возвращает stbi__err("bad DQT type","Corrupt JPEG")
2922       Если (t > 3)
2922         Возвращает stbi__err("bad DQT table","Corrupt JPEG")
2924       Цикл — for (i=0; i < 64; ++i)
2925         Записывает в z->dequant[t][stbi__jpeg_dezigzag[i]] значение (stbi__uint16)(sixteen ? stbi__get16be(z->s) : stbi__get8(z->s))
2926       Обновляет L операцией -= с (sixteen ? 129 : 65)
2928     Возвращает L==0
2930   Ветка 0xC4
2931     Записывает в L значение stbi__get16be(z->s)-2
2932     Цикл с условием — while (L > 0)
2933       Объявляет — stbi_uc *v;
2934       Объявляет — int sizes[16],i,n=0;
2935       Объявляет — int q = stbi__get8(z->s);
2936       Объявляет — int tc = q >> 4;
2937       Объявляет — int th = q & 15;
2938       Если (tc > 1 || th > 3)
2938         Возвращает stbi__err("bad DHT header","Corrupt JPEG")
2939       Цикл — for (i=0; i < 16; ++i)
2940         Записывает в sizes[i] значение stbi__get8(z->s)
2941         Обновляет n операцией += с sizes[i]
2943       Обновляет L операцией -= с 17
2944       Если (tc == 0)
2945         Если (!stbi__build_huffman(z->huff_dc+th, sizes))
2945           Возвращает 0
2946         Записывает в v значение z->huff_dc[th].values
2947       Иначе
2948         Если (!stbi__build_huffman(z->huff_ac+th, sizes))
2948           Возвращает 0
2949         Записывает в v значение z->huff_ac[th].values
2951       Цикл — for (i=0; i < n; ++i)
2952         Записывает в v[i] значение stbi__get8(z->s)
2953       Если (tc != 0)
2954         Вызывает stbi__build_fast_ac(z->fast_ac[th], z->huff_ac + th)
2955       Обновляет L операцией -= с n
2957     Возвращает L==0
2961 Если ((m >= 0xE0 && m <= 0xEF) || m == 0xFE)
2962   Записывает в L значение stbi__get16be(z->s)
2963   Если (L < 2)
2964     Если (m == 0xFE)
2965       Возвращает stbi__err("bad COM len","Corrupt JPEG")
2966     Иначе
2967       Возвращает stbi__err("bad APP len","Corrupt JPEG")
2969   Обновляет L операцией -= с 2
2971   Если (m == 0xE0 && L >= 5)
2972     Объявляет — static const unsigned char tag[5] = {'J','F','I','F','\0'};
2973     Объявляет — int ok = 1;
2974     Объявляет — int i;
2975     Цикл — for (i=0; i < 5; ++i)
2976       Если (stbi__get8(z->s) != tag[i])
2977         Записывает в ok значение 0
2978     Обновляет L операцией -= с 5
2979     Если (ok)
2980       Записывает в z->jfif значение 1
2981   Иначе
2981     Если (m == 0xEE && L >= 12)
2982       Объявляет — static const unsigned char tag[6] = {'A','d','o','b','e','\0'};
2983       Объявляет — int ok = 1;
2984       Объявляет — int i;
2985       Цикл — for (i=0; i < 6; ++i)
2986         Если (stbi__get8(z->s) != tag[i])
2987           Записывает в ok значение 0
2988       Обновляет L операцией -= с 6
2989       Если (ok)
2990         Вызывает stbi__get8(z->s)
2991         Вызывает stbi__get16be(z->s)
2992         Вызывает stbi__get16be(z->s)
2993         Записывает в z->app14_color_transform значение stbi__get8(z->s)
2994         Обновляет L операцией -= с 6
2998   Вызывает stbi__skip(z->s, L)
2999   Возвращает 1
3002 Возвращает stbi__err("unknown marker","Corrupt JPEG")
```

<a id="sym-1838297"></a>

## stbi__process_scan_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3006 · function

```
int stbi__process_scan_header(stbi__jpeg * z)
```

AST · строки 3006–3043

```
3008 Объявляет — int i;
3009 Объявляет — int Ls = stbi__get16be(z->s);
3010 Записывает в z->scan_n значение stbi__get8(z->s)
3011 Если (z->scan_n < 1 || z->scan_n > 4 || z->scan_n > (int) z->s->img_n)
3011   Возвращает stbi__err("bad SOS component count","Corrupt JPEG")
3012 Если (Ls != 6+2*z->scan_n)
3012   Возвращает stbi__err("bad SOS len","Corrupt JPEG")
3013 Цикл — for (i=0; i < z->scan_n; ++i)
3014   Объявляет — int id = stbi__get8(z->s), which;
3015   Объявляет — int q = stbi__get8(z->s);
3016   Цикл — for (which = 0; which < z->s->img_n; ++which)
3017     Если (z->img_comp[which].id == id)
3018       Выходит из ближайшего цикла или switch — break;
3019   Если (which == z->s->img_n)
3019     Возвращает 0
3020   Записывает в z->img_comp[which].hd значение q >> 4
3020   Если (z->img_comp[which].hd > 3)
3020     Возвращает stbi__err("bad DC huff","Corrupt JPEG")
3021   Записывает в z->img_comp[which].ha значение q & 15
3021   Если (z->img_comp[which].ha > 3)
3021     Возвращает stbi__err("bad AC huff","Corrupt JPEG")
3022   Записывает в z->order[i] значение which
3026 Объявляет — int aa;
3027 Записывает в z->spec_start значение stbi__get8(z->s)
3028 Записывает в z->spec_end значение stbi__get8(z->s)
3029 Записывает в aa значение stbi__get8(z->s)
3030 Записывает в z->succ_high значение (aa >> 4)
3031 Записывает в z->succ_low значение (aa & 15)
3032 Если (z->progressive)
3033   Если (z->spec_start > 63 || z->spec_end > 63 || z->spec_start > z->spec_end || z->succ_high > 13 || z->succ_low > 13)
3034     Возвращает stbi__err("bad SOS", "Corrupt JPEG")
3035 Иначе
3036   Если (z->spec_start != 0)
3036     Возвращает stbi__err("bad SOS","Corrupt JPEG")
3037   Если (z->succ_high != 0 || z->succ_low != 0)
3037     Возвращает stbi__err("bad SOS","Corrupt JPEG")
3038   Записывает в z->spec_end значение 63
3042 Возвращает 1
```

<a id="sym-1838298"></a>

## stbi__free_jpeg_components

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3045 · function

```
int stbi__free_jpeg_components(stbi__jpeg * z,int ncomp,int why)
```

AST · строки 3045–3065

```
3047 Объявляет — int i;
3048 Цикл — for (i=0; i < ncomp; ++i)
3049   Если (z->img_comp[i].raw_data)
3050     Вызывает STBI_FREE(z->img_comp[i].raw_data)
3051     Записывает в z->img_comp[i].raw_data значение NULL
3052     Записывает в z->img_comp[i].data значение NULL
3054   Если (z->img_comp[i].raw_coeff)
3055     Вызывает STBI_FREE(z->img_comp[i].raw_coeff)
3056     Записывает в z->img_comp[i].raw_coeff значение 0
3057     Записывает в z->img_comp[i].coeff значение 0
3059   Если (z->img_comp[i].linebuf)
3060     Вызывает STBI_FREE(z->img_comp[i].linebuf)
3061     Записывает в z->img_comp[i].linebuf значение NULL
3064 Возвращает why
```

<a id="sym-1838299"></a>

## stbi__process_frame_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3067 · function

```
int stbi__process_frame_header(stbi__jpeg * z,int scan)
```

AST · строки 3067–3148

```
3069 Объявляет — stbi__context *s = z->s;
3070 Объявляет — int Lf,p,i,q, h_max=1,v_max=1,c;
3071 Записывает в Lf значение stbi__get16be(s)
3071 Если (Lf < 11)
3071   Возвращает stbi__err("bad SOF len","Corrupt JPEG")
3072 Записывает в p значение stbi__get8(s)
3072 Если (p != 8)
3072   Возвращает stbi__err("only 8-bit","JPEG format not supported: 8-bit only")
3073 Записывает в s->img_y значение stbi__get16be(s)
3073 Если (s->img_y == 0)
3073   Возвращает stbi__err("no header height", "JPEG format not supported: delayed height")
3074 Записывает в s->img_x значение stbi__get16be(s)
3074 Если (s->img_x == 0)
3074   Возвращает stbi__err("0 width","Corrupt JPEG")
3075 Записывает в c значение stbi__get8(s)
3076 Если (c != 3 && c != 1 && c != 4)
3076   Возвращает stbi__err("bad component count","Corrupt JPEG")
3077 Записывает в s->img_n значение c
3078 Цикл — for (i=0; i < c; ++i)
3079   Записывает в z->img_comp[i].data значение NULL
3080   Записывает в z->img_comp[i].linebuf значение NULL
3083 Если (Lf != 8+3*s->img_n)
3083   Возвращает stbi__err("bad SOF len","Corrupt JPEG")
3085 Записывает в z->rgb значение 0
3086 Цикл — for (i=0; i < s->img_n; ++i)
3087   Объявляет — static const unsigned char rgb[3] = { 'R', 'G', 'B' };
3088   Записывает в z->img_comp[i].id значение stbi__get8(s)
3089   Если (s->img_n == 3 && z->img_comp[i].id == rgb[i])
3090     Операция — ++z->rgb
3091   Записывает в q значение stbi__get8(s)
3092   Записывает в z->img_comp[i].h значение (q >> 4)
3092   Если (!z->img_comp[i].h || z->img_comp[i].h > 4)
3092     Возвращает stbi__err("bad H","Corrupt JPEG")
3093   Записывает в z->img_comp[i].v значение q & 15
3093   Если (!z->img_comp[i].v || z->img_comp[i].v > 4)
3093     Возвращает stbi__err("bad V","Corrupt JPEG")
3094   Записывает в z->img_comp[i].tq значение stbi__get8(s)
3094   Если (z->img_comp[i].tq > 3)
3094     Возвращает stbi__err("bad TQ","Corrupt JPEG")
3097 Если (scan != STBI__SCAN_load)
3097   Возвращает 1
3099 Если (!stbi__mad3sizes_valid(s->img_x, s->img_y, s->img_n, 0))
3099   Возвращает stbi__err("too large", "Image too large to decode")
3101 Цикл — for (i=0; i < s->img_n; ++i)
3102   Если (z->img_comp[i].h > h_max)
3102     Записывает в h_max значение z->img_comp[i].h
3103   Если (z->img_comp[i].v > v_max)
3103     Записывает в v_max значение z->img_comp[i].v
3107 Записывает в z->img_h_max значение h_max
3108 Записывает в z->img_v_max значение v_max
3109 Записывает в z->img_mcu_w значение h_max * 8
3110 Записывает в z->img_mcu_h значение v_max * 8
3112 Записывает в z->img_mcu_x значение (s->img_x + z->img_mcu_w-1) / z->img_mcu_w
3113 Записывает в z->img_mcu_y значение (s->img_y + z->img_mcu_h-1) / z->img_mcu_h
3115 Цикл — for (i=0; i < s->img_n; ++i)
3117   Записывает в z->img_comp[i].x значение (s->img_x * z->img_comp[i].h + h_max-1) / h_max
3118   Записывает в z->img_comp[i].y значение (s->img_y * z->img_comp[i].v + v_max-1) / v_max
3126   Записывает в z->img_comp[i].w2 значение z->img_mcu_x * z->img_comp[i].h * 8
3127   Записывает в z->img_comp[i].h2 значение z->img_mcu_y * z->img_comp[i].v * 8
3128   Записывает в z->img_comp[i].coeff значение 0
3129   Записывает в z->img_comp[i].raw_coeff значение 0
3130   Записывает в z->img_comp[i].linebuf значение NULL
3131   Записывает в z->img_comp[i].raw_data значение stbi__malloc_mad2(z->img_comp[i].w2, z->img_comp[i].h2, 15)
3132   Если (z->img_comp[i].raw_data == NULL)
3133     Возвращает stbi__free_jpeg_components(z, i+1, stbi__err("outofmem", "Out of memory"))
3135   Записывает в z->img_comp[i].data значение (stbi_uc*) (((size_t) z->img_comp[i].raw_data + 15) & ~15)
3136   Если (z->progressive)
3138     Записывает в z->img_comp[i].coeff_w значение z->img_comp[i].w2 / 8
3139     Записывает в z->img_comp[i].coeff_h значение z->img_comp[i].h2 / 8
3140     Записывает в z->img_comp[i].raw_coeff значение stbi__malloc_mad3(z->img_comp[i].w2, z->img_comp[i].h2, sizeof(short), 15)
3141     Если (z->img_comp[i].raw_coeff == NULL)
3142       Возвращает stbi__free_jpeg_components(z, i+1, stbi__err("outofmem", "Out of memory"))
3143     Записывает в z->img_comp[i].coeff значение (short*) (((size_t) z->img_comp[i].raw_coeff + 15) & ~15)
3147 Возвращает 1
```

<a id="sym-1838300"></a>

## stbi__decode_jpeg_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3159 · function

```
int stbi__decode_jpeg_header(stbi__jpeg * z,int scan)
```

AST · строки 3159–3181

```
3161 Объявляет — int m;
3162 Записывает в z->jfif значение 0
3163 Записывает в z->app14_color_transform значение -1
3164 Записывает в z->marker значение STBI__MARKER_none
3165 Записывает в m значение stbi__get_marker(z)
3166 Если (!stbi__SOI(m))
3166   Возвращает stbi__err("no SOI","Corrupt JPEG")
3167 Если (scan == STBI__SCAN_type)
3167   Возвращает 1
3168 Записывает в m значение stbi__get_marker(z)
3169 Цикл с условием — while (!stbi__SOF(m))
3170   Если (!stbi__process_marker(z,m))
3170     Возвращает 0
3171   Записывает в m значение stbi__get_marker(z)
3172   Цикл с условием — while (m == STBI__MARKER_none)
3174     Если (stbi__at_eof(z->s))
3174       Возвращает stbi__err("no SOF", "Corrupt JPEG")
3175     Записывает в m значение stbi__get_marker(z)
3178 Записывает в z->progressive значение stbi__SOF_progressive(m)
3179 Если (!stbi__process_frame_header(z, scan))
3179   Возвращает 0
3180 Возвращает 1
```

<a id="sym-1838301"></a>

## stbi__decode_jpeg_image

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3184 · function

```
int stbi__decode_jpeg_image(stbi__jpeg * j)
```

AST · строки 3184–3222

```
3186 Объявляет — int m;
3187 Цикл — for (m = 0; m < 4; m++)
3188   Записывает в j->img_comp[m].raw_data значение NULL
3189   Записывает в j->img_comp[m].raw_coeff значение NULL
3191 Записывает в j->restart_interval значение 0
3192 Если (!stbi__decode_jpeg_header(j, STBI__SCAN_load))
3192   Возвращает 0
3193 Записывает в m значение stbi__get_marker(j)
3194 Цикл с условием — while (!stbi__EOI(m))
3195   Если (stbi__SOS(m))
3196     Если (!stbi__process_scan_header(j))
3196       Возвращает 0
3197     Если (!stbi__parse_entropy_coded_data(j))
3197       Возвращает 0
3198     Если (j->marker == STBI__MARKER_none )
3200       Цикл с условием — while (!stbi__at_eof(j->s))
3201         Объявляет — int x = stbi__get8(j->s);
3202         Если (x == 255)
3203           Записывает в j->marker значение stbi__get8(j->s)
3204           Выходит из ближайшего цикла или switch — break;
3209   Иначе
3209     Если (stbi__DNL(m))
3210       Объявляет — int Ld = stbi__get16be(j->s);
3211       Объявляет — stbi__uint32 NL = stbi__get16be(j->s);
3212       Если (Ld != 4)
3212         Возвращает stbi__err("bad DNL len", "Corrupt JPEG")
3213       Если (NL != j->s->img_y)
3213         Возвращает stbi__err("bad DNL height", "Corrupt JPEG")
3214     Иначе
3215       Если (!stbi__process_marker(j, m))
3215         Возвращает 0
3217   Записывает в m значение stbi__get_marker(j)
3219 Если (j->progressive)
3220   Вызывает stbi__jpeg_finish(j)
3221 Возвращает 1
```

<a id="sym-1838302"></a>

## resample_row_1

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3231 · function

```
stbi_uc * resample_row_1(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3231–3238

```
3233 Вызывает STBI_NOTUSED(out)
3234 Вызывает STBI_NOTUSED(in_far)
3235 Вызывает STBI_NOTUSED(w)
3236 Вызывает STBI_NOTUSED(hs)
3237 Возвращает in_near
```

<a id="sym-1838303"></a>

## stbi__resample_row_v_2

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3240 · function

```
stbi_uc * stbi__resample_row_v_2(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3240–3248

```
3243 Объявляет — int i;
3244 Вызывает STBI_NOTUSED(hs)
3245 Цикл — for (i=0; i < w; ++i)
3246   Записывает в out[i] значение stbi__div4(3*in_near[i] + in_far[i] + 2)
3247 Возвращает out
```

<a id="sym-1838304"></a>

## stbi__resample_row_h_2

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3250 · function

```
stbi_uc * stbi__resample_row_h_2(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3250–3276

```
3253 Объявляет — int i;
3254 Объявляет — stbi_uc *input = in_near;
3256 Если (w == 1)
3258   Записывает в out[0] значение out[1] = input[0]
3259   Возвращает out
3262 Записывает в out[0] значение input[0]
3263 Записывает в out[1] значение stbi__div4(input[0]*3 + input[1] + 2)
3264 Цикл — for (i=1; i < w-1; ++i)
3265   Объявляет — int n = 3*input[i]+2;
3266   Записывает в out[i*2+0] значение stbi__div4(n+input[i-1])
3267   Записывает в out[i*2+1] значение stbi__div4(n+input[i+1])
3269 Записывает в out[i*2+0] значение stbi__div4(input[w-2]*3 + input[w-1] + 2)
3270 Записывает в out[i*2+1] значение input[w-1]
3272 Вызывает STBI_NOTUSED(in_far)
3273 Вызывает STBI_NOTUSED(hs)
3275 Возвращает out
```

<a id="sym-1838305"></a>

## stbi__resample_row_hv_2

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3280 · function

```
stbi_uc * stbi__resample_row_hv_2(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3280–3302

```
3283 Объявляет — int i,t0,t1;
3284 Если (w == 1)
3285   Записывает в out[0] значение out[1] = stbi__div4(3*in_near[0] + in_far[0] + 2)
3286   Возвращает out
3289 Записывает в t1 значение 3*in_near[0] + in_far[0]
3290 Записывает в out[0] значение stbi__div4(t1+2)
3291 Цикл — for (i=1; i < w; ++i)
3292   Записывает в t0 значение t1
3293   Записывает в t1 значение 3*in_near[i]+in_far[i]
3294   Записывает в out[i*2-1] значение stbi__div16(3*t0 + t1 + 8)
3295   Записывает в out[i*2 ] значение stbi__div16(3*t1 + t0 + 8)
3297 Записывает в out[w*2-1] значение stbi__div4(t1+2)
3299 Вызывает STBI_NOTUSED(hs)
3301 Возвращает out
```

<a id="sym-1838306"></a>

## stbi__resample_row_hv_2_simd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3305 · function

```
stbi_uc * stbi__resample_row_hv_2_simd(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3305–3418

```
3308 Объявляет — int i=0,t0,t1;
3310 Если (w == 1)
3311   Записывает в out[0] значение out[1] = stbi__div4(3*in_near[0] + in_far[0] + 2)
3312   Возвращает out
3315 Записывает в t1 значение 3*in_near[0] + in_far[0]
3319 Цикл — for (; i < ((w-1) & ~7); i += 8)
3320   Ветка препроцессора — #if defined(STBI_SSE2)
3323     Объявляет — __m128i zero = _mm_setzero_si128();
3324     Объявляет — __m128i farb = _mm_loadl_epi64((__m128i *) (in_far + i));
3325     Объявляет — __m128i nearb = _mm_loadl_epi64((__m128i *) (in_near + i));
3326     Объявляет — __m128i farw = _mm_unpacklo_epi8(farb, zero);
3327     Объявляет — __m128i nearw = _mm_unpacklo_epi8(nearb, zero);
3328     Объявляет — __m128i diff = _mm_sub_epi16(farw, nearw);
3329     Объявляет — __m128i nears = _mm_slli_epi16(nearw, 2);
3330     Объявляет — __m128i curr = _mm_add_epi16(nears, diff);
3337     Объявляет — __m128i prv0 = _mm_slli_si128(curr, 2);
3338     Объявляет — __m128i nxt0 = _mm_srli_si128(curr, 2);
3339     Объявляет — __m128i prev = _mm_insert_epi16(prv0, t1, 0);
3340     Объявляет — __m128i next = _mm_insert_epi16(nxt0, 3*in_near[i+8] + in_far[i+8], 7);
3346     Объявляет — __m128i bias = _mm_set1_epi16(8);
3347     Объявляет — __m128i curs = _mm_slli_epi16(curr, 2);
3348     Объявляет — __m128i prvd = _mm_sub_epi16(prev, curr);
3349     Объявляет — __m128i nxtd = _mm_sub_epi16(next, curr);
3350     Объявляет — __m128i curb = _mm_add_epi16(curs, bias);
3351     Объявляет — __m128i even = _mm_add_epi16(prvd, curb);
3352     Объявляет — __m128i odd = _mm_add_epi16(nxtd, curb);
3355     Объявляет — __m128i int0 = _mm_unpacklo_epi16(even, odd);
3356     Объявляет — __m128i int1 = _mm_unpackhi_epi16(even, odd);
3357     Объявляет — __m128i de0 = _mm_srli_epi16(int0, 4);
3358     Объявляет — __m128i de1 = _mm_srli_epi16(int1, 4);
3361     Объявляет — __m128i outv = _mm_packus_epi16(de0, de1);
3362     Вызывает _mm_storeu_si128((__m128i *) (out + i*2), outv)
3363     Ветка препроцессора — #elif defined(STBI_NEON)
3366       Объявляет — uint8x8_t farb = vld1_u8(in_far + i);
3367       Объявляет — uint8x8_t nearb = vld1_u8(in_near + i);
3368       Объявляет — int16x8_t diff = vreinterpretq_s16_u16(vsubl_u8(farb, nearb));
3369       Объявляет — int16x8_t nears = vreinterpretq_s16_u16(vshll_n_u8(nearb, 2));
3370       Объявляет — int16x8_t curr = vaddq_s16(nears, diff);
3377       Объявляет — int16x8_t prv0 = vextq_s16(curr, curr, 7);
3378       Объявляет — int16x8_t nxt0 = vextq_s16(curr, curr, 1);
3379       Объявляет — int16x8_t prev = vsetq_lane_s16(t1, prv0, 0);
3380       Объявляет — int16x8_t next = vsetq_lane_s16(3*in_near[i+8] + in_far[i+8], nxt0, 7);
3386       Объявляет — int16x8_t curs = vshlq_n_s16(curr, 2);
3387       Объявляет — int16x8_t prvd = vsubq_s16(prev, curr);
3388       Объявляет — int16x8_t nxtd = vsubq_s16(next, curr);
3389       Объявляет — int16x8_t even = vaddq_s16(curs, prvd);
3390       Объявляет — int16x8_t odd = vaddq_s16(curs, nxtd);
3393       Объявляет — uint8x8x2_t o;
3394       Записывает в o.val[0] значение vqrshrun_n_s16(even, 4)
3395       Записывает в o.val[1] значение vqrshrun_n_s16(odd, 4)
3396       Вызывает vst2_u8(out + i*2, o)
3400   Записывает в t1 значение 3*in_near[i+7] + in_far[i+7]
3403 Записывает в t0 значение t1
3404 Записывает в t1 значение 3*in_near[i] + in_far[i]
3405 Записывает в out[i*2] значение stbi__div16(3*t1 + t0 + 8)
3407 Цикл — for (++i; i < w; ++i)
3408   Записывает в t0 значение t1
3409   Записывает в t1 значение 3*in_near[i]+in_far[i]
3410   Записывает в out[i*2-1] значение stbi__div16(3*t0 + t1 + 8)
3411   Записывает в out[i*2 ] значение stbi__div16(3*t1 + t0 + 8)
3413 Записывает в out[w*2-1] значение stbi__div4(t1+2)
3415 Вызывает STBI_NOTUSED(hs)
3417 Возвращает out
```

<a id="sym-1838307"></a>

## stbi__resample_row_generic

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3421 · function

```
stbi_uc * stbi__resample_row_generic(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3421–3430

```
3424 Объявляет — int i,j;
3425 Вызывает STBI_NOTUSED(in_far)
3426 Цикл — for (i=0; i < w; ++i)
3427   Цикл — for (j=0; j < hs; ++j)
3428     Записывает в out[i*hs+j] значение in_near[i]
3429 Возвращает out
```

<a id="sym-1838308"></a>

## stbi__YCbCr_to_RGB_row

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3435 · function

```
void stbi__YCbCr_to_RGB_row(stbi_uc * out,const stbi_uc * y,const stbi_uc * pcb,const stbi_uc * pcr,int count,int step)
```

AST · строки 3435–3458

```
3437 Объявляет — int i;
3438 Цикл — for (i=0; i < count; ++i)
3439   Объявляет — int y_fixed = (y[i] << 20) + (1<<19);
3440   Объявляет — int r,g,b;
3441   Объявляет — int cr = pcr[i] - 128;
3442   Объявляет — int cb = pcb[i] - 128;
3443   Записывает в r значение y_fixed + cr* stbi__float2fixed(1.40200f)
3444   Записывает в g значение y_fixed + (cr*-stbi__float2fixed(0.71414f)) + ((cb*-stbi__float2fixed(0.34414f)) & 0xffff0000)
3445   Записывает в b значение y_fixed + cb* stbi__float2fixed(1.77200f)
3446   Обновляет r операцией >>= с 20
3447   Обновляет g операцией >>= с 20
3448   Обновляет b операцией >>= с 20
3449   Если ((unsigned) r > 255)
3449     Если (r < 0)
3449       Записывает в r значение 0
3449     Иначе
3449       Записывает в r значение 255
3450   Если ((unsigned) g > 255)
3450     Если (g < 0)
3450       Записывает в g значение 0
3450     Иначе
3450       Записывает в g значение 255
3451   Если ((unsigned) b > 255)
3451     Если (b < 0)
3451       Записывает в b значение 0
3451     Иначе
3451       Записывает в b значение 255
3452   Записывает в out[0] значение (stbi_uc)r
3453   Записывает в out[1] значение (stbi_uc)g
3454   Записывает в out[2] значение (stbi_uc)b
3455   Записывает в out[3] значение 255
3456   Обновляет out операцией += с step
```

<a id="sym-1838309"></a>

## stbi__YCbCr_to_RGB_simd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3461 · function

```
void stbi__YCbCr_to_RGB_simd(stbi_uc * out,stbi_uc const * y,stbi_uc const * pcb,stbi_uc const * pcr,int count,int step)
```

AST · строки 3461–3592

```
3463 Объявляет — int i = 0;
3465 Ветка препроцессора — #ifdef STBI_SSE2
3469   Если (step == 4)
3471     Объявляет — __m128i signflip = _mm_set1_epi8(-0x80);
3472     Объявляет — __m128i cr_const0 = _mm_set1_epi16( (short) ( 1.40200f*4096.0f+0.5f));
3473     Объявляет — __m128i cr_const1 = _mm_set1_epi16( - (short) ( 0.71414f*4096.0f+0.5f));
3474     Объявляет — __m128i cb_const0 = _mm_set1_epi16( - (short) ( 0.34414f*4096.0f+0.5f));
3475     Объявляет — __m128i cb_const1 = _mm_set1_epi16( (short) ( 1.77200f*4096.0f+0.5f));
3476     Объявляет — __m128i y_bias = _mm_set1_epi8((char) (unsigned char) 128);
3477     Объявляет — __m128i xw = _mm_set1_epi16(255);
3479     Цикл — for (; i+7 < count; i += 8)
3481       Объявляет — __m128i y_bytes = _mm_loadl_epi64((__m128i *) (y+i));
3482       Объявляет — __m128i cr_bytes = _mm_loadl_epi64((__m128i *) (pcr+i));
3483       Объявляет — __m128i cb_bytes = _mm_loadl_epi64((__m128i *) (pcb+i));
3484       Объявляет — __m128i cr_biased = _mm_xor_si128(cr_bytes, signflip);
3485       Объявляет — __m128i cb_biased = _mm_xor_si128(cb_bytes, signflip);
3488       Объявляет — __m128i yw = _mm_unpacklo_epi8(y_bias, y_bytes);
3489       Объявляет — __m128i crw = _mm_unpacklo_epi8(_mm_setzero_si128(), cr_biased);
3490       Объявляет — __m128i cbw = _mm_unpacklo_epi8(_mm_setzero_si128(), cb_biased);
3493       Объявляет — __m128i yws = _mm_srli_epi16(yw, 4);
3494       Объявляет — __m128i cr0 = _mm_mulhi_epi16(cr_const0, crw);
3495       Объявляет — __m128i cb0 = _mm_mulhi_epi16(cb_const0, cbw);
3496       Объявляет — __m128i cb1 = _mm_mulhi_epi16(cbw, cb_const1);
3497       Объявляет — __m128i cr1 = _mm_mulhi_epi16(crw, cr_const1);
3498       Объявляет — __m128i rws = _mm_add_epi16(cr0, yws);
3499       Объявляет — __m128i gwt = _mm_add_epi16(cb0, yws);
3500       Объявляет — __m128i bws = _mm_add_epi16(yws, cb1);
3501       Объявляет — __m128i gws = _mm_add_epi16(gwt, cr1);
3504       Объявляет — __m128i rw = _mm_srai_epi16(rws, 4);
3505       Объявляет — __m128i bw = _mm_srai_epi16(bws, 4);
3506       Объявляет — __m128i gw = _mm_srai_epi16(gws, 4);
3509       Объявляет — __m128i brb = _mm_packus_epi16(rw, bw);
3510       Объявляет — __m128i gxb = _mm_packus_epi16(gw, xw);
3513       Объявляет — __m128i t0 = _mm_unpacklo_epi8(brb, gxb);
3514       Объявляет — __m128i t1 = _mm_unpackhi_epi8(brb, gxb);
3515       Объявляет — __m128i o0 = _mm_unpacklo_epi16(t0, t1);
3516       Объявляет — __m128i o1 = _mm_unpackhi_epi16(t0, t1);
3519       Вызывает _mm_storeu_si128((__m128i *) (out + 0), o0)
3520       Вызывает _mm_storeu_si128((__m128i *) (out + 16), o1)
3521       Обновляет out операцией += с 32
3526 Ветка препроцессора — #ifdef STBI_NEON
3528   Если (step == 4)
3530     Объявляет — uint8x8_t signflip = vdup_n_u8(0x80);
3531     Объявляет — int16x8_t cr_const0 = vdupq_n_s16( (short) ( 1.40200f*4096.0f+0.5f));
3532     Объявляет — int16x8_t cr_const1 = vdupq_n_s16( - (short) ( 0.71414f*4096.0f+0.5f));
3533     Объявляет — int16x8_t cb_const0 = vdupq_n_s16( - (short) ( 0.34414f*4096.0f+0.5f));
3534     Объявляет — int16x8_t cb_const1 = vdupq_n_s16( (short) ( 1.77200f*4096.0f+0.5f));
3536     Цикл — for (; i+7 < count; i += 8)
3538       Объявляет — uint8x8_t y_bytes = vld1_u8(y + i);
3539       Объявляет — uint8x8_t cr_bytes = vld1_u8(pcr + i);
3540       Объявляет — uint8x8_t cb_bytes = vld1_u8(pcb + i);
3541       Объявляет — int8x8_t cr_biased = vreinterpret_s8_u8(vsub_u8(cr_bytes, signflip));
3542       Объявляет — int8x8_t cb_biased = vreinterpret_s8_u8(vsub_u8(cb_bytes, signflip));
3545       Объявляет — int16x8_t yws = vreinterpretq_s16_u16(vshll_n_u8(y_bytes, 4));
3546       Объявляет — int16x8_t crw = vshll_n_s8(cr_biased, 7);
3547       Объявляет — int16x8_t cbw = vshll_n_s8(cb_biased, 7);
3550       Объявляет — int16x8_t cr0 = vqdmulhq_s16(crw, cr_const0);
3551       Объявляет — int16x8_t cb0 = vqdmulhq_s16(cbw, cb_const0);
3552       Объявляет — int16x8_t cr1 = vqdmulhq_s16(crw, cr_const1);
3553       Объявляет — int16x8_t cb1 = vqdmulhq_s16(cbw, cb_const1);
3554       Объявляет — int16x8_t rws = vaddq_s16(yws, cr0);
3555       Объявляет — int16x8_t gws = vaddq_s16(vaddq_s16(yws, cb0), cr1);
3556       Объявляет — int16x8_t bws = vaddq_s16(yws, cb1);
3559       Объявляет — uint8x8x4_t o;
3560       Записывает в o.val[0] значение vqrshrun_n_s16(rws, 4)
3561       Записывает в o.val[1] значение vqrshrun_n_s16(gws, 4)
3562       Записывает в o.val[2] значение vqrshrun_n_s16(bws, 4)
3563       Записывает в o.val[3] значение vdup_n_u8(255)
3566       Вызывает vst4_u8(out, o)
3567       Обновляет out операцией += с 8*4
3572 Цикл — for (; i < count; ++i)
3573   Объявляет — int y_fixed = (y[i] << 20) + (1<<19);
3574   Объявляет — int r,g,b;
3575   Объявляет — int cr = pcr[i] - 128;
3576   Объявляет — int cb = pcb[i] - 128;
3577   Записывает в r значение y_fixed + cr* stbi__float2fixed(1.40200f)
3578   Записывает в g значение y_fixed + cr*-stbi__float2fixed(0.71414f) + ((cb*-stbi__float2fixed(0.34414f)) & 0xffff0000)
3579   Записывает в b значение y_fixed + cb* stbi__float2fixed(1.77200f)
3580   Обновляет r операцией >>= с 20
3581   Обновляет g операцией >>= с 20
3582   Обновляет b операцией >>= с 20
3583   Если ((unsigned) r > 255)
3583     Если (r < 0)
3583       Записывает в r значение 0
3583     Иначе
3583       Записывает в r значение 255
3584   Если ((unsigned) g > 255)
3584     Если (g < 0)
3584       Записывает в g значение 0
3584     Иначе
3584       Записывает в g значение 255
3585   Если ((unsigned) b > 255)
3585     Если (b < 0)
3585       Записывает в b значение 0
3585     Иначе
3585       Записывает в b значение 255
3586   Записывает в out[0] значение (stbi_uc)r
3587   Записывает в out[1] значение (stbi_uc)g
3588   Записывает в out[2] значение (stbi_uc)b
3589   Записывает в out[3] значение 255
3590   Обновляет out операцией += с step
```

<a id="sym-1838310"></a>

## stbi__setup_jpeg

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3596 · function

```
void stbi__setup_jpeg(stbi__jpeg * j)
```

AST · строки 3596–3615

```
3598 Записывает в j->idct_block_kernel значение stbi__idct_block
3599 Записывает в j->YCbCr_to_RGB_kernel значение stbi__YCbCr_to_RGB_row
3600 Записывает в j->resample_row_hv_2_kernel значение stbi__resample_row_hv_2
3602 Ветка препроцессора — #ifdef STBI_SSE2
3603   Если (stbi__sse2_available())
3604     Записывает в j->idct_block_kernel значение stbi__idct_simd
3605     Записывает в j->YCbCr_to_RGB_kernel значение stbi__YCbCr_to_RGB_simd
3606     Записывает в j->resample_row_hv_2_kernel значение stbi__resample_row_hv_2_simd
3610 Ветка препроцессора — #ifdef STBI_NEON
3611   Записывает в j->idct_block_kernel значение stbi__idct_simd
3612   Записывает в j->YCbCr_to_RGB_kernel значение stbi__YCbCr_to_RGB_simd
3613   Записывает в j->resample_row_hv_2_kernel значение stbi__resample_row_hv_2_simd
```

<a id="sym-1838311"></a>

## stbi__cleanup_jpeg

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3618 · function

```
void stbi__cleanup_jpeg(stbi__jpeg * j)
```

Передаёт управление stbi__free_jpeg_components с аргументами j, j->s->img_n, 0. Сам вызов записан как отдельная инструкция.

AST · строки 3618–3621

```
3620 Вызывает stbi__free_jpeg_components(j, j->s->img_n, 0)
```

<a id="sym-1838312"></a>

## stbi__blinn_8x8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3634 · function

```
stbi_uc stbi__blinn_8x8(stbi_uc x,stbi_uc y)
```

AST · строки 3634–3638

```
3636 Объявляет — unsigned int t = x*y + 128;
3637 Возвращает (stbi_uc) ((t + (t >>8)) >> 8)
```

<a id="sym-1838313"></a>

## load_jpeg_image

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3640 · function

```
stbi_uc * load_jpeg_image(stbi__jpeg * z,int * out_x,int * out_y,int * comp,int req_comp)
```

AST · строки 3640–3797

```
3642 Объявляет — int n, decode_n, is_rgb;
3643 Записывает в z->s->img_n значение 0
3646 Если (req_comp < 0 || req_comp > 4)
3646   Возвращает stbi__errpuc("bad req_comp", "Internal error")
3649 Если (!stbi__decode_jpeg_image(z))
3649   Вызывает stbi__cleanup_jpeg(z)
3649   Возвращает NULL
3652 Записывает в n значение req_comp ? req_comp : z->s->img_n >= 3 ? 3 : 1
3654 Записывает в is_rgb значение z->s->img_n == 3 && (z->rgb == 3 || (z->app14_color_transform == 0 && !z->jfif))
3656 Если (z->s->img_n == 3 && n < 3 && !is_rgb)
3657   Записывает в decode_n значение 1
3658 Иначе
3659   Записывает в decode_n значение z->s->img_n
3663 Объявляет — int k;
3664 Объявляет — unsigned int i,j;
3665 Объявляет — stbi_uc *output;
3666 Объявляет — stbi_uc *coutput[4] = { NULL, NULL, NULL, NULL };
3668 Объявляет — stbi__resample res_comp[4];
3670 Цикл — for (k=0; k < decode_n; ++k)
3671   Объявляет — stbi__resample *r = &res_comp[k];
3675   Записывает в z->img_comp[k].linebuf значение (stbi_uc *) stbi__malloc(z->s->img_x + 3)
3676   Если (!z->img_comp[k].linebuf)
3676     Вызывает stbi__cleanup_jpeg(z)
3676     Возвращает stbi__errpuc("outofmem", "Out of memory")
3678   Записывает в r->hs значение z->img_h_max / z->img_comp[k].h
3679   Записывает в r->vs значение z->img_v_max / z->img_comp[k].v
3680   Записывает в r->ystep значение r->vs >> 1
3681   Записывает в r->w_lores значение (z->s->img_x + r->hs-1) / r->hs
3682   Записывает в r->ypos значение 0
3683   Записывает в r->line0 значение r->line1 = z->img_comp[k].data
3685   Если (r->hs == 1 && r->vs == 1)
3685     Записывает в r->resample значение resample_row_1
3686   Иначе
3686     Если (r->hs == 1 && r->vs == 2)
3686       Записывает в r->resample значение stbi__resample_row_v_2
3687     Иначе
3687       Если (r->hs == 2 && r->vs == 1)
3687         Записывает в r->resample значение stbi__resample_row_h_2
3688       Иначе
3688         Если (r->hs == 2 && r->vs == 2)
3688           Записывает в r->resample значение z->resample_row_hv_2_kernel
3689         Иначе
3689           Записывает в r->resample значение stbi__resample_row_generic
3693 Записывает в output значение (stbi_uc *) stbi__malloc_mad3(n, z->s->img_x, z->s->img_y, 1)
3694 Если (!output)
3694   Вызывает stbi__cleanup_jpeg(z)
3694   Возвращает stbi__errpuc("outofmem", "Out of memory")
3697 Цикл — for (j=0; j < z->s->img_y; ++j)
3698   Объявляет — stbi_uc *out = output + n * z->s->img_x * j;
3699   Цикл — for (k=0; k < decode_n; ++k)
3700     Объявляет — stbi__resample *r = &res_comp[k];
3701     Объявляет — int y_bot = r->ystep >= (r->vs >> 1);
3702     Записывает в coutput[k] значение r->resample(z->img_comp[k].linebuf, y_bot ? r->line1 : r->line0, y_bot ? r->line0 : r->line1, r->w_lores, r->hs)
3706     Если (++r->ystep >= r->vs)
3707       Записывает в r->ystep значение 0
3708       Записывает в r->line0 значение r->line1
3709       Если (++r->ypos < z->img_comp[k].y)
3710         Обновляет r->line1 операцией += с z->img_comp[k].w2
3713   Если (n >= 3)
3714     Объявляет — stbi_uc *y = coutput[0];
3715     Если (z->s->img_n == 3)
3716       Если (is_rgb)
3717         Цикл — for (i=0; i < z->s->img_x; ++i)
3718           Записывает в out[0] значение y[i]
3719           Записывает в out[1] значение coutput[1][i]
3720           Записывает в out[2] значение coutput[2][i]
3721           Записывает в out[3] значение 255
3722           Обновляет out операцией += с n
3724       Иначе
3725         Вызывает z->YCbCr_to_RGB_kernel(out, y, coutput[1], coutput[2], z->s->img_x, n)
3727     Иначе
3727       Если (z->s->img_n == 4)
3728         Если (z->app14_color_transform == 0)
3729           Цикл — for (i=0; i < z->s->img_x; ++i)
3730             Объявляет — stbi_uc m = coutput[3][i];
3731             Записывает в out[0] значение stbi__blinn_8x8(coutput[0][i], m)
3732             Записывает в out[1] значение stbi__blinn_8x8(coutput[1][i], m)
3733             Записывает в out[2] значение stbi__blinn_8x8(coutput[2][i], m)
3734             Записывает в out[3] значение 255
3735             Обновляет out операцией += с n
3737         Иначе
3737           Если (z->app14_color_transform == 2)
3738             Вызывает z->YCbCr_to_RGB_kernel(out, y, coutput[1], coutput[2], z->s->img_x, n)
3739             Цикл — for (i=0; i < z->s->img_x; ++i)
3740               Объявляет — stbi_uc m = coutput[3][i];
3741               Записывает в out[0] значение stbi__blinn_8x8(255 - out[0], m)
3742               Записывает в out[1] значение stbi__blinn_8x8(255 - out[1], m)
3743               Записывает в out[2] значение stbi__blinn_8x8(255 - out[2], m)
3744               Обновляет out операцией += с n
3746           Иначе
3747             Вызывает z->YCbCr_to_RGB_kernel(out, y, coutput[1], coutput[2], z->s->img_x, n)
3749       Иначе
3750         Цикл — for (i=0; i < z->s->img_x; ++i)
3751           Записывает в out[0] значение out[1] = out[2] = y[i]
3752           Записывает в out[3] значение 255
3753           Обновляет out операцией += с n
3755   Иначе
3756     Если (is_rgb)
3757       Если (n == 1)
3758         Цикл — for (i=0; i < z->s->img_x; ++i)
3759           Записывает в *out++ значение stbi__compute_y(coutput[0][i], coutput[1][i], coutput[2][i])
3760       Иначе
3761         Цикл — for (i=0; i < z->s->img_x; ++i, out += 2)
3762           Записывает в out[0] значение stbi__compute_y(coutput[0][i], coutput[1][i], coutput[2][i])
3763           Записывает в out[1] значение 255
3766     Иначе
3766       Если (z->s->img_n == 4 && z->app14_color_transform == 0)
3767         Цикл — for (i=0; i < z->s->img_x; ++i)
3768           Объявляет — stbi_uc m = coutput[3][i];
3769           Объявляет — stbi_uc r = stbi__blinn_8x8(coutput[0][i], m);
3770           Объявляет — stbi_uc g = stbi__blinn_8x8(coutput[1][i], m);
3771           Объявляет — stbi_uc b = stbi__blinn_8x8(coutput[2][i], m);
3772           Записывает в out[0] значение stbi__compute_y(r, g, b)
3773           Записывает в out[1] значение 255
3774           Обновляет out операцией += с n
3776       Иначе
3776         Если (z->s->img_n == 4 && z->app14_color_transform == 2)
3777           Цикл — for (i=0; i < z->s->img_x; ++i)
3778             Записывает в out[0] значение stbi__blinn_8x8(255 - coutput[0][i], coutput[3][i])
3779             Записывает в out[1] значение 255
3780             Обновляет out операцией += с n
3782         Иначе
3783           Объявляет — stbi_uc *y = coutput[0];
3784           Если (n == 1)
3785             Цикл — for (i=0; i < z->s->img_x; ++i)
3785               Записывает в out[i] значение y[i]
3786           Иначе
3787             Цикл — for (i=0; i < z->s->img_x; ++i)
3787               Записывает в *out++ значение y[i]
3787               Записывает в *out++ значение 255
3791 Вызывает stbi__cleanup_jpeg(z)
3792 Записывает в *out_x значение z->s->img_x
3793 Записывает в *out_y значение z->s->img_y
3794 Если (comp)
3794   Записывает в *comp значение z->s->img_n >= 3 ? 3 : 1
3795 Возвращает output
```

<a id="sym-1838314"></a>

## stbi__jpeg_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3799 · function

```
void * stbi__jpeg_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 3799–3809

```
3801 Объявляет — unsigned char* result;
3802 Объявляет — stbi__jpeg* j = (stbi__jpeg*) stbi__malloc(sizeof(stbi__jpeg));
3803 Вызывает STBI_NOTUSED(ri)
3804 Записывает в j->s значение s
3805 Вызывает stbi__setup_jpeg(j)
3806 Записывает в result значение load_jpeg_image(j, x,y,comp,req_comp)
3807 Вызывает STBI_FREE(j)
3808 Возвращает result
```

<a id="sym-1838315"></a>

## stbi__jpeg_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3811 · function

```
int stbi__jpeg_test(stbi__context * s)
```

AST · строки 3811–3821

```
3813 Объявляет — int r;
3814 Объявляет — stbi__jpeg* j = (stbi__jpeg*)stbi__malloc(sizeof(stbi__jpeg));
3815 Записывает в j->s значение s
3816 Вызывает stbi__setup_jpeg(j)
3817 Записывает в r значение stbi__decode_jpeg_header(j, STBI__SCAN_type)
3818 Вызывает stbi__rewind(s)
3819 Вызывает STBI_FREE(j)
3820 Возвращает r
```

<a id="sym-1838316"></a>

## stbi__jpeg_info_raw

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3823 · function

```
int stbi__jpeg_info_raw(stbi__jpeg * j,int * x,int * y,int * comp)
```

AST · строки 3823–3833

```
3825 Если (!stbi__decode_jpeg_header(j, STBI__SCAN_header))
3826   Вызывает stbi__rewind( j->s )
3827   Возвращает 0
3829 Если (x)
3829   Записывает в *x значение j->s->img_x
3830 Если (y)
3830   Записывает в *y значение j->s->img_y
3831 Если (comp)
3831   Записывает в *comp значение j->s->img_n >= 3 ? 3 : 1
3832 Возвращает 1
```

<a id="sym-1838317"></a>

## stbi__jpeg_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3835 · function

```
int stbi__jpeg_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 3835–3843

```
3837 Объявляет — int result;
3838 Объявляет — stbi__jpeg* j = (stbi__jpeg*) (stbi__malloc(sizeof(stbi__jpeg)));
3839 Записывает в j->s значение s
3840 Записывает в result значение stbi__jpeg_info_raw(j, x, y, comp)
3841 Вызывает STBI_FREE(j)
3842 Возвращает result
```

<a id="sym-1838318"></a>

## stbi__bitreverse16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3871 · function

```
stbi_inline int stbi__bitreverse16(int n)
```

AST · строки 3871–3878

```
3873 Записывает в n значение ((n & 0xAAAA) >> 1) | ((n & 0x5555) << 1)
3874 Записывает в n значение ((n & 0xCCCC) >> 2) | ((n & 0x3333) << 2)
3875 Записывает в n значение ((n & 0xF0F0) >> 4) | ((n & 0x0F0F) << 4)
3876 Записывает в n значение ((n & 0xFF00) >> 8) | ((n & 0x00FF) << 8)
3877 Возвращает n
```

<a id="sym-1838319"></a>

## stbi__bit_reverse

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3880 · function

```
stbi_inline int stbi__bit_reverse(int v,int bits)
```

AST · строки 3880–3886

```
3882 Вызывает STBI_ASSERT(bits <= 16)
3885 Возвращает stbi__bitreverse16(v) >> (16-bits)
```

<a id="sym-1838320"></a>

## stbi__zbuild_huffman

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3888 · function

```
int stbi__zbuild_huffman(stbi__zhuffman * z,const stbi_uc * sizelist,int num)
```

AST · строки 3888–3933

```
3890 Объявляет — int i,k=0;
3891 Объявляет — int code, next_code[16], sizes[17];
3894 Вызывает memset(sizes, 0, sizeof(sizes))
3895 Вызывает memset(z->fast, 0, sizeof(z->fast))
3896 Цикл — for (i=0; i < num; ++i)
3897   Операция — ++sizes[sizelist[i]]
3898 Записывает в sizes[0] значение 0
3899 Цикл — for (i=1; i < 16; ++i)
3900   Если (sizes[i] > (1 << i))
3901     Возвращает stbi__err("bad sizes", "Corrupt PNG")
3902 Записывает в code значение 0
3903 Цикл — for (i=1; i < 16; ++i)
3904   Записывает в next_code[i] значение code
3905   Записывает в z->firstcode[i] значение (stbi__uint16) code
3906   Записывает в z->firstsymbol[i] значение (stbi__uint16) k
3907   Записывает в code значение (code + sizes[i])
3908   Если (sizes[i])
3909     Если (code-1 >= (1 << i))
3909       Возвращает stbi__err("bad codelengths","Corrupt PNG")
3910   Записывает в z->maxcode[i] значение code << (16-i)
3911   Обновляет code операцией <<= с 1
3912   Обновляет k операцией += с sizes[i]
3914 Записывает в z->maxcode[16] значение 0x10000
3915 Цикл — for (i=0; i < num; ++i)
3916   Объявляет — int s = sizelist[i];
3917   Если (s)
3918     Объявляет — int c = next_code[s] - z->firstcode[s] + z->firstsymbol[s];
3919     Объявляет — stbi__uint16 fastv = (stbi__uint16) ((s << 9) | i);
3920     Записывает в z->size [c] значение (stbi_uc ) s
3921     Записывает в z->value[c] значение (stbi__uint16) i
3922     Если (s <= STBI__ZFAST_BITS)
3923       Объявляет — int j = stbi__bit_reverse(next_code[s],s);
3924       Цикл с условием — while (j < (1 << STBI__ZFAST_BITS))
3925         Записывает в z->fast[j] значение fastv
3926         Обновляет j операцией += с (1 << s)
3929     Операция — ++next_code[s]
3932 Возвращает 1
```

<a id="sym-1838321"></a>

## stbi__zget8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3955 · function

```
stbi_inline stbi_uc stbi__zget8(stbi__zbuf * z)
```

AST · строки 3955–3959

```
3957 Если (z->zbuffer >= z->zbuffer_end)
3957   Возвращает 0
3958 Возвращает *z->zbuffer++
```

<a id="sym-1838322"></a>

## stbi__fill_bits

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3961 · function

```
void stbi__fill_bits(stbi__zbuf * z)
```

AST · строки 3961–3968

```
3963 Тело цикла — do
3964   Вызывает STBI_ASSERT(z->code_buffer < (1U << z->num_bits))
3965   Обновляет z->code_buffer операцией |= с (unsigned int) stbi__zget8(z) << z->num_bits
3966   Обновляет z->num_bits операцией += с 8
3963 Условие продолжения — (z->num_bits <= 24)
```

<a id="sym-1838323"></a>

## stbi__zreceive

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3970 · function

```
stbi_inline unsigned int stbi__zreceive(stbi__zbuf * z,int n)
```

AST · строки 3970–3978

```
3972 Объявляет — unsigned int k;
3973 Если (z->num_bits < n)
3973   Вызывает stbi__fill_bits(z)
3974 Записывает в k значение z->code_buffer & ((1 << n) - 1)
3975 Обновляет z->code_buffer операцией >>= с n
3976 Обновляет z->num_bits операцией -= с n
3977 Возвращает k
```

<a id="sym-1838324"></a>

## stbi__zhuffman_decode_slowpath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3980 · function

```
int stbi__zhuffman_decode_slowpath(stbi__zbuf * a,stbi__zhuffman * z)
```

AST · строки 3980–3996

```
3982 Объявляет — int b,s,k;
3985 Записывает в k значение stbi__bit_reverse(a->code_buffer, 16)
3986 Цикл — for (s=STBI__ZFAST_BITS+1; ; ++s)
3987   Если (k < z->maxcode[s])
3988     Выходит из ближайшего цикла или switch — break;
3989 Если (s == 16)
3989   Возвращает -1
3991 Записывает в b значение (k >> (16-s)) - z->firstcode[s] + z->firstsymbol[s]
3992 Вызывает STBI_ASSERT(z->size[b] == s)
3993 Обновляет a->code_buffer операцией >>= с s
3994 Обновляет a->num_bits операцией -= с s
3995 Возвращает z->value[b]
```

<a id="sym-1838325"></a>

## stbi__zhuffman_decode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 3998 · function

```
stbi_inline int stbi__zhuffman_decode(stbi__zbuf * a,stbi__zhuffman * z)
```

AST · строки 3998–4010

```
4000 Объявляет — int b,s;
4001 Если (a->num_bits < 16)
4001   Вызывает stbi__fill_bits(a)
4002 Записывает в b значение z->fast[a->code_buffer & STBI__ZFAST_MASK]
4003 Если (b)
4004   Записывает в s значение b >> 9
4005   Обновляет a->code_buffer операцией >>= с s
4006   Обновляет a->num_bits операцией -= с s
4007   Возвращает b & 511
4009 Возвращает stbi__zhuffman_decode_slowpath(a, z)
```

<a id="sym-1838326"></a>

## stbi__zexpand

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4012 · function

```
int stbi__zexpand(stbi__zbuf * z,char * zout,int n)
```

AST · строки 4012–4029

```
4014 Объявляет — char *q;
4015 Объявляет — int cur, limit, old_limit;
4016 Записывает в z->zout значение zout
4017 Если (!z->z_expandable)
4017   Возвращает stbi__err("output buffer limit","Corrupt PNG")
4018 Записывает в cur значение (int) (z->zout - z->zout_start)
4019 Записывает в limit значение old_limit = (int) (z->zout_end - z->zout_start)
4020 Цикл с условием — while (cur + n > limit)
4021   Обновляет limit операцией *= с 2
4022 Записывает в q значение (char *) STBI_REALLOC_SIZED(z->zout_start, old_limit, limit)
4023 Вызывает STBI_NOTUSED(old_limit)
4024 Если (q == NULL)
4024   Возвращает stbi__err("outofmem", "Out of memory")
4025 Записывает в z->zout_start значение q
4026 Записывает в z->zout значение q + cur
4027 Записывает в z->zout_end значение q + limit
4028 Возвращает 1
```

<a id="sym-1838327"></a>

## stbi__parse_huffman_block

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4045 · function

```
int stbi__parse_huffman_block(stbi__zbuf * a)
```

AST · строки 4045–4085

```
4047 Объявляет — char *zout = a->zout;
4048 Цикл — for(;;)
4049   Объявляет — int z = stbi__zhuffman_decode(a, &a->z_length);
4050   Если (z < 256)
4051     Если (z < 0)
4051       Возвращает stbi__err("bad huffman code","Corrupt PNG")
4052     Если (zout >= a->zout_end)
4053       Если (!stbi__zexpand(a, zout, 1))
4053         Возвращает 0
4054       Записывает в zout значение a->zout
4056     Записывает в *zout++ значение (char) z
4057   Иначе
4058     Объявляет — stbi_uc *p;
4059     Объявляет — int len,dist;
4060     Если (z == 256)
4061       Записывает в a->zout значение zout
4062       Возвращает 1
4064     Обновляет z операцией -= с 257
4065     Записывает в len значение stbi__zlength_base[z]
4066     Если (stbi__zlength_extra[z])
4066       Обновляет len операцией += с stbi__zreceive(a, stbi__zlength_extra[z])
4067     Записывает в z значение stbi__zhuffman_decode(a, &a->z_distance)
4068     Если (z < 0)
4068       Возвращает stbi__err("bad huffman code","Corrupt PNG")
4069     Записывает в dist значение stbi__zdist_base[z]
4070     Если (stbi__zdist_extra[z])
4070       Обновляет dist операцией += с stbi__zreceive(a, stbi__zdist_extra[z])
4071     Если (zout - a->zout_start < dist)
4071       Возвращает stbi__err("bad dist","Corrupt PNG")
4072     Если (zout + len > a->zout_end)
4073       Если (!stbi__zexpand(a, zout, len))
4073         Возвращает 0
4074       Записывает в zout значение a->zout
4076     Записывает в p значение (stbi_uc *) (zout - dist)
4077     Если (dist == 1)
4078       Объявляет — stbi_uc v = *p;
4079       Если (len)
4079         Тело цикла — do
4079           Записывает в *zout++ значение v
4079         Условие продолжения — (--len)
4080     Иначе
4081       Если (len)
4081         Тело цикла — do
4081           Записывает в *zout++ значение *p++
4081         Условие продолжения — (--len)
```

<a id="sym-1838328"></a>

## stbi__compute_huffman_codes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4087 · function

```
int stbi__compute_huffman_codes(stbi__zbuf * a)
```

AST · строки 4087–4134

```
4089 Объявляет — static const stbi_uc length_dezigzag[19] = { 16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15 };
4090 Объявляет — stbi__zhuffman z_codelength;
4091 Объявляет — stbi_uc lencodes[286+32+137];
4092 Объявляет — stbi_uc codelength_sizes[19];
4093 Объявляет — int i,n;
4095 Объявляет — int hlit = stbi__zreceive(a,5) + 257;
4096 Объявляет — int hdist = stbi__zreceive(a,5) + 1;
4097 Объявляет — int hclen = stbi__zreceive(a,4) + 4;
4098 Объявляет — int ntot = hlit + hdist;
4100 Вызывает memset(codelength_sizes, 0, sizeof(codelength_sizes))
4101 Цикл — for (i=0; i < hclen; ++i)
4102   Объявляет — int s = stbi__zreceive(a,3);
4103   Записывает в codelength_sizes[length_dezigzag[i]] значение (stbi_uc) s
4105 Если (!stbi__zbuild_huffman(&z_codelength, codelength_sizes, 19))
4105   Возвращает 0
4107 Записывает в n значение 0
4108 Цикл с условием — while (n < ntot)
4109   Объявляет — int c = stbi__zhuffman_decode(a, &z_codelength);
4110   Если (c < 0 || c >= 19)
4110     Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4111   Если (c < 16)
4112     Записывает в lencodes[n++] значение (stbi_uc) c
4113   Иначе
4114     Объявляет — stbi_uc fill = 0;
4115     Если (c == 16)
4116       Записывает в c значение stbi__zreceive(a,2)+3
4117       Если (n == 0)
4117         Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4118       Записывает в fill значение lencodes[n-1]
4119     Иначе
4119       Если (c == 17)
4120         Записывает в c значение stbi__zreceive(a,3)+3
4121       Иначе
4122         Вызывает STBI_ASSERT(c == 18)
4123         Записывает в c значение stbi__zreceive(a,7)+11
4125     Если (ntot - n < c)
4125       Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4126     Вызывает memset(lencodes+n, fill, c)
4127     Обновляет n операцией += с c
4130 Если (n != ntot)
4130   Возвращает stbi__err("bad codelengths","Corrupt PNG")
4131 Если (!stbi__zbuild_huffman(&a->z_length, lencodes, hlit))
4131   Возвращает 0
4132 Если (!stbi__zbuild_huffman(&a->z_distance, lencodes+hlit, hdist))
4132   Возвращает 0
4133 Возвращает 1
```

<a id="sym-1838329"></a>

## stbi__parse_uncompressed_block

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4136 · function

```
int stbi__parse_uncompressed_block(stbi__zbuf * a)
```

AST · строки 4136–4163

```
4138 Объявляет — stbi_uc header[4];
4139 Объявляет — int len,nlen,k;
4140 Если (a->num_bits & 7)
4141   Вызывает stbi__zreceive(a, a->num_bits & 7)
4143 Записывает в k значение 0
4144 Цикл с условием — while (a->num_bits > 0)
4145   Записывает в header[k++] значение (stbi_uc) (a->code_buffer & 255)
4146   Обновляет a->code_buffer операцией >>= с 8
4147   Обновляет a->num_bits операцией -= с 8
4149 Вызывает STBI_ASSERT(a->num_bits == 0)
4151 Цикл с условием — while (k < 4)
4152   Записывает в header[k++] значение stbi__zget8(a)
4153 Записывает в len значение header[1] * 256 + header[0]
4154 Записывает в nlen значение header[3] * 256 + header[2]
4155 Если (nlen != (len ^ 0xffff))
4155   Возвращает stbi__err("zlib corrupt","Corrupt PNG")
4156 Если (a->zbuffer + len > a->zbuffer_end)
4156   Возвращает stbi__err("read past buffer","Corrupt PNG")
4157 Если (a->zout + len > a->zout_end)
4158   Если (!stbi__zexpand(a, a->zout, len))
4158     Возвращает 0
4159 Вызывает memcpy(a->zout, a->zbuffer, len)
4160 Обновляет a->zbuffer операцией += с len
4161 Обновляет a->zout операцией += с len
4162 Возвращает 1
```

<a id="sym-1838330"></a>

## stbi__parse_zlib_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4165 · function

```
int stbi__parse_zlib_header(stbi__zbuf * a)
```

AST · строки 4165–4176

```
4167 Объявляет — int cmf = stbi__zget8(a);
4168 Объявляет — int cm = cmf & 15;
4170 Объявляет — int flg = stbi__zget8(a);
4171 Если ((cmf*256+flg) % 31 != 0)
4171   Возвращает stbi__err("bad zlib header","Corrupt PNG")
4172 Если (flg & 32)
4172   Возвращает stbi__err("no preset dict","Corrupt PNG")
4173 Если (cm != 8)
4173   Возвращает stbi__err("bad compression","Corrupt PNG")
4175 Возвращает 1
```

<a id="sym-1838331"></a>

## stbi__parse_zlib

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4207 · function

```
int stbi__parse_zlib(stbi__zbuf * a,int parse_header)
```

AST · строки 4207–4233

```
4209 Объявляет — int final, type;
4210 Если (parse_header)
4211   Если (!stbi__parse_zlib_header(a))
4211     Возвращает 0
4212 Записывает в a->num_bits значение 0
4213 Записывает в a->code_buffer значение 0
4214 Тело цикла — do
4215   Записывает в final значение stbi__zreceive(a,1)
4216   Записывает в type значение stbi__zreceive(a,2)
4217   Если (type == 0)
4218     Если (!stbi__parse_uncompressed_block(a))
4218       Возвращает 0
4219   Иначе
4219     Если (type == 3)
4220       Возвращает 0
4221     Иначе
4222       Если (type == 1)
4224         Если (!stbi__zbuild_huffman(&a->z_length , stbi__zdefault_length , 288))
4224           Возвращает 0
4225         Если (!stbi__zbuild_huffman(&a->z_distance, stbi__zdefault_distance, 32))
4225           Возвращает 0
4226       Иначе
4227         Если (!stbi__compute_huffman_codes(a))
4227           Возвращает 0
4229       Если (!stbi__parse_huffman_block(a))
4229         Возвращает 0
4214 Условие продолжения — (!final)
4232 Возвращает 1
```

<a id="sym-1838332"></a>

## stbi__do_zlib

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4235 · function

```
int stbi__do_zlib(stbi__zbuf * a,char * obuf,int olen,int exp,int parse_header)
```

AST · строки 4235–4243

```
4237 Записывает в a->zout_start значение obuf
4238 Записывает в a->zout значение obuf
4239 Записывает в a->zout_end значение obuf + olen
4240 Записывает в a->z_expandable значение exp
4242 Возвращает stbi__parse_zlib(a, parse_header)
```

<a id="sym-1838333"></a>

## stbi_zlib_decode_malloc_guesssize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4245 · function

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize(const char * buffer,int len,int initial_size,int * outlen)
```

AST · строки 4245–4259

```
4247 Объявляет — stbi__zbuf a;
4248 Объявляет — char *p = (char *) stbi__malloc(initial_size);
4249 Если (p == NULL)
4249   Возвращает NULL
4250 Записывает в a.zbuffer значение (stbi_uc *) buffer
4251 Записывает в a.zbuffer_end значение (stbi_uc *) buffer + len
4252 Если (stbi__do_zlib(&a, p, initial_size, 1, 1))
4253   Если (outlen)
4253     Записывает в *outlen значение (int) (a.zout - a.zout_start)
4254   Возвращает a.zout_start
4255 Иначе
4256   Вызывает STBI_FREE(a.zout_start)
4257   Возвращает NULL
```

<a id="sym-1838334"></a>

## stbi_zlib_decode_malloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4261 · function

```
STBIDEF char * stbi_zlib_decode_malloc(char const * buffer,int len,int * outlen)
```

Возвращает результат stbi_zlib_decode_malloc_guesssize с аргументами buffer, len, 16384, outlen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4261–4264

```
4263 Возвращает stbi_zlib_decode_malloc_guesssize(buffer, len, 16384, outlen)
```

<a id="sym-1838335"></a>

## stbi_zlib_decode_malloc_guesssize_headerflag

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4266 · function

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize_headerflag(const char * buffer,int len,int initial_size,int * outlen,int parse_header)
```

AST · строки 4266–4280

```
4268 Объявляет — stbi__zbuf a;
4269 Объявляет — char *p = (char *) stbi__malloc(initial_size);
4270 Если (p == NULL)
4270   Возвращает NULL
4271 Записывает в a.zbuffer значение (stbi_uc *) buffer
4272 Записывает в a.zbuffer_end значение (stbi_uc *) buffer + len
4273 Если (stbi__do_zlib(&a, p, initial_size, 1, parse_header))
4274   Если (outlen)
4274     Записывает в *outlen значение (int) (a.zout - a.zout_start)
4275   Возвращает a.zout_start
4276 Иначе
4277   Вызывает STBI_FREE(a.zout_start)
4278   Возвращает NULL
```

<a id="sym-1838336"></a>

## stbi_zlib_decode_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4282 · function

```
STBIDEF int stbi_zlib_decode_buffer(char * obuffer,int olen,char const * ibuffer,int ilen)
```

AST · строки 4282–4291

```
4284 Объявляет — stbi__zbuf a;
4285 Записывает в a.zbuffer значение (stbi_uc *) ibuffer
4286 Записывает в a.zbuffer_end значение (stbi_uc *) ibuffer + ilen
4287 Если (stbi__do_zlib(&a, obuffer, olen, 0, 1))
4288   Возвращает (int) (a.zout - a.zout_start)
4289 Иначе
4290   Возвращает -1
```

<a id="sym-1838337"></a>

## stbi_zlib_decode_noheader_malloc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4293 · function

```
STBIDEF char * stbi_zlib_decode_noheader_malloc(char const * buffer,int len,int * outlen)
```

AST · строки 4293–4307

```
4295 Объявляет — stbi__zbuf a;
4296 Объявляет — char *p = (char *) stbi__malloc(16384);
4297 Если (p == NULL)
4297   Возвращает NULL
4298 Записывает в a.zbuffer значение (stbi_uc *) buffer
4299 Записывает в a.zbuffer_end значение (stbi_uc *) buffer+len
4300 Если (stbi__do_zlib(&a, p, 16384, 1, 0))
4301   Если (outlen)
4301     Записывает в *outlen значение (int) (a.zout - a.zout_start)
4302   Возвращает a.zout_start
4303 Иначе
4304   Вызывает STBI_FREE(a.zout_start)
4305   Возвращает NULL
```

<a id="sym-1838338"></a>

## stbi_zlib_decode_noheader_buffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4309 · function

```
STBIDEF int stbi_zlib_decode_noheader_buffer(char * obuffer,int olen,const char * ibuffer,int ilen)
```

AST · строки 4309–4318

```
4311 Объявляет — stbi__zbuf a;
4312 Записывает в a.zbuffer значение (stbi_uc *) ibuffer
4313 Записывает в a.zbuffer_end значение (stbi_uc *) ibuffer + ilen
4314 Если (stbi__do_zlib(&a, obuffer, olen, 0, 0))
4315   Возвращает (int) (a.zout - a.zout_start)
4316 Иначе
4317   Возвращает -1
```

<a id="sym-1838339"></a>

## stbi__get_chunk_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4338 · function

```
stbi__pngchunk stbi__get_chunk_header(stbi__context * s)
```

AST · строки 4338–4344

```
4340 Объявляет — stbi__pngchunk c;
4341 Записывает в c.length значение stbi__get32be(s)
4342 Записывает в c.type значение stbi__get32be(s)
4343 Возвращает c
```

<a id="sym-1838340"></a>

## stbi__check_png_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4346 · function

```
int stbi__check_png_header(stbi__context * s)
```

AST · строки 4346–4353

```
4348 Объявляет — static const stbi_uc png_sig[8] = { 137,80,78,71,13,10,26,10 };
4349 Объявляет — int i;
4350 Цикл — for (i=0; i < 8; ++i)
4351   Если (stbi__get8(s) != png_sig[i])
4351     Возвращает stbi__err("bad png sig","Not a PNG")
4352 Возвращает 1
```

<a id="sym-1838341"></a>

## stbi__paeth

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4383 · function

```
int stbi__paeth(int a,int b,int c)
```

AST · строки 4383–4392

```
4385 Объявляет — int p = a + b - c;
4386 Объявляет — int pa = abs(p-a);
4387 Объявляет — int pb = abs(p-b);
4388 Объявляет — int pc = abs(p-c);
4389 Если (pa <= pb && pa <= pc)
4389   Возвращает a
4390 Если (pb <= pc)
4390   Возвращает b
4391 Возвращает c
```

<a id="sym-1838342"></a>

## stbi__create_png_image_raw

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4397 · function

```
int stbi__create_png_image_raw(stbi__png * a,stbi_uc * raw,stbi__uint32 raw_len,int out_n,stbi__uint32 x,stbi__uint32 y,int depth,int color)
```

AST с фрагментами · строки 4397–4607

```
4399 Объявляет — int bytes = (depth == 16? 2 : 1);
4400 Объявляет — stbi__context *s = a->s;
4401 Объявляет — stbi__uint32 i,j,stride = x*out_n*bytes;
4402 Объявляет — stbi__uint32 img_len, img_width_bytes;
4403 Объявляет — int k;
4404 Объявляет — int img_n = s->img_n;
4406 Объявляет — int output_bytes = out_n*bytes;
4407 Объявляет — int filter_bytes = img_n*bytes;
4408 Объявляет — int width = x;
4410 Вызывает STBI_ASSERT(out_n == s->img_n || out_n == s->img_n+1)
4411 Записывает в a->out значение (stbi_uc *) stbi__malloc_mad3(x, y, output_bytes, 0)
4412 Если (!a->out)
4412   Возвращает stbi__err("outofmem", "Out of memory")
4414 Если (!stbi__mad3sizes_valid(img_n, x, depth, 7))
4414   Возвращает stbi__err("too large", "Corrupt PNG")
4415 Записывает в img_width_bytes значение (((img_n * x * depth) + 7) >> 3)
4416 Записывает в img_len значение (img_width_bytes + 1) * y
4421 Если (raw_len < img_len)
4421   Возвращает stbi__err("not enough pixels","Corrupt PNG")
4423 Цикл — for (j=0; j < y; ++j)
4424   Объявляет — stbi_uc *cur = a->out + stride*j;
4425   Объявляет — stbi_uc *prior;
4426   Объявляет — int filter = *raw++;
4428   Если (filter > 4)
4429     Возвращает stbi__err("invalid filter","Corrupt PNG")
4431   Если (depth < 8)
4432     Вызывает STBI_ASSERT(img_width_bytes <= x)
4433     Обновляет cur операцией += с x*out_n - img_width_bytes
4434     Записывает в filter_bytes значение 1
4435     Записывает в width значение img_width_bytes
4437   Записывает в prior значение cur - stride
4440   Если (j == 0)
4440     Записывает в filter значение first_row_filter[filter]
4443   Цикл — for (k=0; k < filter_bytes; ++k)
4444     Выбор ветви — switch (filter)
4445       Ветка STBI__F_none
4445         Записывает в cur[k] значение raw[k]
4445         Выходит из ближайшего цикла или switch — break;
4446       Ветка STBI__F_sub
4446         Записывает в cur[k] значение raw[k]
4446         Выходит из ближайшего цикла или switch — break;
4447       Ветка STBI__F_up
4447         Записывает в cur[k] значение STBI__BYTECAST(raw[k] + prior[k])
4447         Выходит из ближайшего цикла или switch — break;
4448       Ветка STBI__F_avg
4448         Записывает в cur[k] значение STBI__BYTECAST(raw[k] + (prior[k]>>1))
4448         Выходит из ближайшего цикла или switch — break;
4449       Ветка STBI__F_paeth
4449         Записывает в cur[k] значение STBI__BYTECAST(raw[k] + stbi__paeth(0,prior[k],0))
4449         Выходит из ближайшего цикла или switch — break;
4450       Ветка STBI__F_avg_first
4450         Записывает в cur[k] значение raw[k]
4450         Выходит из ближайшего цикла или switch — break;
4451       Ветка STBI__F_paeth_first
4451         Записывает в cur[k] значение raw[k]
4451         Выходит из ближайшего цикла или switch — break;
4455   Если (depth == 8)
4456     Если (img_n != out_n)
4457       Записывает в cur[img_n] значение 255
4458     Обновляет raw операцией += с img_n
4459     Обновляет cur операцией += с out_n
4460     Обновляет prior операцией += с out_n
4461   Иначе
4461     Если (depth == 16)
4462       Если (img_n != out_n)
4463         Записывает в cur[filter_bytes] значение 255
4464         Записывает в cur[filter_bytes+1] значение 255
4466       Обновляет raw операцией += с filter_bytes
4467       Обновляет cur операцией += с output_bytes
4468       Обновляет prior операцией += с output_bytes
4469     Иначе
4470       Обновляет raw операцией += с 1
4471       Обновляет cur операцией += с 1
4472       Обновляет prior операцией += с 1
4476   Если (depth < 8 || img_n == out_n)
4477     Объявляет — int nk = (width - 1)*filter_bytes;
4478     Операция — #define STBI__CASE(f) \ case f: \ for (k=0; k < nk; ++k)
4481     Выбор ветви — switch (filter)
4483       Ветка STBI__F_none
4483         Вызывает memcpy(cur, raw, nk)
4483         Выходит из ближайшего цикла или switch — break;
4484         Объявляет — STBI__CASE(STBI__F_sub) { cur[k] = STBI__BYTECAST(raw[k] + cur[k-filter_bytes]);
4484     Выходит из ближайшего цикла или switch — break;
4485     Вложенное определение — STBI__CASE(STBI__F_up) { cur[k] = STBI__BYTECAST(raw[k] + prior[k]); }
4485     Выходит из ближайшего цикла или switch — break;
4486     Вложенное определение — STBI__CASE(STBI__F_avg) { cur[k] = STBI__BYTECAST(raw[k] + ((prior[k] + cur[k-filter_bytes])>>1)); }
4486     Выходит из ближайшего цикла или switch — break;
4487     Вложенное определение — STBI__CASE(STBI__F_paeth) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k-filter_bytes],prior[k],prior[k-filter_bytes])); }
4487     Выходит из ближайшего цикла или switch — break;
4488     Вложенное определение — STBI__CASE(STBI__F_avg_first) { cur[k] = STBI__BYTECAST(raw[k] + (cur[k-filter_bytes] >> 1)); }
4488     Выходит из ближайшего цикла или switch — break;
4489     Вложенное определение — STBI__CASE(STBI__F_paeth_first) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k-filter_bytes],0,0)); }
4489     Выходит из ближайшего цикла или switch — break;
4491   Операция — #undef STBI__CASE
4492   Обновляет raw операцией += с nk
4493 Операция — else { STBI_ASSERT(img_n+1 == out_n)
4495 Операция — #define STBI__CASE(f) \ case f: \ for (i=x-1; i >= 1; --i, cur[filter_bytes]=255,raw+=filter_bytes,cur+=output_bytes,prior+=output_bytes) \ for (k=0; k < filter_bytes; ++k)
4499 Выбор ветви — switch (filter)
4500   Вложенное определение — STBI__CASE(STBI__F_none) { cur[k] = raw[k]; }
4500   Выходит из ближайшего цикла или switch — break;
4501   Вложенное определение — STBI__CASE(STBI__F_sub) { cur[k] = STBI__BYTECAST(raw[k] + cur[k- output_bytes]); }
4501   Выходит из ближайшего цикла или switch — break;
4502   Вложенное определение — STBI__CASE(STBI__F_up) { cur[k] = STBI__BYTECAST(raw[k] + prior[k]); }
4502   Выходит из ближайшего цикла или switch — break;
4503   Вложенное определение — STBI__CASE(STBI__F_avg) { cur[k] = STBI__BYTECAST(raw[k] + ((prior[k] + cur[k- output_bytes])>>1)); }
4503   Выходит из ближайшего цикла или switch — break;
4504   Вложенное определение — STBI__CASE(STBI__F_paeth) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k- output_bytes],prior[k],prior[k- output_bytes])); }
4504   Выходит из ближайшего цикла или switch — break;
4505   Вложенное определение — STBI__CASE(STBI__F_avg_first) { cur[k] = STBI__BYTECAST(raw[k] + (cur[k- output_bytes] >> 1)); }
4505   Выходит из ближайшего цикла или switch — break;
4506   Вложенное определение — STBI__CASE(STBI__F_paeth_first) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k- output_bytes],0,0)); }
4506   Выходит из ближайшего цикла или switch — break;
4508 Операция — #undef STBI__CASE
4512 Если (depth == 16)
4513   Записывает в cur значение a->out + stride*j
4514   Цикл — for (i=0; i < x; ++i,cur+=output_bytes)
4515     Записывает в cur[filter_bytes+1] значение 255
```

<a id="sym-1838343"></a>

## stbi__create_png_image

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4609 · function

```
int stbi__create_png_image(stbi__png * a,stbi_uc * image_data,stbi__uint32 image_data_len,int out_n,int depth,int color,int interlaced)
```

AST · строки 4609–4651

```
4611 Объявляет — int bytes = (depth == 16 ? 2 : 1);
4612 Объявляет — int out_bytes = out_n * bytes;
4613 Объявляет — stbi_uc *final;
4614 Объявляет — int p;
4615 Если (!interlaced)
4616   Возвращает stbi__create_png_image_raw(a, image_data, image_data_len, out_n, a->s->img_x, a->s->img_y, depth, color)
4619 Записывает в final значение (stbi_uc *) stbi__malloc_mad3(a->s->img_x, a->s->img_y, out_bytes, 0)
4620 Цикл — for (p=0; p < 7; ++p)
4621   Объявляет — int xorig[] = { 0,4,0,2,0,1,0 };
4622   Объявляет — int yorig[] = { 0,0,4,0,2,0,1 };
4623   Объявляет — int xspc[] = { 8,8,4,4,2,2,1 };
4624   Объявляет — int yspc[] = { 8,8,8,4,4,2,2 };
4625   Объявляет — int i,j,x,y;
4627   Записывает в x значение (a->s->img_x - xorig[p] + xspc[p]-1) / xspc[p]
4628   Записывает в y значение (a->s->img_y - yorig[p] + yspc[p]-1) / yspc[p]
4629   Если (x && y)
4630     Объявляет — stbi__uint32 img_len = ((((a->s->img_n * x * depth) + 7) >> 3) + 1) * y;
4631     Если (!stbi__create_png_image_raw(a, image_data, image_data_len, out_n, x, y, depth, color))
4632       Вызывает STBI_FREE(final)
4633       Возвращает 0
4635     Цикл — for (j=0; j < y; ++j)
4636       Цикл — for (i=0; i < x; ++i)
4637         Объявляет — int out_y = j*yspc[p]+yorig[p];
4638         Объявляет — int out_x = i*xspc[p]+xorig[p];
4639         Вызывает memcpy(final + out_y*a->s->img_x*out_bytes + out_x*out_bytes, a->out + (j*x+i)*out_bytes, out_bytes)
4643     Вызывает STBI_FREE(a->out)
4644     Обновляет image_data операцией += с img_len
4645     Обновляет image_data_len операцией -= с img_len
4648 Записывает в a->out значение final
4650 Возвращает 1
```

<a id="sym-1838344"></a>

## stbi__compute_transparency

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4653 · function

```
int stbi__compute_transparency(stbi__png * z,stbi_uc tc[3],int out_n)
```

AST · строки 4653–4676

```
4655 Объявляет — stbi__context *s = z->s;
4656 Объявляет — stbi__uint32 i, pixel_count = s->img_x * s->img_y;
4657 Объявляет — stbi_uc *p = z->out;
4661 Вызывает STBI_ASSERT(out_n == 2 || out_n == 4)
4663 Если (out_n == 2)
4664   Цикл — for (i=0; i < pixel_count; ++i)
4665     Записывает в p[1] значение (p[0] == tc[0] ? 0 : 255)
4666     Обновляет p операцией += с 2
4668 Иначе
4669   Цикл — for (i=0; i < pixel_count; ++i)
4670     Если (p[0] == tc[0] && p[1] == tc[1] && p[2] == tc[2])
4671       Записывает в p[3] значение 0
4672     Обновляет p операцией += с 4
4675 Возвращает 1
```

<a id="sym-1838345"></a>

## stbi__compute_transparency16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4678 · function

```
int stbi__compute_transparency16(stbi__png * z,stbi__uint16 tc[3],int out_n)
```

AST · строки 4678–4701

```
4680 Объявляет — stbi__context *s = z->s;
4681 Объявляет — stbi__uint32 i, pixel_count = s->img_x * s->img_y;
4682 Объявляет — stbi__uint16 *p = (stbi__uint16*) z->out;
4686 Вызывает STBI_ASSERT(out_n == 2 || out_n == 4)
4688 Если (out_n == 2)
4689   Цикл — for (i = 0; i < pixel_count; ++i)
4690     Записывает в p[1] значение (p[0] == tc[0] ? 0 : 65535)
4691     Обновляет p операцией += с 2
4693 Иначе
4694   Цикл — for (i = 0; i < pixel_count; ++i)
4695     Если (p[0] == tc[0] && p[1] == tc[1] && p[2] == tc[2])
4696       Записывает в p[3] значение 0
4697     Обновляет p операцией += с 4
4700 Возвращает 1
```

<a id="sym-1838346"></a>

## stbi__expand_png_palette

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4703 · function

```
int stbi__expand_png_palette(stbi__png * a,stbi_uc * palette,int len,int pal_img_n)
```

AST · строки 4703–4738

```
4705 Объявляет — stbi__uint32 i, pixel_count = a->s->img_x * a->s->img_y;
4706 Объявляет — stbi_uc *p, *temp_out, *orig = a->out;
4708 Записывает в p значение (stbi_uc *) stbi__malloc_mad2(pixel_count, pal_img_n, 0)
4709 Если (p == NULL)
4709   Возвращает stbi__err("outofmem", "Out of memory")
4712 Записывает в temp_out значение p
4714 Если (pal_img_n == 3)
4715   Цикл — for (i=0; i < pixel_count; ++i)
4716     Объявляет — int n = orig[i]*4;
4717     Записывает в p[0] значение palette[n ]
4718     Записывает в p[1] значение palette[n+1]
4719     Записывает в p[2] значение palette[n+2]
4720     Обновляет p операцией += с 3
4722 Иначе
4723   Цикл — for (i=0; i < pixel_count; ++i)
4724     Объявляет — int n = orig[i]*4;
4725     Записывает в p[0] значение palette[n ]
4726     Записывает в p[1] значение palette[n+1]
4727     Записывает в p[2] значение palette[n+2]
4728     Записывает в p[3] значение palette[n+3]
4729     Обновляет p операцией += с 4
4732 Вызывает STBI_FREE(a->out)
4733 Записывает в a->out значение temp_out
4735 Вызывает STBI_NOTUSED(len)
4737 Возвращает 1
```

<a id="sym-1838347"></a>

## stbi_set_unpremultiply_on_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4743 · function

```
STBIDEF void stbi_set_unpremultiply_on_load(int flag_true_if_should_unpremultiply)
```

Выполняет присваивание stbi__unpremultiply_on_load из flag_true_if_should_unpremultiply. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4743–4746

```
4745 Записывает в stbi__unpremultiply_on_load значение flag_true_if_should_unpremultiply
```

<a id="sym-1838348"></a>

## stbi_convert_iphone_png_to_rgb

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4748 · function

```
STBIDEF void stbi_convert_iphone_png_to_rgb(int flag_true_if_should_convert)
```

Выполняет присваивание stbi__de_iphone_flag из flag_true_if_should_convert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4748–4751

```
4750 Записывает в stbi__de_iphone_flag значение flag_true_if_should_convert
```

<a id="sym-1838349"></a>

## stbi__de_iphone

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4753 · function

```
void stbi__de_iphone(stbi__png * z)
```

AST · строки 4753–4794

```
4755 Объявляет — stbi__context *s = z->s;
4756 Объявляет — stbi__uint32 i, pixel_count = s->img_x * s->img_y;
4757 Объявляет — stbi_uc *p = z->out;
4759 Если (s->img_out_n == 3)
4760   Цикл — for (i=0; i < pixel_count; ++i)
4761     Объявляет — stbi_uc t = p[0];
4762     Записывает в p[0] значение p[2]
4763     Записывает в p[2] значение t
4764     Обновляет p операцией += с 3
4766 Иначе
4767   Вызывает STBI_ASSERT(s->img_out_n == 4)
4768   Если (stbi__unpremultiply_on_load)
4770     Цикл — for (i=0; i < pixel_count; ++i)
4771       Объявляет — stbi_uc a = p[3];
4772       Объявляет — stbi_uc t = p[0];
4773       Если (a)
4774         Объявляет — stbi_uc half = a / 2;
4775         Записывает в p[0] значение (p[2] * 255 + half) / a
4776         Записывает в p[1] значение (p[1] * 255 + half) / a
4777         Записывает в p[2] значение ( t * 255 + half) / a
4778       Иначе
4779         Записывает в p[0] значение p[2]
4780         Записывает в p[2] значение t
4782       Обновляет p операцией += с 4
4784   Иначе
4786     Цикл — for (i=0; i < pixel_count; ++i)
4787       Объявляет — stbi_uc t = p[0];
4788       Записывает в p[0] значение p[2]
4789       Записывает в p[2] значение t
4790       Обновляет p операцией += с 4
```

<a id="sym-1838350"></a>

## stbi__parse_png_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4798 · function

```
int stbi__parse_png_file(stbi__png * z,int scan,int req_comp)
```

AST · строки 4798–4968

```
4800 Объявляет — stbi_uc palette[1024], pal_img_n=0;
4801 Объявляет — stbi_uc has_trans=0, tc[3]={0};
4802 Объявляет — stbi__uint16 tc16[3];
4803 Объявляет — stbi__uint32 ioff=0, idata_limit=0, i, pal_len=0;
4804 Объявляет — int first=1,k,interlace=0, color=0, is_iphone=0;
4805 Объявляет — stbi__context *s = z->s;
4807 Записывает в z->expanded значение NULL
4808 Записывает в z->idata значение NULL
4809 Записывает в z->out значение NULL
4811 Если (!stbi__check_png_header(s))
4811   Возвращает 0
4813 Если (scan == STBI__SCAN_type)
4813   Возвращает 1
4815 Цикл — for (;;)
4816   Объявляет — stbi__pngchunk c = stbi__get_chunk_header(s);
4817   Выбор ветви — switch (c.type)
4818     Ветка STBI__PNG_TYPE('C','g','B','I')
4819       Записывает в is_iphone значение 1
4820       Вызывает stbi__skip(s, c.length)
4821       Выходит из ближайшего цикла или switch — break;
4822     Ветка STBI__PNG_TYPE('I','H','D','R')
4823       Объявляет — int comp,filter;
4824       Если (!first)
4824         Возвращает stbi__err("multiple IHDR","Corrupt PNG")
4825       Записывает в first значение 0
4826       Если (c.length != 13)
4826         Возвращает stbi__err("bad IHDR len","Corrupt PNG")
4827       Записывает в s->img_x значение stbi__get32be(s)
4827       Если (s->img_x > (1 << 24))
4827         Возвращает stbi__err("too large","Very large image (corrupt?)")
4828       Записывает в s->img_y значение stbi__get32be(s)
4828       Если (s->img_y > (1 << 24))
4828         Возвращает stbi__err("too large","Very large image (corrupt?)")
4829       Записывает в z->depth значение stbi__get8(s)
4829       Если (z->depth != 1 && z->depth != 2 && z->depth != 4 && z->depth != 8 && z->depth != 16)
4829         Возвращает stbi__err("1/2/4/8/16-bit only","PNG not supported: 1/2/4/8/16-bit only")
4830       Записывает в color значение stbi__get8(s)
4830       Если (color > 6)
4830         Возвращает stbi__err("bad ctype","Corrupt PNG")
4831       Если (color == 3 && z->depth == 16)
4831         Возвращает stbi__err("bad ctype","Corrupt PNG")
4832       Если (color == 3)
4832         Записывает в pal_img_n значение 3
4832       Иначе
4832         Если (color & 1)
4832           Возвращает stbi__err("bad ctype","Corrupt PNG")
4833       Записывает в comp значение stbi__get8(s)
4833       Если (comp)
4833         Возвращает stbi__err("bad comp method","Corrupt PNG")
4834       Записывает в filter значение stbi__get8(s)
4834       Если (filter)
4834         Возвращает stbi__err("bad filter method","Corrupt PNG")
4835       Записывает в interlace значение stbi__get8(s)
4835       Если (interlace>1)
4835         Возвращает stbi__err("bad interlace method","Corrupt PNG")
4836       Если (!s->img_x || !s->img_y)
4836         Возвращает stbi__err("0-pixel image","Corrupt PNG")
4837       Если (!pal_img_n)
4838         Записывает в s->img_n значение (color & 2 ? 3 : 1) + (color & 4 ? 1 : 0)
4839         Если ((1 << 30) / s->img_x / s->img_n < s->img_y)
4839           Возвращает stbi__err("too large", "Image too large to decode")
4840         Если (scan == STBI__SCAN_header)
4840           Возвращает 1
4841       Иначе
4844         Записывает в s->img_n значение 1
4845         Если ((1 << 30) / s->img_x / 4 < s->img_y)
4845           Возвращает stbi__err("too large","Corrupt PNG")
4848       Выходит из ближайшего цикла или switch — break;
4851     Ветка STBI__PNG_TYPE('P','L','T','E')
4852       Если (first)
4852         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
4853       Если (c.length > 256*3)
4853         Возвращает stbi__err("invalid PLTE","Corrupt PNG")
4854       Записывает в pal_len значение c.length / 3
4855       Если (pal_len * 3 != c.length)
4855         Возвращает stbi__err("invalid PLTE","Corrupt PNG")
4856       Цикл — for (i=0; i < pal_len; ++i)
4857         Записывает в palette[i*4+0] значение stbi__get8(s)
4858         Записывает в palette[i*4+1] значение stbi__get8(s)
4859         Записывает в palette[i*4+2] значение stbi__get8(s)
4860         Записывает в palette[i*4+3] значение 255
4862       Выходит из ближайшего цикла или switch — break;
4865     Ветка STBI__PNG_TYPE('t','R','N','S')
4866       Если (first)
4866         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
4867       Если (z->idata)
4867         Возвращает stbi__err("tRNS after IDAT","Corrupt PNG")
4868       Если (pal_img_n)
4869         Если (scan == STBI__SCAN_header)
4869           Записывает в s->img_n значение 4
4869           Возвращает 1
4870         Если (pal_len == 0)
4870           Возвращает stbi__err("tRNS before PLTE","Corrupt PNG")
4871         Если (c.length > pal_len)
4871           Возвращает stbi__err("bad tRNS len","Corrupt PNG")
4872         Записывает в pal_img_n значение 4
4873         Цикл — for (i=0; i < c.length; ++i)
4874           Записывает в palette[i*4+3] значение stbi__get8(s)
4875       Иначе
4876         Если (!(s->img_n & 1))
4876           Возвращает stbi__err("tRNS with alpha","Corrupt PNG")
4877         Если (c.length != (stbi__uint32) s->img_n*2)
4877           Возвращает stbi__err("bad tRNS len","Corrupt PNG")
4878         Записывает в has_trans значение 1
4879         Если (z->depth == 16)
4880           Цикл — for (k = 0; k < s->img_n; ++k)
4880             Записывает в tc16[k] значение (stbi__uint16)stbi__get16be(s)
4881         Иначе
4882           Цикл — for (k = 0; k < s->img_n; ++k)
4882             Записывает в tc[k] значение (stbi_uc)(stbi__get16be(s) & 255) * stbi__depth_scale_table[z->depth]
4885       Выходит из ближайшего цикла или switch — break;
4888     Ветка STBI__PNG_TYPE('I','D','A','T')
4889       Если (first)
4889         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
4890       Если (pal_img_n && !pal_len)
4890         Возвращает stbi__err("no PLTE","Corrupt PNG")
4891       Если (scan == STBI__SCAN_header)
4891         Записывает в s->img_n значение pal_img_n
4891         Возвращает 1
4892       Если ((int)(ioff + c.length) < (int)ioff)
4892         Возвращает 0
4893       Если (ioff + c.length > idata_limit)
4894         Объявляет — stbi__uint32 idata_limit_old = idata_limit;
4895         Объявляет — stbi_uc *p;
4896         Если (idata_limit == 0)
4896           Записывает в idata_limit значение c.length > 4096 ? c.length : 4096
4897         Цикл с условием — while (ioff + c.length > idata_limit)
4898           Обновляет idata_limit операцией *= с 2
4899         Вызывает STBI_NOTUSED(idata_limit_old)
4900         Записывает в p значение (stbi_uc *) STBI_REALLOC_SIZED(z->idata, idata_limit_old, idata_limit)
4900         Если (p == NULL)
4900           Возвращает stbi__err("outofmem", "Out of memory")
4901         Записывает в z->idata значение p
4903       Если (!stbi__getn(s, z->idata+ioff,c.length))
4903         Возвращает stbi__err("outofdata","Corrupt PNG")
4904       Обновляет ioff операцией += с c.length
4905       Выходит из ближайшего цикла или switch — break;
4908     Ветка STBI__PNG_TYPE('I','E','N','D')
4909       Объявляет — stbi__uint32 raw_len, bpl;
4910       Если (first)
4910         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
4911       Если (scan != STBI__SCAN_load)
4911         Возвращает 1
4912       Если (z->idata == NULL)
4912         Возвращает stbi__err("no IDAT","Corrupt PNG")
4914       Записывает в bpl значение (s->img_x * z->depth + 7) / 8
4915       Записывает в raw_len значение bpl * s->img_y * s->img_n /* pixels */ + s->img_y
4916       Записывает в z->expanded значение (stbi_uc *) stbi_zlib_decode_malloc_guesssize_headerflag((char *) z->idata, ioff, raw_len, (int *) &raw_len, !is_iphone)
4917       Если (z->expanded == NULL)
4917         Возвращает 0
4918       Вызывает STBI_FREE(z->idata)
4918       Записывает в z->idata значение NULL
4919       Если ((req_comp == s->img_n+1 && req_comp != 3 && !pal_img_n) || has_trans)
4920         Записывает в s->img_out_n значение s->img_n+1
4921       Иначе
4922         Записывает в s->img_out_n значение s->img_n
4923       Если (!stbi__create_png_image(z, z->expanded, raw_len, s->img_out_n, z->depth, color, interlace))
4923         Возвращает 0
4924       Если (has_trans)
4925         Если (z->depth == 16)
4926           Если (!stbi__compute_transparency16(z, tc16, s->img_out_n))
4926             Возвращает 0
4927         Иначе
4928           Если (!stbi__compute_transparency(z, tc, s->img_out_n))
4928             Возвращает 0
4931       Если (is_iphone && stbi__de_iphone_flag && s->img_out_n > 2)
4932         Вызывает stbi__de_iphone(z)
4933       Если (pal_img_n)
4935         Записывает в s->img_n значение pal_img_n
4936         Записывает в s->img_out_n значение pal_img_n
4937         Если (req_comp >= 3)
4937           Записывает в s->img_out_n значение req_comp
4938         Если (!stbi__expand_png_palette(z, palette, pal_len, s->img_out_n))
4939           Возвращает 0
4940       Иначе
4940         Если (has_trans)
4942           Операция — ++s->img_n
4944       Вызывает STBI_FREE(z->expanded)
4944       Записывает в z->expanded значение NULL
4945       Возвращает 1
4948     Ветка default
4950       Если (first)
4950         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
4951       Если ((c.type & (1 << 29)) == 0)
4952         Ветка препроцессора — #ifndef STBI_NO_FAILURE_STRINGS
4954           Объявляет — static char invalid_chunk[] = "XXXX PNG chunk not known";
4955           Записывает в invalid_chunk[0] значение STBI__BYTECAST(c.type >> 24)
4956           Записывает в invalid_chunk[1] значение STBI__BYTECAST(c.type >> 16)
4957           Записывает в invalid_chunk[2] значение STBI__BYTECAST(c.type >> 8)
4958           Записывает в invalid_chunk[3] значение STBI__BYTECAST(c.type >> 0)
4960         Возвращает stbi__err(invalid_chunk, "PNG not supported: unknown PNG chunk type")
4962       Вызывает stbi__skip(s, c.length)
4963       Выходит из ближайшего цикла или switch — break;
4966   Вызывает stbi__get32be(s)
```

<a id="sym-1838351"></a>

## stbi__do_png

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 4970 · function

```
void * stbi__do_png(stbi__png * p,int * x,int * y,int * n,int req_comp,stbi__result_info * ri)
```

AST · строки 4970–4998

```
4972 Объявляет — void *result=NULL;
4973 Если (req_comp < 0 || req_comp > 4)
4973   Возвращает stbi__errpuc("bad req_comp", "Internal error")
4974 Если (stbi__parse_png_file(p, STBI__SCAN_load, req_comp))
4975   Если (p->depth < 8)
4976     Записывает в ri->bits_per_channel значение 8
4977   Иначе
4978     Записывает в ri->bits_per_channel значение p->depth
4979   Записывает в result значение p->out
4980   Записывает в p->out значение NULL
4981   Если (req_comp && req_comp != p->s->img_out_n)
4982     Если (ri->bits_per_channel == 8)
4983       Записывает в result значение stbi__convert_format((unsigned char *) result, p->s->img_out_n, req_comp, p->s->img_x, p->s->img_y)
4984     Иначе
4985       Записывает в result значение stbi__convert_format16((stbi__uint16 *) result, p->s->img_out_n, req_comp, p->s->img_x, p->s->img_y)
4986     Записывает в p->s->img_out_n значение req_comp
4987     Если (result == NULL)
4987       Возвращает result
4989   Записывает в *x значение p->s->img_x
4990   Записывает в *y значение p->s->img_y
4991   Если (n)
4991     Записывает в *n значение p->s->img_n
4993 Вызывает STBI_FREE(p->out)
4993 Записывает в p->out значение NULL
4994 Вызывает STBI_FREE(p->expanded)
4994 Записывает в p->expanded значение NULL
4995 Вызывает STBI_FREE(p->idata)
4995 Записывает в p->idata значение NULL
4997 Возвращает result
```

<a id="sym-1838352"></a>

## stbi__png_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5000 · function

```
void * stbi__png_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 5000–5005

```
5002 Объявляет — stbi__png p;
5003 Записывает в p.s значение s
5004 Возвращает stbi__do_png(&p, x,y,comp,req_comp, ri)
```

<a id="sym-1838353"></a>

## stbi__png_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5007 · function

```
int stbi__png_test(stbi__context * s)
```

AST · строки 5007–5013

```
5009 Объявляет — int r;
5010 Записывает в r значение stbi__check_png_header(s)
5011 Вызывает stbi__rewind(s)
5012 Возвращает r
```

<a id="sym-1838354"></a>

## stbi__png_info_raw

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5015 · function

```
int stbi__png_info_raw(stbi__png * p,int * x,int * y,int * comp)
```

AST · строки 5015–5025

```
5017 Если (!stbi__parse_png_file(p, STBI__SCAN_header, 0))
5018   Вызывает stbi__rewind( p->s )
5019   Возвращает 0
5021 Если (x)
5021   Записывает в *x значение p->s->img_x
5022 Если (y)
5022   Записывает в *y значение p->s->img_y
5023 Если (comp)
5023   Записывает в *comp значение p->s->img_n
5024 Возвращает 1
```

<a id="sym-1838355"></a>

## stbi__png_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5027 · function

```
int stbi__png_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 5027–5032

```
5029 Объявляет — stbi__png p;
5030 Записывает в p.s значение s
5031 Возвращает stbi__png_info_raw(&p, x, y, comp)
```

<a id="sym-1838356"></a>

## stbi__png_is16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5034 · function

```
int stbi__png_is16(stbi__context * s)
```

AST · строки 5034–5045

```
5036 Объявляет — stbi__png p;
5037 Записывает в p.s значение s
5038 Если (!stbi__png_info_raw(&p, NULL, NULL, NULL))
5039   Возвращает 0
5040 Если (p.depth != 16)
5041   Вызывает stbi__rewind(p.s)
5042   Возвращает 0
5044 Возвращает 1
```

<a id="sym-1838357"></a>

## stbi__bmp_test_raw

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5051 · function

```
int stbi__bmp_test_raw(stbi__context * s)
```

AST · строки 5051–5064

```
5053 Объявляет — int r;
5054 Объявляет — int sz;
5055 Если (stbi__get8(s) != 'B')
5055   Возвращает 0
5056 Если (stbi__get8(s) != 'M')
5056   Возвращает 0
5057 Вызывает stbi__get32le(s)
5058 Вызывает stbi__get16le(s)
5059 Вызывает stbi__get16le(s)
5060 Вызывает stbi__get32le(s)
5061 Записывает в sz значение stbi__get32le(s)
5062 Записывает в r значение (sz == 12 || sz == 40 || sz == 56 || sz == 108 || sz == 124)
5063 Возвращает r
```

<a id="sym-1838358"></a>

## stbi__bmp_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5066 · function

```
int stbi__bmp_test(stbi__context * s)
```

AST · строки 5066–5071

```
5068 Объявляет — int r = stbi__bmp_test_raw(s);
5069 Вызывает stbi__rewind(s)
5070 Возвращает r
```

<a id="sym-1838359"></a>

## stbi__high_bit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5075 · function

```
int stbi__high_bit(unsigned int z)
```

AST · строки 5075–5085

```
5077 Объявляет — int n=0;
5078 Если (z == 0)
5078   Возвращает -1
5079 Если (z >= 0x10000)
5079   Обновляет n операцией += с 16
5079   Обновляет z операцией >>= с 16
5080 Если (z >= 0x00100)
5080   Обновляет n операцией += с 8
5080   Обновляет z операцией >>= с 8
5081 Если (z >= 0x00010)
5081   Обновляет n операцией += с 4
5081   Обновляет z операцией >>= с 4
5082 Если (z >= 0x00004)
5082   Обновляет n операцией += с 2
5082   Обновляет z операцией >>= с 2
5083 Если (z >= 0x00002)
5083   Обновляет n операцией += с 1
5084 Возвращает n
```

<a id="sym-1838360"></a>

## stbi__bitcount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5087 · function

```
int stbi__bitcount(unsigned int a)
```

AST · строки 5087–5095

```
5089 Записывает в a значение (a & 0x55555555) + ((a >> 1) & 0x55555555)
5090 Записывает в a значение (a & 0x33333333) + ((a >> 2) & 0x33333333)
5091 Записывает в a значение (a + (a >> 4)) & 0x0f0f0f0f
5092 Записывает в a значение (a + (a >> 8))
5093 Записывает в a значение (a + (a >> 16))
5094 Возвращает a & 0xff
```

<a id="sym-1838361"></a>

## stbi__shiftsigned

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5100 · function

```
int stbi__shiftsigned(unsigned int v,int shift,int bits)
```

AST · строки 5100–5118

```
5102 Объявляет — static unsigned int mul_table[9] = { 0, 0xff/*0b11111111*/, 0x55/*0b01010101*/, 0x49/*0b01001001*/, 0x11/*0b00010001*/, 0x21/*0b00100001*/, 0x41/*0b01000001*/, 0x81/*0b10000001*/, 0x01/*0b00000001*/, };
5107 Объявляет — static unsigned int shift_table[9] = { 0, 0,0,1,0,2,4,6,0, };
5110 Если (shift < 0)
5111   Обновляет v операцией <<= с -shift
5112 Иначе
5113   Обновляет v операцией >>= с shift
5114 Вызывает STBI_ASSERT(v >= 0 && v < 256)
5115 Обновляет v операцией >>= с (8-bits)
5116 Вызывает STBI_ASSERT(bits >= 0 && bits <= 8)
5117 Возвращает (int) ((unsigned) v * mul_table[bits]) >> shift_table[bits]
```

<a id="sym-1838362"></a>

## stbi__bmp_parse_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5126 · function

```
void * stbi__bmp_parse_header(stbi__context * s,stbi__bmp_data * info)
```

AST · строки 5126–5207

```
5128 Объявляет — int hsz;
5129 Если (stbi__get8(s) != 'B' || stbi__get8(s) != 'M')
5129   Возвращает stbi__errpuc("not BMP", "Corrupt BMP")
5130 Вызывает stbi__get32le(s)
5131 Вызывает stbi__get16le(s)
5132 Вызывает stbi__get16le(s)
5133 Записывает в info->offset значение stbi__get32le(s)
5134 Записывает в info->hsz значение hsz = stbi__get32le(s)
5135 Записывает в info->mr значение info->mg = info->mb = info->ma = 0
5137 Если (hsz != 12 && hsz != 40 && hsz != 56 && hsz != 108 && hsz != 124)
5137   Возвращает stbi__errpuc("unknown BMP", "BMP type not supported: unknown")
5138 Если (hsz == 12)
5139   Записывает в s->img_x значение stbi__get16le(s)
5140   Записывает в s->img_y значение stbi__get16le(s)
5141 Иначе
5142   Записывает в s->img_x значение stbi__get32le(s)
5143   Записывает в s->img_y значение stbi__get32le(s)
5145 Если (stbi__get16le(s) != 1)
5145   Возвращает stbi__errpuc("bad BMP", "bad BMP")
5146 Записывает в info->bpp значение stbi__get16le(s)
5147 Если (hsz != 12)
5148   Объявляет — int compress = stbi__get32le(s);
5149   Если (compress == 1 || compress == 2)
5149     Возвращает stbi__errpuc("BMP RLE", "BMP type not supported: RLE")
5150   Вызывает stbi__get32le(s)
5151   Вызывает stbi__get32le(s)
5152   Вызывает stbi__get32le(s)
5153   Вызывает stbi__get32le(s)
5154   Вызывает stbi__get32le(s)
5155   Если (hsz == 40 || hsz == 56)
5156     Если (hsz == 56)
5157       Вызывает stbi__get32le(s)
5158       Вызывает stbi__get32le(s)
5159       Вызывает stbi__get32le(s)
5160       Вызывает stbi__get32le(s)
5162     Если (info->bpp == 16 || info->bpp == 32)
5163       Если (compress == 0)
5164         Если (info->bpp == 32)
5165           Записывает в info->mr значение 0xffu << 16
5166           Записывает в info->mg значение 0xffu << 8
5167           Записывает в info->mb значение 0xffu << 0
5168           Записывает в info->ma значение 0xffu << 24
5169           Записывает в info->all_a значение 0
5170         Иначе
5171           Записывает в info->mr значение 31u << 10
5172           Записывает в info->mg значение 31u << 5
5173           Записывает в info->mb значение 31u << 0
5175       Иначе
5175         Если (compress == 3)
5176           Записывает в info->mr значение stbi__get32le(s)
5177           Записывает в info->mg значение stbi__get32le(s)
5178           Записывает в info->mb значение stbi__get32le(s)
5180           Если (info->mr == info->mg && info->mg == info->mb)
5182             Возвращает stbi__errpuc("bad BMP", "bad BMP")
5184         Иначе
5185           Возвращает stbi__errpuc("bad BMP", "bad BMP")
5187   Иначе
5188     Объявляет — int i;
5189     Если (hsz != 108 && hsz != 124)
5190       Возвращает stbi__errpuc("bad BMP", "bad BMP")
5191     Записывает в info->mr значение stbi__get32le(s)
5192     Записывает в info->mg значение stbi__get32le(s)
5193     Записывает в info->mb значение stbi__get32le(s)
5194     Записывает в info->ma значение stbi__get32le(s)
5195     Вызывает stbi__get32le(s)
5196     Цикл — for (i=0; i < 12; ++i)
5197       Вызывает stbi__get32le(s)
5198     Если (hsz == 124)
5199       Вызывает stbi__get32le(s)
5200       Вызывает stbi__get32le(s)
5201       Вызывает stbi__get32le(s)
5202       Вызывает stbi__get32le(s)
5206 Возвращает (void *) 1
```

<a id="sym-1838363"></a>

## stbi__bmp_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5210 · function

```
void * stbi__bmp_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 5210–5388

```
5212 Объявляет — stbi_uc *out;
5213 Объявляет — unsigned int mr=0,mg=0,mb=0,ma=0, all_a;
5214 Объявляет — stbi_uc pal[256][4];
5215 Объявляет — int psize=0,i,j,width;
5216 Объявляет — int flip_vertically, pad, target;
5217 Объявляет — stbi__bmp_data info;
5218 Вызывает STBI_NOTUSED(ri)
5220 Записывает в info.all_a значение 255
5221 Если (stbi__bmp_parse_header(s, &info) == NULL)
5222   Возвращает NULL
5224 Записывает в flip_vertically значение ((int) s->img_y) > 0
5225 Записывает в s->img_y значение abs((int) s->img_y)
5227 Записывает в mr значение info.mr
5228 Записывает в mg значение info.mg
5229 Записывает в mb значение info.mb
5230 Записывает в ma значение info.ma
5231 Записывает в all_a значение info.all_a
5233 Если (info.hsz == 12)
5234   Если (info.bpp < 24)
5235     Записывает в psize значение (info.offset - 14 - 24) / 3
5236 Иначе
5237   Если (info.bpp < 16)
5238     Записывает в psize значение (info.offset - 14 - info.hsz) >> 2
5241 Если (info.bpp == 24 && ma == 0xff000000)
5242   Записывает в s->img_n значение 3
5243 Иначе
5244   Записывает в s->img_n значение ma ? 4 : 3
5245 Если (req_comp && req_comp >= 3)
5246   Записывает в target значение req_comp
5247 Иначе
5248   Записывает в target значение s->img_n
5251 Если (!stbi__mad3sizes_valid(target, s->img_x, s->img_y, 0))
5252   Возвращает stbi__errpuc("too large", "Corrupt BMP")
5254 Записывает в out значение (stbi_uc *) stbi__malloc_mad3(target, s->img_x, s->img_y, 0)
5255 Если (!out)
5255   Возвращает stbi__errpuc("outofmem", "Out of memory")
5256 Если (info.bpp < 16)
5257   Объявляет — int z=0;
5258   Если (psize == 0 || psize > 256)
5258     Вызывает STBI_FREE(out)
5258     Возвращает stbi__errpuc("invalid", "Corrupt BMP")
5259   Цикл — for (i=0; i < psize; ++i)
5260     Записывает в pal[i][2] значение stbi__get8(s)
5261     Записывает в pal[i][1] значение stbi__get8(s)
5262     Записывает в pal[i][0] значение stbi__get8(s)
5263     Если (info.hsz != 12)
5263       Вызывает stbi__get8(s)
5264     Записывает в pal[i][3] значение 255
5266   Вызывает stbi__skip(s, info.offset - 14 - info.hsz - psize * (info.hsz == 12 ? 3 : 4))
5267   Если (info.bpp == 1)
5267     Записывает в width значение (s->img_x + 7) >> 3
5268   Иначе
5268     Если (info.bpp == 4)
5268       Записывает в width значение (s->img_x + 1) >> 1
5269     Иначе
5269       Если (info.bpp == 8)
5269         Записывает в width значение s->img_x
5270       Иначе
5270         Вызывает STBI_FREE(out)
5270         Возвращает stbi__errpuc("bad bpp", "Corrupt BMP")
5271   Записывает в pad значение (-width)&3
5272   Если (info.bpp == 1)
5273     Цикл — for (j=0; j < (int) s->img_y; ++j)
5274       Объявляет — int bit_offset = 7, v = stbi__get8(s);
5275       Цикл — for (i=0; i < (int) s->img_x; ++i)
5276         Объявляет — int color = (v>>bit_offset)&0x1;
5277         Записывает в out[z++] значение pal[color][0]
5278         Записывает в out[z++] значение pal[color][1]
5279         Записывает в out[z++] значение pal[color][2]
5280         Если (target == 4)
5280           Записывает в out[z++] значение 255
5281         Если (i+1 == (int) s->img_x)
5281           Выходит из ближайшего цикла или switch — break;
5282         Если ((--bit_offset) < 0)
5283           Записывает в bit_offset значение 7
5284           Записывает в v значение stbi__get8(s)
5287       Вызывает stbi__skip(s, pad)
5289   Иначе
5290     Цикл — for (j=0; j < (int) s->img_y; ++j)
5291       Цикл — for (i=0; i < (int) s->img_x; i += 2)
5292         Объявляет — int v=stbi__get8(s),v2=0;
5293         Если (info.bpp == 4)
5294           Записывает в v2 значение v & 15
5295           Обновляет v операцией >>= с 4
5297         Записывает в out[z++] значение pal[v][0]
5298         Записывает в out[z++] значение pal[v][1]
5299         Записывает в out[z++] значение pal[v][2]
5300         Если (target == 4)
5300           Записывает в out[z++] значение 255
5301         Если (i+1 == (int) s->img_x)
5301           Выходит из ближайшего цикла или switch — break;
5302         Записывает в v значение (info.bpp == 8) ? stbi__get8(s) : v2
5303         Записывает в out[z++] значение pal[v][0]
5304         Записывает в out[z++] значение pal[v][1]
5305         Записывает в out[z++] значение pal[v][2]
5306         Если (target == 4)
5306           Записывает в out[z++] значение 255
5308       Вызывает stbi__skip(s, pad)
5311 Иначе
5312   Объявляет — int rshift=0,gshift=0,bshift=0,ashift=0,rcount=0,gcount=0,bcount=0,acount=0;
5313   Объявляет — int z = 0;
5314   Объявляет — int easy=0;
5315   Вызывает stbi__skip(s, info.offset - 14 - info.hsz)
5316   Если (info.bpp == 24)
5316     Записывает в width значение 3 * s->img_x
5317   Иначе
5317     Если (info.bpp == 16)
5317       Записывает в width значение 2*s->img_x
5318     Иначе
5318       Записывает в width значение 0
5319   Записывает в pad значение (-width) & 3
5320   Если (info.bpp == 24)
5321     Записывает в easy значение 1
5322   Иначе
5322     Если (info.bpp == 32)
5323       Если (mb == 0xff && mg == 0xff00 && mr == 0x00ff0000 && ma == 0xff000000)
5324         Записывает в easy значение 2
5326   Если (!easy)
5327     Если (!mr || !mg || !mb)
5327       Вызывает STBI_FREE(out)
5327       Возвращает stbi__errpuc("bad masks", "Corrupt BMP")
5329     Записывает в rshift значение stbi__high_bit(mr)-7
5329     Записывает в rcount значение stbi__bitcount(mr)
5330     Записывает в gshift значение stbi__high_bit(mg)-7
5330     Записывает в gcount значение stbi__bitcount(mg)
5331     Записывает в bshift значение stbi__high_bit(mb)-7
5331     Записывает в bcount значение stbi__bitcount(mb)
5332     Записывает в ashift значение stbi__high_bit(ma)-7
5332     Записывает в acount значение stbi__bitcount(ma)
5334   Цикл — for (j=0; j < (int) s->img_y; ++j)
5335     Если (easy)
5336       Цикл — for (i=0; i < (int) s->img_x; ++i)
5337         Объявляет — unsigned char a;
5338         Записывает в out[z+2] значение stbi__get8(s)
5339         Записывает в out[z+1] значение stbi__get8(s)
5340         Записывает в out[z+0] значение stbi__get8(s)
5341         Обновляет z операцией += с 3
5342         Записывает в a значение (easy == 2 ? stbi__get8(s) : 255)
5343         Обновляет all_a операцией |= с a
5344         Если (target == 4)
5344           Записывает в out[z++] значение a
5346     Иначе
5347       Объявляет — int bpp = info.bpp;
5348       Цикл — for (i=0; i < (int) s->img_x; ++i)
5349         Объявляет — stbi__uint32 v = (bpp == 16 ? (stbi__uint32) stbi__get16le(s) : stbi__get32le(s));
5350         Объявляет — unsigned int a;
5351         Записывает в out[z++] значение STBI__BYTECAST(stbi__shiftsigned(v & mr, rshift, rcount))
5352         Записывает в out[z++] значение STBI__BYTECAST(stbi__shiftsigned(v & mg, gshift, gcount))
5353         Записывает в out[z++] значение STBI__BYTECAST(stbi__shiftsigned(v & mb, bshift, bcount))
5354         Записывает в a значение (ma ? stbi__shiftsigned(v & ma, ashift, acount) : 255)
5355         Обновляет all_a операцией |= с a
5356         Если (target == 4)
5356           Записывает в out[z++] значение STBI__BYTECAST(a)
5359     Вызывает stbi__skip(s, pad)
5364 Если (target == 4 && all_a == 0)
5365   Цикл — for (i=4*s->img_x*s->img_y-1; i >= 0; i -= 4)
5366     Записывает в out[i] значение 255
5368 Если (flip_vertically)
5369   Объявляет — stbi_uc t;
5370   Цикл — for (j=0; j < (int) s->img_y>>1; ++j)
5371     Объявляет — stbi_uc *p1 = out + j *s->img_x*target;
5372     Объявляет — stbi_uc *p2 = out + (s->img_y-1-j)*s->img_x*target;
5373     Цикл — for (i=0; i < (int) s->img_x*target; ++i)
5374       Записывает в t значение p1[i]
5374       Записывает в p1[i] значение p2[i]
5374       Записывает в p2[i] значение t
5379 Если (req_comp && req_comp != target)
5380   Записывает в out значение stbi__convert_format(out, target, req_comp, s->img_x, s->img_y)
5381   Если (out == NULL)
5381     Возвращает out
5384 Записывает в *x значение s->img_x
5385 Записывает в *y значение s->img_y
5386 Если (comp)
5386   Записывает в *comp значение s->img_n
5387 Возвращает out
```

<a id="sym-1838364"></a>

## stbi__tga_get_comp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5395 · function

```
int stbi__tga_get_comp(int bits_per_pixel,int is_grey,int * is_rgb16)
```

AST · строки 5395–5409

```
5398 Если (is_rgb16)
5398   Записывает в *is_rgb16 значение 0
5399 Выбор ветви — switch(bits_per_pixel)
5400   Ветка 8
5400     Возвращает STBI_grey
5401   Ветка 16
5401     Если (is_grey)
5401       Возвращает STBI_grey_alpha
5403   Ветка 15
5403     Если (is_rgb16)
5403       Записывает в *is_rgb16 значение 1
5404     Возвращает STBI_rgb
5405   Ветка 24
5406   Ветка 32
5406     Возвращает bits_per_pixel/8
5407   Ветка default
5407     Возвращает 0
```

<a id="sym-1838365"></a>

## stbi__tga_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5411 · function

```
int stbi__tga_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 5411–5474

```
5413 Объявляет — int tga_w, tga_h, tga_comp, tga_image_type, tga_bits_per_pixel, tga_colormap_bpp;
5414 Объявляет — int sz, tga_colormap_type;
5415 Вызывает stbi__get8(s)
5416 Записывает в tga_colormap_type значение stbi__get8(s)
5417 Если ( tga_colormap_type > 1 )
5418   Вызывает stbi__rewind(s)
5419   Возвращает 0
5421 Записывает в tga_image_type значение stbi__get8(s)
5422 Если ( tga_colormap_type == 1 )
5423   Если (tga_image_type != 1 && tga_image_type != 9)
5424     Вызывает stbi__rewind(s)
5425     Возвращает 0
5427   Вызывает stbi__skip(s,4)
5428   Записывает в sz значение stbi__get8(s)
5429   Если ( (sz != 8) && (sz != 15) && (sz != 16) && (sz != 24) && (sz != 32) )
5430     Вызывает stbi__rewind(s)
5431     Возвращает 0
5433   Вызывает stbi__skip(s,4)
5434   Записывает в tga_colormap_bpp значение sz
5435 Иначе
5436   Если ( (tga_image_type != 2) && (tga_image_type != 3) && (tga_image_type != 10) && (tga_image_type != 11) )
5437     Вызывает stbi__rewind(s)
5438     Возвращает 0
5440   Вызывает stbi__skip(s,9)
5441   Записывает в tga_colormap_bpp значение 0
5443 Записывает в tga_w значение stbi__get16le(s)
5444 Если ( tga_w < 1 )
5445   Вызывает stbi__rewind(s)
5446   Возвращает 0
5448 Записывает в tga_h значение stbi__get16le(s)
5449 Если ( tga_h < 1 )
5450   Вызывает stbi__rewind(s)
5451   Возвращает 0
5453 Записывает в tga_bits_per_pixel значение stbi__get8(s)
5454 Вызывает stbi__get8(s)
5455 Если (tga_colormap_bpp != 0)
5456   Если ((tga_bits_per_pixel != 8) && (tga_bits_per_pixel != 16))
5459     Вызывает stbi__rewind(s)
5460     Возвращает 0
5462   Записывает в tga_comp значение stbi__tga_get_comp(tga_colormap_bpp, 0, NULL)
5463 Иначе
5464   Записывает в tga_comp значение stbi__tga_get_comp(tga_bits_per_pixel, (tga_image_type == 3) || (tga_image_type == 11), NULL)
5466 Если (!tga_comp)
5467   Вызывает stbi__rewind(s)
5468   Возвращает 0
5470 Если (x)
5470   Записывает в *x значение tga_w
5471 Если (y)
5471   Записывает в *y значение tga_h
5472 Если (comp)
5472   Записывает в *comp значение tga_comp
5473 Возвращает 1
```

<a id="sym-1838366"></a>

## stbi__tga_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5476 · function

```
int stbi__tga_test(stbi__context * s)
```

AST · строки 5476–5505

```
5478 Объявляет — int res = 0;
5479 Объявляет — int sz, tga_color_type;
5480 Вызывает stbi__get8(s)
5481 Записывает в tga_color_type значение stbi__get8(s)
5482 Если ( tga_color_type > 1 )
5482   Переходит к метке — goto errorEnd;
5483 Записывает в sz значение stbi__get8(s)
5484 Если ( tga_color_type == 1 )
5485   Если (sz != 1 && sz != 9)
5485     Переходит к метке — goto errorEnd;
5486   Вызывает stbi__skip(s,4)
5487   Записывает в sz значение stbi__get8(s)
5488   Если ( (sz != 8) && (sz != 15) && (sz != 16) && (sz != 24) && (sz != 32) )
5488     Переходит к метке — goto errorEnd;
5489   Вызывает stbi__skip(s,4)
5490 Иначе
5491   Если ( (sz != 2) && (sz != 3) && (sz != 10) && (sz != 11) )
5491     Переходит к метке — goto errorEnd;
5492   Вызывает stbi__skip(s,9)
5494 Если ( stbi__get16le(s) < 1 )
5494   Переходит к метке — goto errorEnd;
5495 Если ( stbi__get16le(s) < 1 )
5495   Переходит к метке — goto errorEnd;
5496 Записывает в sz значение stbi__get8(s)
5497 Если ( (tga_color_type == 1) && (sz != 8) && (sz != 16) )
5497   Переходит к метке — goto errorEnd;
5498 Если ( (sz != 8) && (sz != 15) && (sz != 16) && (sz != 24) && (sz != 32) )
5498   Переходит к метке — goto errorEnd;
5500 Записывает в res значение 1
5502 Операция — errorEnd: stbi__rewind(s);
5504 Возвращает res
```

<a id="sym-1838367"></a>

## stbi__tga_read_rgb16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5508 · function

```
void stbi__tga_read_rgb16(stbi__context * s,stbi_uc * out)
```

AST · строки 5508–5525

```
5510 Объявляет — stbi__uint16 px = (stbi__uint16)stbi__get16le(s);
5511 Объявляет — stbi__uint16 fiveBitMask = 31;
5513 Объявляет — int r = (px >> 10) & fiveBitMask;
5514 Объявляет — int g = (px >> 5) & fiveBitMask;
5515 Объявляет — int b = px & fiveBitMask;
5517 Записывает в out[0] значение (stbi_uc)((r * 255)/31)
5518 Записывает в out[1] значение (stbi_uc)((g * 255)/31)
5519 Записывает в out[2] значение (stbi_uc)((b * 255)/31)
```

<a id="sym-1838368"></a>

## stbi__tga_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5527 · function

```
void * stbi__tga_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 5527–5722

```
5530 Объявляет — int tga_offset = stbi__get8(s);
5531 Объявляет — int tga_indexed = stbi__get8(s);
5532 Объявляет — int tga_image_type = stbi__get8(s);
5533 Объявляет — int tga_is_RLE = 0;
5534 Объявляет — int tga_palette_start = stbi__get16le(s);
5535 Объявляет — int tga_palette_len = stbi__get16le(s);
5536 Объявляет — int tga_palette_bits = stbi__get8(s);
5537 Объявляет — int tga_x_origin = stbi__get16le(s);
5538 Объявляет — int tga_y_origin = stbi__get16le(s);
5539 Объявляет — int tga_width = stbi__get16le(s);
5540 Объявляет — int tga_height = stbi__get16le(s);
5541 Объявляет — int tga_bits_per_pixel = stbi__get8(s);
5542 Объявляет — int tga_comp, tga_rgb16=0;
5543 Объявляет — int tga_inverted = stbi__get8(s);
5546 Объявляет — unsigned char *tga_data;
5547 Объявляет — unsigned char *tga_palette = NULL;
5548 Объявляет — int i, j;
5549 Объявляет — unsigned char raw_data[4] = {0};
5550 Объявляет — int RLE_count = 0;
5551 Объявляет — int RLE_repeating = 0;
5552 Объявляет — int read_next_pixel = 1;
5553 Вызывает STBI_NOTUSED(ri)
5554 Вызывает STBI_NOTUSED(tga_x_origin)
5555 Вызывает STBI_NOTUSED(tga_y_origin)
5558 Если ( tga_image_type >= 8 )
5560   Обновляет tga_image_type операцией -= с 8
5561   Записывает в tga_is_RLE значение 1
5563 Записывает в tga_inverted значение 1 - ((tga_inverted >> 5) & 1)
5566 Если ( tga_indexed )
5566   Записывает в tga_comp значение stbi__tga_get_comp(tga_palette_bits, 0, &tga_rgb16)
5567 Иначе
5567   Записывает в tga_comp значение stbi__tga_get_comp(tga_bits_per_pixel, (tga_image_type == 3), &tga_rgb16)
5569 Если (!tga_comp)
5570   Возвращает stbi__errpuc("bad format", "Can't find out TGA pixelformat")
5573 Записывает в *x значение tga_width
5574 Записывает в *y значение tga_height
5575 Если (comp)
5575   Записывает в *comp значение tga_comp
5577 Если (!stbi__mad3sizes_valid(tga_width, tga_height, tga_comp, 0))
5578   Возвращает stbi__errpuc("too large", "Corrupt TGA")
5580 Записывает в tga_data значение (unsigned char*)stbi__malloc_mad3(tga_width, tga_height, tga_comp, 0)
5581 Если (!tga_data)
5581   Возвращает stbi__errpuc("outofmem", "Out of memory")
5584 Вызывает stbi__skip(s, tga_offset )
5586 Если ( !tga_indexed && !tga_is_RLE && !tga_rgb16 )
5587   Цикл — for (i=0; i < tga_height; ++i)
5588     Объявляет — int row = tga_inverted ? tga_height -i - 1 : i;
5589     Объявляет — stbi_uc *tga_row = tga_data + row*tga_width*tga_comp;
5590     Вызывает stbi__getn(s, tga_row, tga_width * tga_comp)
5592 Иначе
5594   Если ( tga_indexed)
5597     Вызывает stbi__skip(s, tga_palette_start )
5599     Записывает в tga_palette значение (unsigned char*)stbi__malloc_mad2(tga_palette_len, tga_comp, 0)
5600     Если (!tga_palette)
5601       Вызывает STBI_FREE(tga_data)
5602       Возвращает stbi__errpuc("outofmem", "Out of memory")
5604     Если (tga_rgb16)
5605       Объявляет — stbi_uc *pal_entry = tga_palette;
5606       Вызывает STBI_ASSERT(tga_comp == STBI_rgb)
5607       Цикл — for (i=0; i < tga_palette_len; ++i)
5608         Вызывает stbi__tga_read_rgb16(s, pal_entry)
5609         Обновляет pal_entry операцией += с tga_comp
5611     Иначе
5611       Если (!stbi__getn(s, tga_palette, tga_palette_len * tga_comp))
5612         Вызывает STBI_FREE(tga_data)
5613         Вызывает STBI_FREE(tga_palette)
5614         Возвращает stbi__errpuc("bad palette", "Corrupt TGA")
5618   Цикл — for (i=0; i < tga_width * tga_height; ++i)
5621     Если ( tga_is_RLE )
5623       Если ( RLE_count == 0 )
5626         Объявляет — int RLE_cmd = stbi__get8(s);
5627         Записывает в RLE_count значение 1 + (RLE_cmd & 127)
5628         Записывает в RLE_repeating значение RLE_cmd >> 7
5629         Записывает в read_next_pixel значение 1
5630       Иначе
5630         Если ( !RLE_repeating )
5632           Записывает в read_next_pixel значение 1
5634     Иначе
5636       Записывает в read_next_pixel значение 1
5639     Если ( read_next_pixel )
5642       Если ( tga_indexed )
5645         Объявляет — int pal_idx = (tga_bits_per_pixel == 8) ? stbi__get8(s) : stbi__get16le(s);
5646         Если ( pal_idx >= tga_palette_len )
5648           Записывает в pal_idx значение 0
5650         Обновляет pal_idx операцией *= с tga_comp
5651         Цикл — for (j = 0; j < tga_comp; ++j)
5652           Записывает в raw_data[j] значение tga_palette[pal_idx+j]
5654       Иначе
5654         Если (tga_rgb16)
5655           Вызывает STBI_ASSERT(tga_comp == STBI_rgb)
5656           Вызывает stbi__tga_read_rgb16(s, raw_data)
5657         Иначе
5659           Цикл — for (j = 0; j < tga_comp; ++j)
5660             Записывает в raw_data[j] значение stbi__get8(s)
5664       Записывает в read_next_pixel значение 0
5668     Цикл — for (j = 0; j < tga_comp; ++j)
5669       Записывает в tga_data[i*tga_comp+j] значение raw_data[j]
5672     Операция — --RLE_count
5675   Если ( tga_inverted )
5677     Цикл — for (j = 0; j*2 < tga_height; ++j)
5679       Объявляет — int index1 = j * tga_width * tga_comp;
5680       Объявляет — int index2 = (tga_height - 1 - j) * tga_width * tga_comp;
5681       Цикл — for (i = tga_width * tga_comp; i > 0; --i)
5683         Объявляет — unsigned char temp = tga_data[index1];
5684         Записывает в tga_data[index1] значение tga_data[index2]
5685         Записывает в tga_data[index2] значение temp
5686         Операция — ++index1
5687         Операция — ++index2
5692   Если ( tga_palette != NULL )
5694     Вызывает STBI_FREE( tga_palette )
5699 Если (tga_comp >= 3 && !tga_rgb16)
5701   Объявляет — unsigned char* tga_pixel = tga_data;
5702   Цикл — for (i=0; i < tga_width * tga_height; ++i)
5704     Объявляет — unsigned char temp = tga_pixel[0];
5705     Записывает в tga_pixel[0] значение tga_pixel[2]
5706     Записывает в tga_pixel[2] значение temp
5707     Обновляет tga_pixel операцией += с tga_comp
5712 Если (req_comp && req_comp != tga_comp)
5713   Записывает в tga_data значение stbi__convert_format(tga_data, tga_comp, req_comp, tga_width, tga_height)
5717 Записывает в tga_palette_start значение tga_palette_len = tga_palette_bits = tga_x_origin = tga_y_origin = 0
5719 Вызывает STBI_NOTUSED(tga_palette_start)
5721 Возвращает tga_data
```

<a id="sym-1838369"></a>

## stbi__psd_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5729 · function

```
int stbi__psd_test(stbi__context * s)
```

AST · строки 5729–5734

```
5731 Объявляет — int r = (stbi__get32be(s) == 0x38425053);
5732 Вызывает stbi__rewind(s)
5733 Возвращает r
```

<a id="sym-1838370"></a>

## stbi__psd_decode_rle

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5736 · function

```
int stbi__psd_decode_rle(stbi__context * s,stbi_uc * p,int pixelCount)
```

AST · строки 5736–5772

```
5738 Объявляет — int count, nleft, len;
5740 Записывает в count значение 0
5741 Цикл с условием — while ((nleft = pixelCount - count) > 0)
5742   Записывает в len значение stbi__get8(s)
5743   Если (len == 128)
5745   Иначе
5745     Если (len < 128)
5747       Операция — len++
5748       Если (len > nleft)
5748         Возвращает 0
5749       Обновляет count операцией += с len
5750       Цикл с условием — while (len)
5751         Записывает в *p значение stbi__get8(s)
5752         Обновляет p операцией += с 4
5753         Операция — len--
5755     Иначе
5755       Если (len > 128)
5756         Объявляет — stbi_uc val;
5759         Записывает в len значение 257 - len
5760         Если (len > nleft)
5760           Возвращает 0
5761         Записывает в val значение stbi__get8(s)
5762         Обновляет count операцией += с len
5763         Цикл с условием — while (len)
5764           Записывает в *p значение val
5765           Обновляет p операцией += с 4
5766           Операция — len--
5771 Возвращает 1
```

<a id="sym-1838371"></a>

## stbi__psd_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5774 · function

```
void * stbi__psd_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri,int bpc)
```

AST · строки 5774–5970

```
5776 Объявляет — int pixelCount;
5777 Объявляет — int channelCount, compression;
5778 Объявляет — int channel, i;
5779 Объявляет — int bitdepth;
5780 Объявляет — int w,h;
5781 Объявляет — stbi_uc *out;
5782 Вызывает STBI_NOTUSED(ri)
5785 Если (stbi__get32be(s) != 0x38425053)
5786   Возвращает stbi__errpuc("not PSD", "Corrupt PSD image")
5789 Если (stbi__get16be(s) != 1)
5790   Возвращает stbi__errpuc("wrong version", "Unsupported version of PSD image")
5793 Вызывает stbi__skip(s, 6 )
5796 Записывает в channelCount значение stbi__get16be(s)
5797 Если (channelCount < 0 || channelCount > 16)
5798   Возвращает stbi__errpuc("wrong channel count", "Unsupported number of channels in PSD image")
5801 Записывает в h значение stbi__get32be(s)
5802 Записывает в w значение stbi__get32be(s)
5805 Записывает в bitdepth значение stbi__get16be(s)
5806 Если (bitdepth != 8 && bitdepth != 16)
5807   Возвращает stbi__errpuc("unsupported bit depth", "PSD bit depth is not 8 or 16 bit")
5819 Если (stbi__get16be(s) != 3)
5820   Возвращает stbi__errpuc("wrong color format", "PSD is not in RGB color format")
5823 Вызывает stbi__skip(s,stbi__get32be(s) )
5826 Вызывает stbi__skip(s, stbi__get32be(s) )
5829 Вызывает stbi__skip(s, stbi__get32be(s) )
5835 Записывает в compression значение stbi__get16be(s)
5836 Если (compression > 1)
5837   Возвращает stbi__errpuc("bad compression", "PSD has an unknown compression format")
5840 Если (!stbi__mad3sizes_valid(4, w, h, 0))
5841   Возвращает stbi__errpuc("too large", "Corrupt PSD")
5845 Если (!compression && bitdepth == 16 && bpc == 16)
5846   Записывает в out значение (stbi_uc *) stbi__malloc_mad3(8, w, h, 0)
5847   Записывает в ri->bits_per_channel значение 16
5848 Иначе
5849   Записывает в out значение (stbi_uc *) stbi__malloc(4 * w*h)
5851 Если (!out)
5851   Возвращает stbi__errpuc("outofmem", "Out of memory")
5852 Записывает в pixelCount значение w*h
5858 Если (compression)
5869   Вызывает stbi__skip(s, h * channelCount * 2 )
5872   Цикл — for (channel = 0; channel < 4; channel++)
5873     Объявляет — stbi_uc *p;
5875     Записывает в p значение out+channel
5876     Если (channel >= channelCount)
5878       Цикл — for (i = 0; i < pixelCount; i++, p += 4)
5879         Записывает в *p значение (channel == 3 ? 255 : 0)
5880     Иначе
5882       Если (!stbi__psd_decode_rle(s, p, pixelCount))
5883         Вызывает STBI_FREE(out)
5884         Возвращает stbi__errpuc("corrupt", "bad RLE data")
5889 Иначе
5894   Цикл — for (channel = 0; channel < 4; channel++)
5895     Если (channel >= channelCount)
5897       Если (bitdepth == 16 && bpc == 16)
5898         Объявляет — stbi__uint16 *q = ((stbi__uint16 *) out) + channel;
5899         Объявляет — stbi__uint16 val = channel == 3 ? 65535 : 0;
5900         Цикл — for (i = 0; i < pixelCount; i++, q += 4)
5901           Записывает в *q значение val
5902       Иначе
5903         Объявляет — stbi_uc *p = out+channel;
5904         Объявляет — stbi_uc val = channel == 3 ? 255 : 0;
5905         Цикл — for (i = 0; i < pixelCount; i++, p += 4)
5906           Записывает в *p значение val
5908     Иначе
5909       Если (ri->bits_per_channel == 16)
5910         Объявляет — stbi__uint16 *q = ((stbi__uint16 *) out) + channel;
5911         Цикл — for (i = 0; i < pixelCount; i++, q += 4)
5912           Записывает в *q значение (stbi__uint16) stbi__get16be(s)
5913       Иначе
5914         Объявляет — stbi_uc *p = out+channel;
5915         Если (bitdepth == 16)
5916           Цикл — for (i = 0; i < pixelCount; i++, p += 4)
5917             Записывает в *p значение (stbi_uc) (stbi__get16be(s) >> 8)
5918         Иначе
5919           Цикл — for (i = 0; i < pixelCount; i++, p += 4)
5920             Записывает в *p значение stbi__get8(s)
5928 Если (channelCount >= 4)
5929   Если (ri->bits_per_channel == 16)
5930     Цикл — for (i=0; i < w*h; ++i)
5931       Объявляет — stbi__uint16 *pixel = (stbi__uint16 *) out + 4*i;
5932       Если (pixel[3] != 0 && pixel[3] != 65535)
5933         Объявляет — float a = pixel[3] / 65535.0f;
5934         Объявляет — float ra = 1.0f / a;
5935         Объявляет — float inv_a = 65535.0f * (1 - ra);
5936         Записывает в pixel[0] значение (stbi__uint16) (pixel[0]*ra + inv_a)
5937         Записывает в pixel[1] значение (stbi__uint16) (pixel[1]*ra + inv_a)
5938         Записывает в pixel[2] значение (stbi__uint16) (pixel[2]*ra + inv_a)
5941   Иначе
5942     Цикл — for (i=0; i < w*h; ++i)
5943       Объявляет — unsigned char *pixel = out + 4*i;
5944       Если (pixel[3] != 0 && pixel[3] != 255)
5945         Объявляет — float a = pixel[3] / 255.0f;
5946         Объявляет — float ra = 1.0f / a;
5947         Объявляет — float inv_a = 255.0f * (1 - ra);
5948         Записывает в pixel[0] значение (unsigned char) (pixel[0]*ra + inv_a)
5949         Записывает в pixel[1] значение (unsigned char) (pixel[1]*ra + inv_a)
5950         Записывает в pixel[2] значение (unsigned char) (pixel[2]*ra + inv_a)
5957 Если (req_comp && req_comp != 4)
5958   Если (ri->bits_per_channel == 16)
5959     Записывает в out значение (stbi_uc *) stbi__convert_format16((stbi__uint16 *) out, 4, req_comp, w, h)
5960   Иначе
5961     Записывает в out значение stbi__convert_format(out, 4, req_comp, w, h)
5962   Если (out == NULL)
5962     Возвращает out
5965 Если (comp)
5965   Записывает в *comp значение 4
5966 Записывает в *y значение h
5967 Записывает в *x значение w
5969 Возвращает out
```

<a id="sym-1838372"></a>

## stbi__pic_is4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5981 · function

```
int stbi__pic_is4(stbi__context * s,const char * str)
```

AST · строки 5981–5989

```
5983 Объявляет — int i;
5984 Цикл — for (i=0; i<4; ++i)
5985   Если (stbi__get8(s) != (stbi_uc)str[i])
5986     Возвращает 0
5988 Возвращает 1
```

<a id="sym-1838373"></a>

## stbi__pic_test_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 5991 · function

```
int stbi__pic_test_core(stbi__context * s)
```

AST · строки 5991–6005

```
5993 Объявляет — int i;
5995 Если (!stbi__pic_is4(s,"\x53\x80\xF6\x34"))
5996   Возвращает 0
5998 Цикл — for(i=0;i<84;++i)
5999   Вызывает stbi__get8(s)
6001 Если (!stbi__pic_is4(s,"PICT"))
6002   Возвращает 0
6004 Возвращает 1
```

<a id="sym-1838374"></a>

## stbi__readval

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6012 · function

```
stbi_uc * stbi__readval(stbi__context * s,int channel,stbi_uc * dest)
```

AST · строки 6012–6024

```
6014 Объявляет — int mask=0x80, i;
6016 Цикл — for (i=0; i<4; ++i, mask>>=1)
6017   Если (channel & mask)
6018     Если (stbi__at_eof(s))
6018       Возвращает stbi__errpuc("bad file","PIC file too short")
6019     Записывает в dest[i] значение stbi__get8(s)
6023 Возвращает dest
```

<a id="sym-1838375"></a>

## stbi__copyval

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6026 · function

```
void stbi__copyval(int channel,stbi_uc * dest,const stbi_uc * src)
```

AST · строки 6026–6033

```
6028 Объявляет — int mask=0x80,i;
6030 Цикл — for (i=0;i<4; ++i, mask>>=1)
6031   Если (channel&mask)
6032     Записывает в dest[i] значение src[i]
```

<a id="sym-1838376"></a>

## stbi__pic_load_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6035 · function

```
stbi_uc * stbi__pic_load_core(stbi__context * s,int width,int height,int * comp,stbi_uc * result)
```

AST · строки 6035–6143

```
6037 Объявляет — int act_comp=0,num_packets=0,y,chained;
6038 Объявляет — stbi__pic_packet packets[10];
6042 Тело цикла — do
6043   Объявляет — stbi__pic_packet *packet;
6045   Если (num_packets==sizeof(packets)/sizeof(packets[0]))
6046     Возвращает stbi__errpuc("bad format","too many packets")
6048   Записывает в packet значение &packets[num_packets++]
6050   Записывает в chained значение stbi__get8(s)
6051   Записывает в packet->size значение stbi__get8(s)
6052   Записывает в packet->type значение stbi__get8(s)
6053   Записывает в packet->channel значение stbi__get8(s)
6055   Обновляет act_comp операцией |= с packet->channel
6057   Если (stbi__at_eof(s))
6057     Возвращает stbi__errpuc("bad file","file too short (reading packets)")
6058   Если (packet->size != 8)
6058     Возвращает stbi__errpuc("bad format","packet isn't 8bpp")
6042 Условие продолжения — (chained)
6061 Записывает в *comp значение (act_comp & 0x10 ? 4 : 3)
6063 Цикл — for(y=0; y<height; ++y)
6064   Объявляет — int packet_idx;
6066   Цикл — for(packet_idx=0; packet_idx < num_packets; ++packet_idx)
6067     Объявляет — stbi__pic_packet *packet = &packets[packet_idx];
6068     Объявляет — stbi_uc *dest = result+y*width*4;
6070     Выбор ветви — switch (packet->type)
6071       Ветка default
6072         Возвращает stbi__errpuc("bad format","packet has bad compression type")
6074       Ветка 0
6075         Объявляет — int x;
6077         Цикл — for(x=0;x<width;++x, dest+=4)
6078           Если (!stbi__readval(s,packet->channel,dest))
6079             Возвращает 0
6080         Выходит из ближайшего цикла или switch — break;
6083       Ветка 1
6085         Объявляет — int left=width, i;
6087         Цикл с условием — while (left>0)
6088           Объявляет — stbi_uc count,value[4];
6090           Записывает в count значение stbi__get8(s)
6091           Если (stbi__at_eof(s))
6091             Возвращает stbi__errpuc("bad file","file too short (pure read count)")
6093           Если (count > left)
6094             Записывает в count значение (stbi_uc) left
6096           Если (!stbi__readval(s,packet->channel,value))
6096             Возвращает 0
6098           Цикл — for(i=0; i<count; ++i,dest+=4)
6099             Вызывает stbi__copyval(packet->channel,dest,value)
6100           Обновляет left операцией -= с count
6103         Выходит из ближайшего цикла или switch — break;
6105       Ветка 2
6106         Объявляет — int left=width;
6107         Цикл с условием — while (left>0)
6108           Объявляет — int count = stbi__get8(s), i;
6109           Если (stbi__at_eof(s))
6109             Возвращает stbi__errpuc("bad file","file too short (mixed read count)")
6111           Если (count >= 128)
6112             Объявляет — stbi_uc value[4];
6114             Если (count==128)
6115               Записывает в count значение stbi__get16be(s)
6116             Иначе
6117               Обновляет count операцией -= с 127
6118             Если (count > left)
6119               Возвращает stbi__errpuc("bad file","scanline overrun")
6121             Если (!stbi__readval(s,packet->channel,value))
6122               Возвращает 0
6124             Цикл — for(i=0;i<count;++i, dest += 4)
6125               Вызывает stbi__copyval(packet->channel,dest,value)
6126           Иначе
6127             Операция — ++count
6128             Если (count>left)
6128               Возвращает stbi__errpuc("bad file","scanline overrun")
6130             Цикл — for(i=0;i<count;++i, dest+=4)
6131               Если (!stbi__readval(s,packet->channel,dest))
6132                 Возвращает 0
6134           Обновляет left операцией -= с count
6136         Выходит из ближайшего цикла или switch — break;
6142 Возвращает result
```

<a id="sym-1838377"></a>

## stbi__pic_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6145 · function

```
void * stbi__pic_load(stbi__context * s,int * px,int * py,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 6145–6179

```
6147 Объявляет — stbi_uc *result;
6148 Объявляет — int i, x,y, internal_comp;
6149 Вызывает STBI_NOTUSED(ri)
6151 Если (!comp)
6151   Записывает в comp значение &internal_comp
6153 Цикл — for (i=0; i<92; ++i)
6154   Вызывает stbi__get8(s)
6156 Записывает в x значение stbi__get16be(s)
6157 Записывает в y значение stbi__get16be(s)
6158 Если (stbi__at_eof(s))
6158   Возвращает stbi__errpuc("bad file","file too short (pic header)")
6159 Если (!stbi__mad3sizes_valid(x, y, 4, 0))
6159   Возвращает stbi__errpuc("too large", "PIC image too large to decode")
6161 Вызывает stbi__get32be(s)
6162 Вызывает stbi__get16be(s)
6163 Вызывает stbi__get16be(s)
6166 Записывает в result значение (stbi_uc *) stbi__malloc_mad3(x, y, 4, 0)
6167 Вызывает memset(result, 0xff, x*y*4)
6169 Если (!stbi__pic_load_core(s,x,y,comp, result))
6170   Вызывает STBI_FREE(result)
6171   Записывает в result значение 0
6173 Записывает в *px значение x
6174 Записывает в *py значение y
6175 Если (req_comp == 0)
6175   Записывает в req_comp значение *comp
6176 Записывает в result значение stbi__convert_format(result,4,req_comp,x,y)
6178 Возвращает result
```

<a id="sym-1838378"></a>

## stbi__pic_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6181 · function

```
int stbi__pic_test(stbi__context * s)
```

AST · строки 6181–6186

```
6183 Объявляет — int r = stbi__pic_test_core(s);
6184 Вызывает stbi__rewind(s)
6185 Возвращает r
```

<a id="sym-1838379"></a>

## stbi__gif_test_raw

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6220 · function

```
int stbi__gif_test_raw(stbi__context * s)
```

AST · строки 6220–6228

```
6222 Объявляет — int sz;
6223 Если (stbi__get8(s) != 'G' || stbi__get8(s) != 'I' || stbi__get8(s) != 'F' || stbi__get8(s) != '8')
6223   Возвращает 0
6224 Записывает в sz значение stbi__get8(s)
6225 Если (sz != '9' && sz != '7')
6225   Возвращает 0
6226 Если (stbi__get8(s) != 'a')
6226   Возвращает 0
6227 Возвращает 1
```

<a id="sym-1838380"></a>

## stbi__gif_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6230 · function

```
int stbi__gif_test(stbi__context * s)
```

AST · строки 6230–6235

```
6232 Объявляет — int r = stbi__gif_test_raw(s);
6233 Вызывает stbi__rewind(s)
6234 Возвращает r
```

<a id="sym-1838381"></a>

## stbi__gif_parse_colortable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6237 · function

```
void stbi__gif_parse_colortable(stbi__context * s,stbi_uc pal[256][4],int num_entries,int transp)
```

AST · строки 6237–6246

```
6239 Объявляет — int i;
6240 Цикл — for (i=0; i < num_entries; ++i)
6241   Записывает в pal[i][2] значение stbi__get8(s)
6242   Записывает в pal[i][1] значение stbi__get8(s)
6243   Записывает в pal[i][0] значение stbi__get8(s)
6244   Записывает в pal[i][3] значение transp == i ? 0 : 255
```

<a id="sym-1838382"></a>

## stbi__gif_header

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6248 · function

```
int stbi__gif_header(stbi__context * s,stbi__gif * g,int * comp,int is_info)
```

AST · строки 6248–6274

```
6250 Объявляет — stbi_uc version;
6251 Если (stbi__get8(s) != 'G' || stbi__get8(s) != 'I' || stbi__get8(s) != 'F' || stbi__get8(s) != '8')
6252   Возвращает stbi__err("not GIF", "Corrupt GIF")
6254 Записывает в version значение stbi__get8(s)
6255 Если (version != '7' && version != '9')
6255   Возвращает stbi__err("not GIF", "Corrupt GIF")
6256 Если (stbi__get8(s) != 'a')
6256   Возвращает stbi__err("not GIF", "Corrupt GIF")
6258 Записывает в stbi__g_failure_reason значение ""
6259 Записывает в g->w значение stbi__get16le(s)
6260 Записывает в g->h значение stbi__get16le(s)
6261 Записывает в g->flags значение stbi__get8(s)
6262 Записывает в g->bgindex значение stbi__get8(s)
6263 Записывает в g->ratio значение stbi__get8(s)
6264 Записывает в g->transparent значение -1
6266 Если (comp != 0)
6266   Записывает в *comp значение 4
6268 Если (is_info)
6268   Возвращает 1
6270 Если (g->flags & 0x80)
6271   Вызывает stbi__gif_parse_colortable(s,g->pal, 2 << (g->flags & 7), -1)
6273 Возвращает 1
```

<a id="sym-1838383"></a>

## stbi__gif_info_raw

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6276 · function

```
int stbi__gif_info_raw(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 6276–6288

```
6278 Объявляет — stbi__gif* g = (stbi__gif*) stbi__malloc(sizeof(stbi__gif));
6279 Если (!stbi__gif_header(s, g, comp, 1))
6280   Вызывает STBI_FREE(g)
6281   Вызывает stbi__rewind( s )
6282   Возвращает 0
6284 Если (x)
6284   Записывает в *x значение g->w
6285 Если (y)
6285   Записывает в *y значение g->h
6286 Вызывает STBI_FREE(g)
6287 Возвращает 1
```

<a id="sym-1838384"></a>

## stbi__out_gif_code

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6290 · function

```
void stbi__out_gif_code(stbi__gif * g,stbi__uint16 code)
```

AST · строки 6290–6325

```
6292 Объявляет — stbi_uc *p, *c;
6293 Объявляет — int idx;
6297 Если (g->codes[code].prefix >= 0)
6298   Вызывает stbi__out_gif_code(g, g->codes[code].prefix)
6300 Если (g->cur_y >= g->max_y)
6300   Завершает вызов без значения
6302 Записывает в idx значение g->cur_x + g->cur_y
6303 Записывает в p значение &g->out[idx]
6304 Записывает в g->history[idx / 4] значение 1
6306 Записывает в c значение &g->color_table[g->codes[code].suffix * 4]
6307 Если (c[3] > 128)
6308   Записывает в p[0] значение c[2]
6309   Записывает в p[1] значение c[1]
6310   Записывает в p[2] значение c[0]
6311   Записывает в p[3] значение c[3]
6313 Обновляет g->cur_x операцией += с 4
6315 Если (g->cur_x >= g->max_x)
6316   Записывает в g->cur_x значение g->start_x
6317   Обновляет g->cur_y операцией += с g->step
6319   Цикл с условием — while (g->cur_y >= g->max_y && g->parse > 0)
6320     Записывает в g->step значение (1 << g->parse) * g->line_size
6321     Записывает в g->cur_y значение g->start_y + (g->step >> 1)
6322     Операция — --g->parse
```

<a id="sym-1838385"></a>

## stbi__process_gif_raster

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6327 · function

```
stbi_uc * stbi__process_gif_raster(stbi__context * s,stbi__gif * g)
```

AST · строки 6327–6410

```
6329 Объявляет — stbi_uc lzw_cs;
6330 Объявляет — stbi__int32 len, init_code;
6331 Объявляет — stbi__uint32 first;
6332 Объявляет — stbi__int32 codesize, codemask, avail, oldcode, bits, valid_bits, clear;
6333 Объявляет — stbi__gif_lzw *p;
6335 Записывает в lzw_cs значение stbi__get8(s)
6336 Если (lzw_cs > 12)
6336   Возвращает NULL
6337 Записывает в clear значение 1 << lzw_cs
6338 Записывает в first значение 1
6339 Записывает в codesize значение lzw_cs + 1
6340 Записывает в codemask значение (1 << codesize) - 1
6341 Записывает в bits значение 0
6342 Записывает в valid_bits значение 0
6343 Цикл — for (init_code = 0; init_code < clear; init_code++)
6344   Записывает в g->codes[init_code].prefix значение -1
6345   Записывает в g->codes[init_code].first значение (stbi_uc) init_code
6346   Записывает в g->codes[init_code].suffix значение (stbi_uc) init_code
6350 Записывает в avail значение clear+2
6351 Записывает в oldcode значение -1
6353 Записывает в len значение 0
6354 Цикл — for(;;)
6355   Если (valid_bits < codesize)
6356     Если (len == 0)
6357       Записывает в len значение stbi__get8(s)
6358       Если (len == 0)
6359         Возвращает g->out
6361     Операция — --len
6362     Обновляет bits операцией |= с (stbi__int32) stbi__get8(s) << valid_bits
6363     Обновляет valid_bits операцией += с 8
6364   Иначе
6365     Объявляет — stbi__int32 code = bits & codemask;
6366     Обновляет bits операцией >>= с codesize
6367     Обновляет valid_bits операцией -= с codesize
6369     Если (code == clear)
6370       Записывает в codesize значение lzw_cs + 1
6371       Записывает в codemask значение (1 << codesize) - 1
6372       Записывает в avail значение clear + 2
6373       Записывает в oldcode значение -1
6374       Записывает в first значение 0
6375     Иначе
6375       Если (code == clear + 1)
6376         Вызывает stbi__skip(s, len)
6377         Цикл с условием — while ((len = stbi__get8(s)) > 0)
6378           Вызывает stbi__skip(s,len)
6379         Возвращает g->out
6380       Иначе
6380         Если (code <= avail)
6381           Если (first)
6382             Возвращает stbi__errpuc("no clear code", "Corrupt GIF")
6385           Если (oldcode >= 0)
6386             Записывает в p значение &g->codes[avail++]
6387             Если (avail > 8192)
6388               Возвращает stbi__errpuc("too many codes", "Corrupt GIF")
6391             Записывает в p->prefix значение (stbi__int16) oldcode
6392             Записывает в p->first значение g->codes[oldcode].first
6393             Записывает в p->suffix значение (code == avail) ? p->first : g->codes[code].first
6394           Иначе
6394             Если (code == avail)
6395               Возвращает stbi__errpuc("illegal code in raster", "Corrupt GIF")
6397           Вызывает stbi__out_gif_code(g, (stbi__uint16) code)
6399           Если ((avail & codemask) == 0 && avail <= 0x0FFF)
6400             Операция — codesize++
6401             Записывает в codemask значение (1 << codesize) - 1
6404           Записывает в oldcode значение code
6405         Иначе
6406           Возвращает stbi__errpuc("illegal code in raster", "Corrupt GIF")
```

<a id="sym-1838386"></a>

## stbi__gif_load_next

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6414 · function

```
stbi_uc * stbi__gif_load_next(stbi__context * s,stbi__gif * g,int * comp,int req_comp,stbi_uc * two_back)
```

AST · строки 6414–6586

```
6416 Объявляет — int dispose;
6417 Объявляет — int first_frame;
6418 Объявляет — int pi;
6419 Объявляет — int pcount;
6420 Вызывает STBI_NOTUSED(req_comp)
6423 Записывает в first_frame значение 0
6424 Если (g->out == 0)
6425   Если (!stbi__gif_header(s, g, comp,0))
6425     Возвращает 0
6426   Если (!stbi__mad3sizes_valid(4, g->w, g->h, 0))
6427     Возвращает stbi__errpuc("too large", "GIF image is too large")
6428   Записывает в pcount значение g->w * g->h
6429   Записывает в g->out значение (stbi_uc *) stbi__malloc(4 * pcount)
6430   Записывает в g->background значение (stbi_uc *) stbi__malloc(4 * pcount)
6431   Записывает в g->history значение (stbi_uc *) stbi__malloc(pcount)
6432   Если (!g->out || !g->background || !g->history)
6433     Возвращает stbi__errpuc("outofmem", "Out of memory")
6438   Вызывает memset(g->out, 0x00, 4 * pcount)
6439   Вызывает memset(g->background, 0x00, 4 * pcount)
6440   Вызывает memset(g->history, 0x00, pcount)
6441   Записывает в first_frame значение 1
6442 Иначе
6444   Записывает в dispose значение (g->eflags & 0x1C) >> 2
6445   Записывает в pcount значение g->w * g->h
6447   Если ((dispose == 3) && (two_back == 0))
6448     Записывает в dispose значение 2
6451   Если (dispose == 3)
6452     Цикл — for (pi = 0; pi < pcount; ++pi)
6453       Если (g->history[pi])
6454         Вызывает memcpy( &g->out[pi * 4], &two_back[pi * 4], 4 )
6457   Иначе
6457     Если (dispose == 2)
6459       Цикл — for (pi = 0; pi < pcount; ++pi)
6460         Если (g->history[pi])
6461           Вызывает memcpy( &g->out[pi * 4], &g->background[pi * 4], 4 )
6464     Иначе
6472   Вызывает memcpy( g->background, g->out, 4 * g->w * g->h )
6476 Вызывает memset( g->history, 0x00, g->w * g->h )
6478 Цикл — for (;;)
6479   Объявляет — int tag = stbi__get8(s);
6480   Выбор ветви — switch (tag)
6481     Ветка 0x2C
6483       Объявляет — stbi__int32 x, y, w, h;
6484       Объявляет — stbi_uc *o;
6486       Записывает в x значение stbi__get16le(s)
6487       Записывает в y значение stbi__get16le(s)
6488       Записывает в w значение stbi__get16le(s)
6489       Записывает в h значение stbi__get16le(s)
6490       Если (((x + w) > (g->w)) || ((y + h) > (g->h)))
6491         Возвращает stbi__errpuc("bad Image Descriptor", "Corrupt GIF")
6493       Записывает в g->line_size значение g->w * 4
6494       Записывает в g->start_x значение x * 4
6495       Записывает в g->start_y значение y * g->line_size
6496       Записывает в g->max_x значение g->start_x + w * 4
6497       Записывает в g->max_y значение g->start_y + h * g->line_size
6498       Записывает в g->cur_x значение g->start_x
6499       Записывает в g->cur_y значение g->start_y
6505       Если (w == 0)
6506         Записывает в g->cur_y значение g->max_y
6508       Записывает в g->lflags значение stbi__get8(s)
6510       Если (g->lflags & 0x40)
6511         Записывает в g->step значение 8 * g->line_size
6512         Записывает в g->parse значение 3
6513       Иначе
6514         Записывает в g->step значение g->line_size
6515         Записывает в g->parse значение 0
6518       Если (g->lflags & 0x80)
6519         Вызывает stbi__gif_parse_colortable(s,g->lpal, 2 << (g->lflags & 7), g->eflags & 0x01 ? g->transparent : -1)
6520         Записывает в g->color_table значение (stbi_uc *) g->lpal
6521       Иначе
6521         Если (g->flags & 0x80)
6522           Записывает в g->color_table значение (stbi_uc *) g->pal
6523         Иначе
6524           Возвращает stbi__errpuc("missing color table", "Corrupt GIF")
6526       Записывает в o значение stbi__process_gif_raster(s, g)
6527       Если (!o)
6527         Возвращает NULL
6530       Записывает в pcount значение g->w * g->h
6531       Если (first_frame && (g->bgindex > 0))
6533         Цикл — for (pi = 0; pi < pcount; ++pi)
6534           Если (g->history[pi] == 0)
6535             Записывает в g->pal[g->bgindex][3] значение 255
6536             Вызывает memcpy( &g->out[pi * 4], &g->pal[g->bgindex], 4 )
6541       Возвращает o
6544     Ветка 0x21
6546       Объявляет — int len;
6547       Объявляет — int ext = stbi__get8(s);
6548       Если (ext == 0xF9)
6549         Записывает в len значение stbi__get8(s)
6550         Если (len == 4)
6551           Записывает в g->eflags значение stbi__get8(s)
6552           Записывает в g->delay значение 10 * stbi__get16le(s)
6555           Если (g->transparent >= 0)
6556             Записывает в g->pal[g->transparent][3] значение 255
6558           Если (g->eflags & 0x01)
6559             Записывает в g->transparent значение stbi__get8(s)
6560             Если (g->transparent >= 0)
6561               Записывает в g->pal[g->transparent][3] значение 0
6563           Иначе
6565             Вызывает stbi__skip(s, 1)
6566             Записывает в g->transparent значение -1
6568         Иначе
6569           Вызывает stbi__skip(s, len)
6570           Выходит из ближайшего цикла или switch — break;
6573       Цикл с условием — while ((len = stbi__get8(s)) != 0)
6574         Вызывает stbi__skip(s, len)
6576       Выходит из ближайшего цикла или switch — break;
6579     Ветка 0x3B
6580       Возвращает (stbi_uc *) s
6582     Ветка default
6583       Возвращает stbi__errpuc("unknown code", "Corrupt GIF")
```

<a id="sym-1838387"></a>

## stbi__load_gif_main

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6588 · function

```
void * stbi__load_gif_main(stbi__context * s,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

AST · строки 6588–6648

```
6590 Если (stbi__gif_test(s))
6591   Объявляет — int layers = 0;
6592   Объявляет — stbi_uc *u = 0;
6593   Объявляет — stbi_uc *out = 0;
6594   Объявляет — stbi_uc *two_back = 0;
6595   Объявляет — stbi__gif g;
6596   Объявляет — int stride;
6597   Вызывает memset(&g, 0, sizeof(g))
6598   Если (delays)
6599     Записывает в *delays значение 0
6602   Тело цикла — do
6603     Записывает в u значение stbi__gif_load_next(s, &g, comp, req_comp, two_back)
6604     Если (u == (stbi_uc *) s)
6604       Записывает в u значение 0
6606     Если (u)
6607       Записывает в *x значение g.w
6608       Записывает в *y значение g.h
6609       Операция — ++layers
6610       Записывает в stride значение g.w * g.h * 4
6612       Если (out)
6613         Записывает в out значение (stbi_uc*) STBI_REALLOC( out, layers * stride )
6614         Если (delays)
6615           Записывает в *delays значение (int*) STBI_REALLOC( *delays, sizeof(int) * layers )
6617       Иначе
6618         Записывает в out значение (stbi_uc*)stbi__malloc( layers * stride )
6619         Если (delays)
6620           Записывает в *delays значение (int*) stbi__malloc( layers * sizeof(int) )
6623       Вызывает memcpy( out + ((layers - 1) * stride), u, stride )
6624       Если (layers >= 2)
6625         Записывает в two_back значение out - 2 * stride
6628       Если (delays)
6629         Записывает в (*delays)[layers - 1U] значение g.delay
6602   Условие продолжения — (u != 0)
6635   Вызывает STBI_FREE(g.out)
6636   Вызывает STBI_FREE(g.history)
6637   Вызывает STBI_FREE(g.background)
6640   Если (req_comp && req_comp != 4)
6641     Записывает в out значение stbi__convert_format(out, 4, req_comp, layers * g.w, g.h)
6643   Записывает в *z значение layers
6644   Возвращает out
6645 Иначе
6646   Возвращает stbi__errpuc("not GIF", "Image was not as a gif type.")
```

<a id="sym-1838388"></a>

## stbi__gif_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6650 · function

```
void * stbi__gif_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 6650–6677

```
6652 Объявляет — stbi_uc *u = 0;
6653 Объявляет — stbi__gif g;
6654 Вызывает memset(&g, 0, sizeof(g))
6655 Вызывает STBI_NOTUSED(ri)
6657 Записывает в u значение stbi__gif_load_next(s, &g, comp, req_comp, 0)
6658 Если (u == (stbi_uc *) s)
6658   Записывает в u значение 0
6659 Если (u)
6660   Записывает в *x значение g.w
6661   Записывает в *y значение g.h
6665   Если (req_comp && req_comp != 4)
6666     Записывает в u значение stbi__convert_format(u, 4, req_comp, g.w, g.h)
6667 Иначе
6667   Если (g.out)
6669     Вызывает STBI_FREE(g.out)
6673 Вызывает STBI_FREE(g.history)
6674 Вызывает STBI_FREE(g.background)
6676 Возвращает u
```

<a id="sym-1838389"></a>

## stbi__gif_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6679 · function

```
int stbi__gif_info(stbi__context * s,int * x,int * y,int * comp)
```

Возвращает результат stbi__gif_info_raw с аргументами s,x,y,comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6679–6682

```
6681 Возвращает stbi__gif_info_raw(s,x,y,comp)
```

<a id="sym-1838390"></a>

## stbi__hdr_test_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6689 · function

```
int stbi__hdr_test_core(stbi__context * s,const char * signature)
```

AST · строки 6689–6697

```
6691 Объявляет — int i;
6692 Цикл — for (i=0; signature[i]; ++i)
6693   Если (stbi__get8(s) != signature[i])
6694     Возвращает 0
6695 Вызывает stbi__rewind(s)
6696 Возвращает 1
```

<a id="sym-1838391"></a>

## stbi__hdr_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6699 · function

```
int stbi__hdr_test(stbi__context * s)
```

AST · строки 6699–6708

```
6701 Объявляет — int r = stbi__hdr_test_core(s, "#?RADIANCE\n");
6702 Вызывает stbi__rewind(s)
6703 Если (!r)
6704   Записывает в r значение stbi__hdr_test_core(s, "#?RGBE\n")
6705   Вызывает stbi__rewind(s)
6707 Возвращает r
```

<a id="sym-1838392"></a>

## stbi__hdr_gettoken

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6711 · function

```
char * stbi__hdr_gettoken(stbi__context * z,char * buffer)
```

AST · строки 6711–6731

```
6713 Объявляет — int len=0;
6714 Объявляет — char c = '\0';
6716 Записывает в c значение (char) stbi__get8(z)
6718 Цикл с условием — while (!stbi__at_eof(z) && c != '\n')
6719   Записывает в buffer[len++] значение c
6720   Если (len == STBI__HDR_BUFLEN-1)
6722     Цикл с условием — while (!stbi__at_eof(z) && stbi__get8(z) != '\n')
6723       Операция — ;
6724     Выходит из ближайшего цикла или switch — break;
6726   Записывает в c значение (char) stbi__get8(z)
6729 Записывает в buffer[len] значение 0
6730 Возвращает buffer
```

<a id="sym-1838393"></a>

## stbi__hdr_convert

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6733 · function

```
void stbi__hdr_convert(float * output,stbi_uc * input,int req_comp)
```

AST · строки 6733–6758

```
6735 Если ( input[3] != 0 )
6736   Объявляет — float f1;
6738   Записывает в f1 значение (float) ldexp(1.0f, input[3] - (int)(128 + 8))
6739   Если (req_comp <= 2)
6740     Записывает в output[0] значение (input[0] + input[1] + input[2]) * f1 / 3
6741   Иначе
6742     Записывает в output[0] значение input[0] * f1
6743     Записывает в output[1] значение input[1] * f1
6744     Записывает в output[2] значение input[2] * f1
6746   Если (req_comp == 2)
6746     Записывает в output[1] значение 1
6747   Если (req_comp == 4)
6747     Записывает в output[3] значение 1
6748 Иначе
6749   Выбор ветви — switch (req_comp)
6750     Ветка 4
6750       Записывает в output[3] значение 1
6751     Ветка 3
6751       Записывает в output[0] значение output[1] = output[2] = 0
6752       Выходит из ближайшего цикла или switch — break;
6753     Ветка 2
6753       Записывает в output[1] значение 1
6754     Ветка 1
6754       Записывает в output[0] значение 0
6755       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1838394"></a>

## stbi__hdr_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6760 · function

```
float * stbi__hdr_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 6760–6886

```
6762 Объявляет — char buffer[STBI__HDR_BUFLEN];
6763 Объявляет — char *token;
6764 Объявляет — int valid = 0;
6765 Объявляет — int width, height;
6766 Объявляет — stbi_uc *scanline;
6767 Объявляет — float *hdr_data;
6768 Объявляет — int len;
6769 Объявляет — unsigned char count, value;
6770 Объявляет — int i, j, k, c1,c2, z;
6771 Объявляет — const char *headerToken;
6772 Вызывает STBI_NOTUSED(ri)
6775 Записывает в headerToken значение stbi__hdr_gettoken(s,buffer)
6776 Если (strcmp(headerToken, "#?RADIANCE") != 0 && strcmp(headerToken, "#?RGBE") != 0)
6777   Возвращает stbi__errpf("not HDR", "Corrupt HDR image")
6780 Цикл — for(;;)
6781   Записывает в token значение stbi__hdr_gettoken(s,buffer)
6782   Если (token[0] == 0)
6782     Выходит из ближайшего цикла или switch — break;
6783   Если (strcmp(token, "FORMAT=32-bit_rle_rgbe") == 0)
6783     Записывает в valid значение 1
6786 Если (!valid)
6786   Возвращает stbi__errpf("unsupported format", "Unsupported HDR format")
6790 Записывает в token значение stbi__hdr_gettoken(s,buffer)
6791 Если (strncmp(token, "-Y ", 3))
6791   Возвращает stbi__errpf("unsupported data layout", "Unsupported HDR format")
6792 Обновляет token операцией += с 3
6793 Записывает в height значение (int) strtol(token, &token, 10)
6794 Цикл с условием — while (*token == ' ')
6794   Операция — ++token
6795 Если (strncmp(token, "+X ", 3))
6795   Возвращает stbi__errpf("unsupported data layout", "Unsupported HDR format")
6796 Обновляет token операцией += с 3
6797 Записывает в width значение (int) strtol(token, NULL, 10)
6799 Записывает в *x значение width
6800 Записывает в *y значение height
6802 Если (comp)
6802   Записывает в *comp значение 3
6803 Если (req_comp == 0)
6803   Записывает в req_comp значение 3
6805 Если (!stbi__mad4sizes_valid(width, height, req_comp, sizeof(float), 0))
6806   Возвращает stbi__errpf("too large", "HDR image is too large")
6809 Записывает в hdr_data значение (float *) stbi__malloc_mad4(width, height, req_comp, sizeof(float), 0)
6810 Если (!hdr_data)
6811   Возвращает stbi__errpf("outofmem", "Out of memory")
6815 Если ( width < 8 || width >= 32768)
6817   Цикл — for (j=0; j < height; ++j)
6818     Цикл — for (i=0; i < width; ++i)
6819       Объявляет — stbi_uc rgbe[4];
6820       Операция — main_decode_loop: stbi__getn(s, rgbe, 4);
6822       Вызывает stbi__hdr_convert(hdr_data + j * width * req_comp + i * req_comp, rgbe, req_comp)
6825 Иначе
6827   Записывает в scanline значение NULL
6829   Цикл — for (j = 0; j < height; ++j)
6830     Записывает в c1 значение stbi__get8(s)
6831     Записывает в c2 значение stbi__get8(s)
6832     Записывает в len значение stbi__get8(s)
6833     Если (c1 != 2 || c2 != 2 || (len & 0x80))
6836       Объявляет — stbi_uc rgbe[4];
6837       Записывает в rgbe[0] значение (stbi_uc) c1
6838       Записывает в rgbe[1] значение (stbi_uc) c2
6839       Записывает в rgbe[2] значение (stbi_uc) len
6840       Записывает в rgbe[3] значение (stbi_uc) stbi__get8(s)
6841       Вызывает stbi__hdr_convert(hdr_data, rgbe, req_comp)
6842       Записывает в i значение 1
6843       Записывает в j значение 0
6844       Вызывает STBI_FREE(scanline)
6845       Переходит к метке — goto main_decode_loop;
6847     Обновляет len операцией <<= с 8
6848     Обновляет len операцией |= с stbi__get8(s)
6849     Если (len != width)
6849       Вызывает STBI_FREE(hdr_data)
6849       Вызывает STBI_FREE(scanline)
6849       Возвращает stbi__errpf("invalid decoded scanline length", "corrupt HDR")
6850     Если (scanline == NULL)
6851       Записывает в scanline значение (stbi_uc *) stbi__malloc_mad2(width, 4, 0)
6852       Если (!scanline)
6853         Вызывает STBI_FREE(hdr_data)
6854         Возвращает stbi__errpf("outofmem", "Out of memory")
6858     Цикл — for (k = 0; k < 4; ++k)
6859       Объявляет — int nleft;
6860       Записывает в i значение 0
6861       Цикл с условием — while ((nleft = width - i) > 0)
6862         Записывает в count значение stbi__get8(s)
6863         Если (count > 128)
6865           Записывает в value значение stbi__get8(s)
6866           Обновляет count операцией -= с 128
6867           Если (count > nleft)
6867             Вызывает STBI_FREE(hdr_data)
6867             Вызывает STBI_FREE(scanline)
6867             Возвращает stbi__errpf("corrupt", "bad RLE data in HDR")
6868           Цикл — for (z = 0; z < count; ++z)
6869             Записывает в scanline[i++ * 4 + k] значение value
6870         Иначе
6872           Если (count > nleft)
6872             Вызывает STBI_FREE(hdr_data)
6872             Вызывает STBI_FREE(scanline)
6872             Возвращает stbi__errpf("corrupt", "bad RLE data in HDR")
6873           Цикл — for (z = 0; z < count; ++z)
6874             Записывает в scanline[i++ * 4 + k] значение stbi__get8(s)
6878     Цикл — for (i=0; i < width; ++i)
6879       Вызывает stbi__hdr_convert(hdr_data+(j*width + i)*req_comp, scanline + i*4, req_comp)
6881   Если (scanline)
6882     Вызывает STBI_FREE(scanline)
6885 Возвращает hdr_data
```

<a id="sym-1838395"></a>

## stbi__hdr_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6888 · function

```
int stbi__hdr_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 6888–6930

```
6890 Объявляет — char buffer[STBI__HDR_BUFLEN];
6891 Объявляет — char *token;
6892 Объявляет — int valid = 0;
6893 Объявляет — int dummy;
6895 Если (!x)
6895   Записывает в x значение &dummy
6896 Если (!y)
6896   Записывает в y значение &dummy
6897 Если (!comp)
6897   Записывает в comp значение &dummy
6899 Если (stbi__hdr_test(s) == 0)
6900   Вызывает stbi__rewind( s )
6901   Возвращает 0
6904 Цикл — for(;;)
6905   Записывает в token значение stbi__hdr_gettoken(s,buffer)
6906   Если (token[0] == 0)
6906     Выходит из ближайшего цикла или switch — break;
6907   Если (strcmp(token, "FORMAT=32-bit_rle_rgbe") == 0)
6907     Записывает в valid значение 1
6910 Если (!valid)
6911   Вызывает stbi__rewind( s )
6912   Возвращает 0
6914 Записывает в token значение stbi__hdr_gettoken(s,buffer)
6915 Если (strncmp(token, "-Y ", 3))
6916   Вызывает stbi__rewind( s )
6917   Возвращает 0
6919 Обновляет token операцией += с 3
6920 Записывает в *y значение (int) strtol(token, &token, 10)
6921 Цикл с условием — while (*token == ' ')
6921   Операция — ++token
6922 Если (strncmp(token, "+X ", 3))
6923   Вызывает stbi__rewind( s )
6924   Возвращает 0
6926 Обновляет token операцией += с 3
6927 Записывает в *x значение (int) strtol(token, NULL, 10)
6928 Записывает в *comp значение 3
6929 Возвращает 1
```

<a id="sym-1838396"></a>

## stbi__bmp_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6934 · function

```
int stbi__bmp_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 6934–6953

```
6936 Объявляет — void *p;
6937 Объявляет — stbi__bmp_data info;
6939 Записывает в info.all_a значение 255
6940 Записывает в p значение stbi__bmp_parse_header(s, &info)
6941 Вызывает stbi__rewind( s )
6942 Если (p == NULL)
6943   Возвращает 0
6944 Если (x)
6944   Записывает в *x значение s->img_x
6945 Если (y)
6945   Записывает в *y значение s->img_y
6946 Если (comp)
6947   Если (info.bpp == 24 && info.ma == 0xff000000)
6948     Записывает в *comp значение 3
6949   Иначе
6950     Записывает в *comp значение info.ma ? 4 : 3
6952 Возвращает 1
```

<a id="sym-1838397"></a>

## stbi__psd_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6957 · function

```
int stbi__psd_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 6957–6990

```
6959 Объявляет — int channelCount, dummy, depth;
6960 Если (!x)
6960   Записывает в x значение &dummy
6961 Если (!y)
6961   Записывает в y значение &dummy
6962 Если (!comp)
6962   Записывает в comp значение &dummy
6963 Если (stbi__get32be(s) != 0x38425053)
6964   Вызывает stbi__rewind( s )
6965   Возвращает 0
6967 Если (stbi__get16be(s) != 1)
6968   Вызывает stbi__rewind( s )
6969   Возвращает 0
6971 Вызывает stbi__skip(s, 6)
6972 Записывает в channelCount значение stbi__get16be(s)
6973 Если (channelCount < 0 || channelCount > 16)
6974   Вызывает stbi__rewind( s )
6975   Возвращает 0
6977 Записывает в *y значение stbi__get32be(s)
6978 Записывает в *x значение stbi__get32be(s)
6979 Записывает в depth значение stbi__get16be(s)
6980 Если (depth != 8 && depth != 16)
6981   Вызывает stbi__rewind( s )
6982   Возвращает 0
6984 Если (stbi__get16be(s) != 3)
6985   Вызывает stbi__rewind( s )
6986   Возвращает 0
6988 Записывает в *comp значение 4
6989 Возвращает 1
```

<a id="sym-1838398"></a>

## stbi__psd_is16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 6992 · function

```
int stbi__psd_is16(stbi__context * s)
```

AST · строки 6992–7017

```
6994 Объявляет — int channelCount, depth;
6995 Если (stbi__get32be(s) != 0x38425053)
6996   Вызывает stbi__rewind( s )
6997   Возвращает 0
6999 Если (stbi__get16be(s) != 1)
7000   Вызывает stbi__rewind( s )
7001   Возвращает 0
7003 Вызывает stbi__skip(s, 6)
7004 Записывает в channelCount значение stbi__get16be(s)
7005 Если (channelCount < 0 || channelCount > 16)
7006   Вызывает stbi__rewind( s )
7007   Возвращает 0
7009 Операция — (void) stbi__get32be(s)
7010 Операция — (void) stbi__get32be(s)
7011 Записывает в depth значение stbi__get16be(s)
7012 Если (depth != 16)
7013   Вызывает stbi__rewind( s )
7014   Возвращает 0
7016 Возвращает 1
```

<a id="sym-1838399"></a>

## stbi__pic_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7021 · function

```
int stbi__pic_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7021–7076

```
7023 Объявляет — int act_comp=0,num_packets=0,chained,dummy;
7024 Объявляет — stbi__pic_packet packets[10];
7026 Если (!x)
7026   Записывает в x значение &dummy
7027 Если (!y)
7027   Записывает в y значение &dummy
7028 Если (!comp)
7028   Записывает в comp значение &dummy
7030 Если (!stbi__pic_is4(s,"\x53\x80\xF6\x34"))
7031   Вызывает stbi__rewind(s)
7032   Возвращает 0
7035 Вызывает stbi__skip(s, 88)
7037 Записывает в *x значение stbi__get16be(s)
7038 Записывает в *y значение stbi__get16be(s)
7039 Если (stbi__at_eof(s))
7040   Вызывает stbi__rewind( s)
7041   Возвращает 0
7043 Если ( (*x) != 0 && (1 << 28) / (*x) < (*y))
7044   Вызывает stbi__rewind( s )
7045   Возвращает 0
7048 Вызывает stbi__skip(s, 8)
7050 Тело цикла — do
7051   Объявляет — stbi__pic_packet *packet;
7053   Если (num_packets==sizeof(packets)/sizeof(packets[0]))
7054     Возвращает 0
7056   Записывает в packet значение &packets[num_packets++]
7057   Записывает в chained значение stbi__get8(s)
7058   Записывает в packet->size значение stbi__get8(s)
7059   Записывает в packet->type значение stbi__get8(s)
7060   Записывает в packet->channel значение stbi__get8(s)
7061   Обновляет act_comp операцией |= с packet->channel
7063   Если (stbi__at_eof(s))
7064     Вызывает stbi__rewind( s )
7065     Возвращает 0
7067   Если (packet->size != 8)
7068     Вызывает stbi__rewind( s )
7069     Возвращает 0
7050 Условие продолжения — (chained)
7073 Записывает в *comp значение (act_comp & 0x10 ? 4 : 3)
7075 Возвращает 1
```

<a id="sym-1838400"></a>

## stbi__pnm_test

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7093 · function

```
int stbi__pnm_test(stbi__context * s)
```

AST · строки 7093–7103

```
7095 Объявляет — char p, t;
7096 Записывает в p значение (char) stbi__get8(s)
7097 Записывает в t значение (char) stbi__get8(s)
7098 Если (p != 'P' || (t != '5' && t != '6'))
7099   Вызывает stbi__rewind( s )
7100   Возвращает 0
7102 Возвращает 1
```

<a id="sym-1838401"></a>

## stbi__pnm_load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7105 · function

```
void * stbi__pnm_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 7105–7129

```
7107 Объявляет — stbi_uc *out;
7108 Вызывает STBI_NOTUSED(ri)
7110 Если (!stbi__pnm_info(s, (int *)&s->img_x, (int *)&s->img_y, (int *)&s->img_n))
7111   Возвращает 0
7113 Записывает в *x значение s->img_x
7114 Записывает в *y значение s->img_y
7115 Если (comp)
7115   Записывает в *comp значение s->img_n
7117 Если (!stbi__mad3sizes_valid(s->img_n, s->img_x, s->img_y, 0))
7118   Возвращает stbi__errpuc("too large", "PNM too large")
7120 Записывает в out значение (stbi_uc *) stbi__malloc_mad3(s->img_n, s->img_x, s->img_y, 0)
7121 Если (!out)
7121   Возвращает stbi__errpuc("outofmem", "Out of memory")
7122 Вызывает stbi__getn(s, out, s->img_n * s->img_x * s->img_y)
7124 Если (req_comp && req_comp != s->img_n)
7125   Записывает в out значение stbi__convert_format(out, s->img_n, req_comp, s->img_x, s->img_y)
7126   Если (out == NULL)
7126     Возвращает out
7128 Возвращает out
```

<a id="sym-1838402"></a>

## stbi__pnm_isspace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7131 · function

```
int stbi__pnm_isspace(char c)
```

AST · строки 7131–7134

```
7133 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\v' || c == '\f' || c == '\r'
```

<a id="sym-1838403"></a>

## stbi__pnm_skip_whitespace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7136 · function

```
void stbi__pnm_skip_whitespace(stbi__context * s,char * c)
```

AST · строки 7136–7148

```
7138 Цикл — for (;;)
7139   Цикл с условием — while (!stbi__at_eof(s) && stbi__pnm_isspace(*c))
7140     Записывает в *c значение (char) stbi__get8(s)
7142   Если (stbi__at_eof(s) || *c != '#')
7143     Выходит из ближайшего цикла или switch — break;
7145   Цикл с условием — while (!stbi__at_eof(s) && *c != '\n' && *c != '\r' )
7146     Записывает в *c значение (char) stbi__get8(s)
```

<a id="sym-1838404"></a>

## stbi__pnm_isdigit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7150 · function

```
int stbi__pnm_isdigit(char c)
```

AST · строки 7150–7153

```
7152 Возвращает c >= '0' && c <= '9'
```

<a id="sym-1838405"></a>

## stbi__pnm_getinteger

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7155 · function

```
int stbi__pnm_getinteger(stbi__context * s,char * c)
```

AST · строки 7155–7165

```
7157 Объявляет — int value = 0;
7159 Цикл с условием — while (!stbi__at_eof(s) && stbi__pnm_isdigit(*c))
7160   Записывает в value значение value*10 + (*c - '0')
7161   Записывает в *c значение (char) stbi__get8(s)
7164 Возвращает value
```

<a id="sym-1838406"></a>

## stbi__pnm_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7167 · function

```
int stbi__pnm_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7167–7203

```
7169 Объявляет — int maxv, dummy;
7170 Объявляет — char c, p, t;
7172 Если (!x)
7172   Записывает в x значение &dummy
7173 Если (!y)
7173   Записывает в y значение &dummy
7174 Если (!comp)
7174   Записывает в comp значение &dummy
7176 Вызывает stbi__rewind(s)
7179 Записывает в p значение (char) stbi__get8(s)
7180 Записывает в t значение (char) stbi__get8(s)
7181 Если (p != 'P' || (t != '5' && t != '6'))
7182   Вызывает stbi__rewind(s)
7183   Возвращает 0
7186 Записывает в *comp значение (t == '6') ? 3 : 1
7188 Записывает в c значение (char) stbi__get8(s)
7189 Вызывает stbi__pnm_skip_whitespace(s, &c)
7191 Записывает в *x значение stbi__pnm_getinteger(s, &c)
7192 Вызывает stbi__pnm_skip_whitespace(s, &c)
7194 Записывает в *y значение stbi__pnm_getinteger(s, &c)
7195 Вызывает stbi__pnm_skip_whitespace(s, &c)
7197 Записывает в maxv значение stbi__pnm_getinteger(s, &c)
7199 Если (maxv > 255)
7200   Возвращает stbi__err("max value > 255", "PPM image not 8-bit")
7201 Иначе
7202   Возвращает 1
```

<a id="sym-1838407"></a>

## stbi__info_main

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7206 · function

```
int stbi__info_main(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7206–7246

```
7208 Ветка препроцессора — #ifndef STBI_NO_JPEG
7209   Если (stbi__jpeg_info(s, x, y, comp))
7209     Возвращает 1
7212 Ветка препроцессора — #ifndef STBI_NO_PNG
7213   Если (stbi__png_info(s, x, y, comp))
7213     Возвращает 1
7216 Ветка препроцессора — #ifndef STBI_NO_GIF
7217   Если (stbi__gif_info(s, x, y, comp))
7217     Возвращает 1
7220 Ветка препроцессора — #ifndef STBI_NO_BMP
7221   Если (stbi__bmp_info(s, x, y, comp))
7221     Возвращает 1
7224 Ветка препроцессора — #ifndef STBI_NO_PSD
7225   Если (stbi__psd_info(s, x, y, comp))
7225     Возвращает 1
7228 Ветка препроцессора — #ifndef STBI_NO_PIC
7229   Если (stbi__pic_info(s, x, y, comp))
7229     Возвращает 1
7232 Ветка препроцессора — #ifndef STBI_NO_PNM
7233   Если (stbi__pnm_info(s, x, y, comp))
7233     Возвращает 1
7236 Ветка препроцессора — #ifndef STBI_NO_HDR
7237   Если (stbi__hdr_info(s, x, y, comp))
7237     Возвращает 1
7241 Ветка препроцессора — #ifndef STBI_NO_TGA
7242   Если (stbi__tga_info(s, x, y, comp))
7243     Возвращает 1
7245 Возвращает stbi__err("unknown image type", "Image not of any known type, or corrupt")
```

<a id="sym-1838408"></a>

## stbi__is_16_main

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7248 · function

```
int stbi__is_16_main(stbi__context * s)
```

AST · строки 7248–7259

```
7250 Ветка препроцессора — #ifndef STBI_NO_PNG
7251   Если (stbi__png_is16(s))
7251     Возвращает 1
7254 Ветка препроцессора — #ifndef STBI_NO_PSD
7255   Если (stbi__psd_is16(s))
7255     Возвращает 1
7258 Возвращает 0
```

<a id="sym-1838409"></a>

## stbi_info

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7262 · function

```
STBIDEF int stbi_info(char const * filename,int * x,int * y,int * comp)
```

AST · строки 7262–7270

```
7264 Объявляет — FILE *f = stbi__fopen(filename, "rb");
7265 Объявляет — int result;
7266 Если (!f)
7266   Возвращает stbi__err("can't fopen", "Unable to open file")
7267 Записывает в result значение stbi_info_from_file(f, x, y, comp)
7268 Вызывает fclose(f)
7269 Возвращает result
```

<a id="sym-1838410"></a>

## stbi_info_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7272 · function

```
STBIDEF int stbi_info_from_file(FILE * f,int * x,int * y,int * comp)
```

AST · строки 7272–7281

```
7274 Объявляет — int r;
7275 Объявляет — stbi__context s;
7276 Объявляет — long pos = ftell(f);
7277 Вызывает stbi__start_file(&s, f)
7278 Записывает в r значение stbi__info_main(&s,x,y,comp)
7279 Вызывает fseek(f,pos,SEEK_SET)
7280 Возвращает r
```

<a id="sym-1838411"></a>

## stbi_is_16_bit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7283 · function

```
STBIDEF int stbi_is_16_bit(char const * filename)
```

AST · строки 7283–7291

```
7285 Объявляет — FILE *f = stbi__fopen(filename, "rb");
7286 Объявляет — int result;
7287 Если (!f)
7287   Возвращает stbi__err("can't fopen", "Unable to open file")
7288 Записывает в result значение stbi_is_16_bit_from_file(f)
7289 Вызывает fclose(f)
7290 Возвращает result
```

<a id="sym-1838412"></a>

## stbi_is_16_bit_from_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7293 · function

```
STBIDEF int stbi_is_16_bit_from_file(FILE * f)
```

AST · строки 7293–7302

```
7295 Объявляет — int r;
7296 Объявляет — stbi__context s;
7297 Объявляет — long pos = ftell(f);
7298 Вызывает stbi__start_file(&s, f)
7299 Записывает в r значение stbi__is_16_main(&s)
7300 Вызывает fseek(f,pos,SEEK_SET)
7301 Возвращает r
```

<a id="sym-1838413"></a>

## stbi_info_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7305 · function

```
STBIDEF int stbi_info_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp)
```

AST · строки 7305–7310

```
7307 Объявляет — stbi__context s;
7308 Вызывает stbi__start_mem(&s,buffer,len)
7309 Возвращает stbi__info_main(&s,x,y,comp)
```

<a id="sym-1838414"></a>

## stbi_info_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7312 · function

```
STBIDEF int stbi_info_from_callbacks(stbi_io_callbacks const * c,void * user,int * x,int * y,int * comp)
```

AST · строки 7312–7317

```
7314 Объявляет — stbi__context s;
7315 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) c, user)
7316 Возвращает stbi__info_main(&s,x,y,comp)
```

<a id="sym-1838415"></a>

## stbi_is_16_bit_from_memory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7319 · function

```
STBIDEF int stbi_is_16_bit_from_memory(stbi_uc const * buffer,int len)
```

AST · строки 7319–7324

```
7321 Объявляет — stbi__context s;
7322 Вызывает stbi__start_mem(&s,buffer,len)
7323 Возвращает stbi__is_16_main(&s)
```

<a id="sym-1838416"></a>

## stbi_is_16_bit_from_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image.h, строка 7326 · function

```
STBIDEF int stbi_is_16_bit_from_callbacks(stbi_io_callbacks const * c,void * user)
```

AST · строки 7326–7331

```
7328 Объявляет — stbi__context s;
7329 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) c, user)
7330 Возвращает stbi__is_16_main(&s)
```

<a id="sym-1838417"></a>

## stbi_write_png

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 175 · prototype

```
STBIWDEF int stbi_write_png(char const * filename,int w,int h,int comp,const void * data,int stride_in_bytes)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838469)

<a id="sym-1838418"></a>

## stbi_write_bmp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 176 · prototype

```
STBIWDEF int stbi_write_bmp(char const * filename,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838447)

<a id="sym-1838419"></a>

## stbi_write_tga

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 177 · prototype

```
STBIWDEF int stbi_write_tga(char const * filename,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838450)

<a id="sym-1838420"></a>

## stbi_write_hdr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 178 · prototype

```
STBIWDEF int stbi_write_hdr(char const * filename,int w,int h,int comp,const float * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838457)

<a id="sym-1838421"></a>

## stbi_write_jpg

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 179 · prototype

```
STBIWDEF int stbi_write_jpg(char const * filename,int x,int y,int comp,const void * data,int quality)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838477)

<a id="sym-1838422"></a>

## stbiw_convert_wchar_to_utf8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 182 · prototype

```
STBIWDEF int stbiw_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838434)

<a id="sym-1838423"></a>

## stbi_write_png_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 188 · prototype

```
STBIWDEF int stbi_write_png_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const void * data,int stride_in_bytes)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838470)

<a id="sym-1838424"></a>

## stbi_write_bmp_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 189 · prototype

```
STBIWDEF int stbi_write_bmp_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838446)

<a id="sym-1838425"></a>

## stbi_write_tga_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 190 · prototype

```
STBIWDEF int stbi_write_tga_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838449)

<a id="sym-1838426"></a>

## stbi_write_hdr_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 191 · prototype

```
STBIWDEF int stbi_write_hdr_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const float * data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838456)

<a id="sym-1838427"></a>

## stbi_write_jpg_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 192 · prototype

```
STBIWDEF int stbi_write_jpg_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data,int quality)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838476)

<a id="sym-1838428"></a>

## stbi_flip_vertically_on_write

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 194 · prototype

```
STBIWDEF void stbi_flip_vertically_on_write(int flip_boolean)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838429)

<a id="sym-1838429"></a>

## stbi_flip_vertically_on_write

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 261 · function

```
STBIWDEF void stbi_flip_vertically_on_write(int flag)
```

Выполняет присваивание stbi__flip_vertically_on_write из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в stbi__flip_vertically_on_write значение flag
```

<a id="sym-1838430"></a>

## stbi__start_write_callbacks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 273 · function

```
void stbi__start_write_callbacks(stbi__write_context * s,stbi_write_func * c,void * context)
```

AST · строки 273–277

```
275 Записывает в s->func значение c
276 Записывает в s->context значение context
```

<a id="sym-1838431"></a>

## stbi__stdio_write

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 281 · function

```
void stbi__stdio_write(void * context,void * data,int size)
```

AST · строки 281–284

```
283 Вызывает fwrite(data,1,size,(FILE*) context)
```

<a id="sym-1838432"></a>

## MultiByteToWideChar

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 292 · prototype

```
STBIW_EXTERN int __stdcall MultiByteToWideChar(unsigned int cp,unsigned long flags,const char * str,int cbmb,wchar_t * widestr,int cchwide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838433"></a>

## WideCharToMultiByte

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 293 · prototype

```
STBIW_EXTERN int __stdcall WideCharToMultiByte(unsigned int cp,unsigned long flags,const wchar_t * widestr,int cchwide,char * str,int cbmb,const char * defchar,int * used_default)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1189](symbols-1839.md#sym-1838238) · [строка 297](symbols-1839.md#sym-1838434)

<a id="sym-1838434"></a>

## stbiw_convert_wchar_to_utf8

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 295 · function

```
STBIWDEF int stbiw_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

AST · строки 295–298

```
297 Возвращает WideCharToMultiByte(65001 /* UTF8 */, 0, input, -1, buffer, (int) bufferlen, NULL, NULL)
```

<a id="sym-1838435"></a>

## stbiw__fopen

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 301 · function

```
FILE * stbiw__fopen(char const * filename,char const * mode)
```

AST · строки 301–327

```
303 Объявляет — FILE *f;
304 Ветка препроцессора — #if defined(_MSC_VER) && defined(STBI_WINDOWS_UTF8)
305   Объявляет — wchar_t wMode[64];
306   Объявляет — wchar_t wFilename[1024];
307   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, filename, -1, wFilename, sizeof(wFilename)))
308     Возвращает 0
310   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, mode, -1, wMode, sizeof(wMode)))
311     Возвращает 0
313   Ветка препроцессора — #if _MSC_VER >= 1400
314     Если (0 != _wfopen_s(&f, wFilename, wMode))
315       Записывает в f значение 0
316     Ветка препроцессора — #else
317       Записывает в f значение _wfopen(wFilename, wMode)
320   Ветка препроцессора — #elif defined(_MSC_VER) && _MSC_VER >= 1400
321     Если (0 != fopen_s(&f, filename, mode))
322       Записывает в f значение 0
323     Ветка препроцессора — #else
324       Записывает в f значение fopen(filename, mode)
326 Возвращает f
```

<a id="sym-1838436"></a>

## stbi__start_write_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 329 · function

```
int stbi__start_write_file(stbi__write_context * s,const char * filename)
```

AST · строки 329–334

```
331 Объявляет — FILE *f = stbiw__fopen(filename, "wb");
332 Вызывает stbi__start_write_callbacks(s, stbi__stdio_write, (void *) f)
333 Возвращает f != NULL
```

<a id="sym-1838437"></a>

## stbi__end_write_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 336 · function

```
void stbi__end_write_file(stbi__write_context * s)
```

AST · строки 336–339

```
338 Вызывает fclose((FILE *)s->context)
```

<a id="sym-1838438"></a>

## stbiw__writefv

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 346 · function

```
void stbiw__writefv(stbi__write_context * s,const char * fmt,va_list v)
```

AST с фрагментами · строки 346–373

```
348 Цикл с условием — while (*fmt)
349   Выбор ветви — switch (*fmt++)
350     Ветка ' '
350       Выходит из ближайшего цикла или switch — break;
351     Ветка '1'
351       Объявляет — unsigned char x = STBIW_UCHAR(va_arg(v, int));
352       Вызывает s->func(s->context,&x,1)
353       Выходит из ближайшего цикла или switch — break;
354     Ветка '2'
354       Объявляет — int x = va_arg(v,int);
355       Объявляет — unsigned char b[2];
356       Записывает в b[0] значение STBIW_UCHAR(x)
357       Записывает в b[1] значение STBIW_UCHAR(x>>8)
358       Вызывает s->func(s->context,b,2)
359       Выходит из ближайшего цикла или switch — break;
360     Ветка '4'
360       Объявляет — stbiw_uint32 x = va_arg(v,int);
361       Объявляет — unsigned char b[4];
362       Записывает в b[0] значение STBIW_UCHAR(x)
363       Записывает в b[1] значение STBIW_UCHAR(x>>8)
364       Записывает в b[2] значение STBIW_UCHAR(x>>16)
365       Записывает в b[3] значение STBIW_UCHAR(x>>24)
366       Вызывает s->func(s->context,b,4)
367       Выходит из ближайшего цикла или switch — break;
368     Ветка default
369       Вызывает STBIW_ASSERT(0)
370       Завершает вызов без значения
```

<a id="sym-1838439"></a>

## stbiw__writef

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 375 · function

```
void stbiw__writef(stbi__write_context * s,const char * fmt,...)
```

AST · строки 375–381

```
377 Объявляет — va_list v;
378 Вызывает va_start(v, fmt)
379 Вызывает stbiw__writefv(s, fmt, v)
380 Вызывает va_end(v)
```

<a id="sym-1838440"></a>

## stbiw__putc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 383 · function

```
void stbiw__putc(stbi__write_context * s,unsigned char c)
```

Передаёт управление s->func с аргументами s->context, &c, 1. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает s->func(s->context, &c, 1)
```

<a id="sym-1838441"></a>

## stbiw__write3

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 388 · function

```
void stbiw__write3(stbi__write_context * s,unsigned char a,unsigned char b,unsigned char c)
```

AST · строки 388–393

```
390 Объявляет — unsigned char arr[3];
391 Записывает в arr[0] значение a
391 Записывает в arr[1] значение b
391 Записывает в arr[2] значение c
392 Вызывает s->func(s->context, arr, 3)
```

<a id="sym-1838442"></a>

## stbiw__write_pixel

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 395 · function

```
void stbiw__write_pixel(stbi__write_context * s,int rgb_dir,int comp,int write_alpha,int expand_mono,unsigned char * d)
```

AST · строки 395–426

```
397 Объявляет — unsigned char bg[3] = { 255, 0, 255}, px[3];
398 Объявляет — int k;
400 Если (write_alpha < 0)
401   Вызывает s->func(s->context, &d[comp - 1], 1)
403 Выбор ветви — switch (comp)
404   Ветка 2
405   Ветка 1
406     Если (expand_mono)
407       Вызывает stbiw__write3(s, d[0], d[0], d[0])
408     Иначе
409       Вызывает s->func(s->context, d, 1)
410     Выходит из ближайшего цикла или switch — break;
411   Ветка 4
412     Если (!write_alpha)
414       Цикл — for (k = 0; k < 3; ++k)
415         Записывает в px[k] значение bg[k] + ((d[k] - bg[k]) * d[3]) / 255
416       Вызывает stbiw__write3(s, px[1 - rgb_dir], px[1], px[1 + rgb_dir])
417       Выходит из ближайшего цикла или switch — break;
420   Ветка 3
421     Вызывает stbiw__write3(s, d[1 - rgb_dir], d[1], d[1 + rgb_dir])
422     Выходит из ближайшего цикла или switch — break;
424 Если (write_alpha > 0)
425   Вызывает s->func(s->context, &d[comp - 1], 1)
```

<a id="sym-1838443"></a>

## stbiw__write_pixels

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 428 · function

```
void stbiw__write_pixels(stbi__write_context * s,int rgb_dir,int vdir,int x,int y,int comp,void * data,int write_alpha,int scanline_pad,int expand_mono)
```

AST · строки 428–452

```
430 Объявляет — stbiw_uint32 zero = 0;
431 Объявляет — int i,j, j_end;
433 Если (y <= 0)
434   Завершает вызов без значения
436 Если (stbi__flip_vertically_on_write)
437   Обновляет vdir операцией *= с -1
439 Если (vdir < 0)
440   Записывает в j_end значение -1
440   Записывает в j значение y-1
441 Иначе
442   Записывает в j_end значение y
442   Записывает в j значение 0
445 Цикл — for (; j != j_end; j += vdir)
446   Цикл — for (i=0; i < x; ++i)
447     Объявляет — unsigned char *d = (unsigned char *) data + (j*x+i)*comp;
448     Вызывает stbiw__write_pixel(s, rgb_dir, comp, write_alpha, expand_mono, d)
450   Вызывает s->func(s->context, &zero, scanline_pad)
```

<a id="sym-1838444"></a>

## stbiw__outfile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 454 · function

```
int stbiw__outfile(stbi__write_context * s,int rgb_dir,int vdir,int x,int y,int comp,int expand_mono,void * data,int alpha,int pad,const char * fmt,...)
```

AST · строки 454–466

```
456 Если (y < 0 || x < 0)
457   Возвращает 0
458 Иначе
459   Объявляет — va_list v;
460   Вызывает va_start(v, fmt)
461   Вызывает stbiw__writefv(s, fmt, v)
462   Вызывает va_end(v)
463   Вызывает stbiw__write_pixels(s,rgb_dir,vdir,x,y,comp,data,alpha,pad, expand_mono)
464   Возвращает 1
```

<a id="sym-1838445"></a>

## stbi_write_bmp_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 468 · function

```
int stbi_write_bmp_core(stbi__write_context * s,int x,int y,int comp,const void * data)
```

AST · строки 468–475

```
470 Объявляет — int pad = (-x*3) & 3;
471 Возвращает stbiw__outfile(s,-1,-1,x,y,comp,1,(void *) data,0,pad, "11 4 22 4" "4 44 22 444444", 'B', 'M', 14+40+(x*3+pad)*y, 0,0, 14+40, // file header 40, x,y, 1,24, 0,0,0,0,0,0)
```

<a id="sym-1838446"></a>

## stbi_write_bmp_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 477 · function

```
STBIWDEF int stbi_write_bmp_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data)
```

AST · строки 477–482

```
479 Объявляет — stbi__write_context s;
480 Вызывает stbi__start_write_callbacks(&s, func, context)
481 Возвращает stbi_write_bmp_core(&s, x, y, comp, data)
```

<a id="sym-1838447"></a>

## stbi_write_bmp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 485 · function

```
STBIWDEF int stbi_write_bmp(char const * filename,int x,int y,int comp,const void * data)
```

AST · строки 485–494

```
487 Объявляет — stbi__write_context s;
488 Если (stbi__start_write_file(&s,filename))
489   Объявляет — int r = stbi_write_bmp_core(&s, x, y, comp, data);
490   Вызывает stbi__end_write_file(&s)
491   Возвращает r
492 Иначе
493   Возвращает 0
```

<a id="sym-1838448"></a>

## stbi_write_tga_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 497 · function

```
int stbi_write_tga_core(stbi__write_context * s,int x,int y,int comp,void * data)
```

AST · строки 497–573

```
499 Объявляет — int has_alpha = (comp == 2 || comp == 4);
500 Объявляет — int colorbytes = has_alpha ? comp-1 : comp;
501 Объявляет — int format = colorbytes < 2 ? 3 : 2;
503 Если (y < 0 || x < 0)
504   Возвращает 0
506 Если (!stbi_write_tga_with_rle)
507   Возвращает stbiw__outfile(s, -1, -1, x, y, comp, 0, (void *) data, has_alpha, 0, "111 221 2222 11", 0, 0, format, 0, 0, 0, 0, 0, x, y, (colorbytes + has_alpha) * 8, has_alpha * 8)
509 Иначе
510   Объявляет — int i,j,k;
511   Объявляет — int jend, jdir;
513   Вызывает stbiw__writef(s, "111 221 2222 11", 0,0,format+8, 0,0,0, 0,0,x,y, (colorbytes + has_alpha) * 8, has_alpha * 8)
515   Если (stbi__flip_vertically_on_write)
516     Записывает в j значение 0
517     Записывает в jend значение y
518     Записывает в jdir значение 1
519   Иначе
520     Записывает в j значение y-1
521     Записывает в jend значение -1
522     Записывает в jdir значение -1
524   Цикл — for (; j != jend; j += jdir)
525     Объявляет — unsigned char *row = (unsigned char *) data + j * x * comp;
526     Объявляет — int len;
528     Цикл — for (i = 0; i < x; i += len)
529       Объявляет — unsigned char *begin = row + i * comp;
530       Объявляет — int diff = 1;
531       Записывает в len значение 1
533       Если (i < x - 1)
534         Операция — ++len
535         Записывает в diff значение memcmp(begin, row + (i + 1) * comp, comp)
536         Если (diff)
537           Объявляет — const unsigned char *prev = begin;
538           Цикл — for (k = i + 2; k < x && len < 128; ++k)
539             Если (memcmp(prev, row + k * comp, comp))
540               Обновляет prev операцией += с comp
541               Операция — ++len
542             Иначе
543               Операция — --len
544               Выходит из ближайшего цикла или switch — break;
547         Иначе
548           Цикл — for (k = i + 2; k < x && len < 128; ++k)
549             Если (!memcmp(begin, row + k * comp, comp))
550               Операция — ++len
551             Иначе
552               Выходит из ближайшего цикла или switch — break;
558       Если (diff)
559         Объявляет — unsigned char header = STBIW_UCHAR(len - 1);
560         Вызывает s->func(s->context, &header, 1)
561         Цикл — for (k = 0; k < len; ++k)
562           Вызывает stbiw__write_pixel(s, -1, comp, has_alpha, 0, begin + k * comp)
564       Иначе
565         Объявляет — unsigned char header = STBIW_UCHAR(len - 129);
566         Вызывает s->func(s->context, &header, 1)
567         Вызывает stbiw__write_pixel(s, -1, comp, has_alpha, 0, begin)
572 Возвращает 1
```

<a id="sym-1838449"></a>

## stbi_write_tga_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 575 · function

```
STBIWDEF int stbi_write_tga_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data)
```

AST · строки 575–580

```
577 Объявляет — stbi__write_context s;
578 Вызывает stbi__start_write_callbacks(&s, func, context)
579 Возвращает stbi_write_tga_core(&s, x, y, comp, (void *) data)
```

<a id="sym-1838450"></a>

## stbi_write_tga

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 583 · function

```
STBIWDEF int stbi_write_tga(char const * filename,int x,int y,int comp,const void * data)
```

AST · строки 583–592

```
585 Объявляет — stbi__write_context s;
586 Если (stbi__start_write_file(&s,filename))
587   Объявляет — int r = stbi_write_tga_core(&s, x, y, comp, (void *) data);
588   Вызывает stbi__end_write_file(&s)
589   Возвращает r
590 Иначе
591   Возвращает 0
```

<a id="sym-1838451"></a>

## stbiw__linear_to_rgbe

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 601 · function

```
void stbiw__linear_to_rgbe(unsigned char * rgbe,float * linear)
```

AST · строки 601–616

```
603 Объявляет — int exponent;
604 Объявляет — float maxcomp = stbiw__max(linear[0], stbiw__max(linear[1], linear[2]));
606 Если (maxcomp < 1e-32f)
607   Записывает в rgbe[0] значение rgbe[1] = rgbe[2] = rgbe[3] = 0
608 Иначе
609   Объявляет — float normalize = (float) frexp(maxcomp, &exponent) * 256.0f/maxcomp;
611   Записывает в rgbe[0] значение (unsigned char)(linear[0] * normalize)
612   Записывает в rgbe[1] значение (unsigned char)(linear[1] * normalize)
613   Записывает в rgbe[2] значение (unsigned char)(linear[2] * normalize)
614   Записывает в rgbe[3] значение (unsigned char)(exponent + 128)
```

<a id="sym-1838452"></a>

## stbiw__write_run_data

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 618 · function

```
void stbiw__write_run_data(stbi__write_context * s,int length,unsigned char databyte)
```

AST · строки 618–624

```
620 Объявляет — unsigned char lengthbyte = STBIW_UCHAR(length+128);
621 Вызывает STBIW_ASSERT(length+128 <= 255)
622 Вызывает s->func(s->context, &lengthbyte, 1)
623 Вызывает s->func(s->context, &databyte, 1)
```

<a id="sym-1838453"></a>

## stbiw__write_dump_data

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 626 · function

```
void stbiw__write_dump_data(stbi__write_context * s,int length,unsigned char * data)
```

AST · строки 626–632

```
628 Объявляет — unsigned char lengthbyte = STBIW_UCHAR(length);
629 Вызывает STBIW_ASSERT(length <= 128)
630 Вызывает s->func(s->context, &lengthbyte, 1)
631 Вызывает s->func(s->context, data, length)
```

<a id="sym-1838454"></a>

## stbiw__write_hdr_scanline

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 634 · function

```
void stbiw__write_hdr_scanline(stbi__write_context * s,int width,int ncomp,unsigned char * scratch,float * scanline)
```

AST · строки 634–721

```
636 Объявляет — unsigned char scanlineheader[4] = { 2, 2, 0, 0 };
637 Объявляет — unsigned char rgbe[4];
638 Объявляет — float linear[3];
639 Объявляет — int x;
641 Записывает в scanlineheader[2] значение (width&0xff00)>>8
642 Записывает в scanlineheader[3] значение (width&0x00ff)
645 Если (width < 8 || width >= 32768)
646   Цикл — for (x=0; x < width; x++)
647     Выбор ветви — switch (ncomp)
648       Ветка 4
649       Ветка 3
649         Записывает в linear[2] значение scanline[x*ncomp + 2]
650         Записывает в linear[1] значение scanline[x*ncomp + 1]
651         Записывает в linear[0] значение scanline[x*ncomp + 0]
652         Выходит из ближайшего цикла или switch — break;
653       Ветка default
654         Записывает в linear[0] значение linear[1] = linear[2] = scanline[x*ncomp + 0]
655         Выходит из ближайшего цикла или switch — break;
657     Вызывает stbiw__linear_to_rgbe(rgbe, linear)
658     Вызывает s->func(s->context, rgbe, 4)
660 Иначе
661   Объявляет — int c,r;
663   Цикл — for (x=0; x < width; x++)
664     Выбор ветви — switch(ncomp)
665       Ветка 4
666       Ветка 3
666         Записывает в linear[2] значение scanline[x*ncomp + 2]
667         Записывает в linear[1] значение scanline[x*ncomp + 1]
668         Записывает в linear[0] значение scanline[x*ncomp + 0]
669         Выходит из ближайшего цикла или switch — break;
670       Ветка default
671         Записывает в linear[0] значение linear[1] = linear[2] = scanline[x*ncomp + 0]
672         Выходит из ближайшего цикла или switch — break;
674     Вызывает stbiw__linear_to_rgbe(rgbe, linear)
675     Записывает в scratch[x + width*0] значение rgbe[0]
676     Записывает в scratch[x + width*1] значение rgbe[1]
677     Записывает в scratch[x + width*2] значение rgbe[2]
678     Записывает в scratch[x + width*3] значение rgbe[3]
681   Вызывает s->func(s->context, scanlineheader, 4)
684   Цикл — for (c=0; c < 4; c++)
685     Объявляет — unsigned char *comp = &scratch[width*c];
687     Записывает в x значение 0
688     Цикл с условием — while (x < width)
690       Записывает в r значение x
691       Цикл с условием — while (r+2 < width)
692         Если (comp[r] == comp[r+1] && comp[r] == comp[r+2])
693           Выходит из ближайшего цикла или switch — break;
694         Операция — ++r
696       Если (r+2 >= width)
697         Записывает в r значение width
699       Цикл с условием — while (x < r)
700         Объявляет — int len = r-x;
701         Если (len > 128)
701           Записывает в len значение 128
702         Вызывает stbiw__write_dump_data(s, len, &comp[x])
703         Обновляет x операцией += с len
706       Если (r+2 < width)
708         Цикл с условием — while (r < width && comp[r] == comp[x])
709           Операция — ++r
711         Цикл с условием — while (x < r)
712           Объявляет — int len = r-x;
713           Если (len > 127)
713             Записывает в len значение 127
714           Вызывает stbiw__write_run_data(s, len, comp[x])
715           Обновляет x операцией += с len
```

<a id="sym-1838455"></a>

## stbi_write_hdr_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 723 · function

```
int stbi_write_hdr_core(stbi__write_context * s,int x,int y,int comp,float * data)
```

AST · строки 723–747

```
725 Если (y <= 0 || x <= 0 || data == NULL)
726   Возвращает 0
727 Иначе
729   Объявляет — unsigned char *scratch = (unsigned char *) STBIW_MALLOC(x*4);
730   Объявляет — int i, len;
731   Объявляет — char buffer[128];
732   Объявляет — char header[] = "#?RADIANCE\n# Written by stb_image_write.h\nFORMAT=32-bit_rle_rgbe\n";
733   Вызывает s->func(s->context, header, sizeof(header)-1)
735   Ветка препроцессора — #ifdef __STDC_WANT_SECURE_LIB__
736     Записывает в len значение sprintf_s(buffer, sizeof(buffer), "EXPOSURE=          1.0000000000000\n\n-Y %d +X %d\n", y, x)
737     Ветка препроцессора — #else
738       Записывает в len значение sprintf(buffer, "EXPOSURE=          1.0000000000000\n\n-Y %d +X %d\n", y, x)
740   Вызывает s->func(s->context, buffer, len)
742   Цикл — for(i=0; i < y; i++)
743     Вызывает stbiw__write_hdr_scanline(s, x, comp, scratch, data + comp*x*(stbi__flip_vertically_on_write ? y-1-i : i))
744   Вызывает STBIW_FREE(scratch)
745   Возвращает 1
```

<a id="sym-1838456"></a>

## stbi_write_hdr_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 749 · function

```
STBIWDEF int stbi_write_hdr_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const float * data)
```

AST · строки 749–754

```
751 Объявляет — stbi__write_context s;
752 Вызывает stbi__start_write_callbacks(&s, func, context)
753 Возвращает stbi_write_hdr_core(&s, x, y, comp, (float *) data)
```

<a id="sym-1838457"></a>

## stbi_write_hdr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 757 · function

```
STBIWDEF int stbi_write_hdr(char const * filename,int x,int y,int comp,const float * data)
```

AST · строки 757–766

```
759 Объявляет — stbi__write_context s;
760 Если (stbi__start_write_file(&s,filename))
761   Объявляет — int r = stbi_write_hdr_core(&s, x, y, comp, (float *) data);
762   Вызывает stbi__end_write_file(&s)
763   Возвращает r
764 Иначе
765   Возвращает 0
```

<a id="sym-1838458"></a>

## stbiw__sbgrowf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 789 · function

```
void * stbiw__sbgrowf(void ** arr,int increment,int itemsize)
```

AST · строки 789–800

```
791 Объявляет — int m = *arr ? 2*stbiw__sbm(*arr)+increment : increment+1;
792 Объявляет — void *p = STBIW_REALLOC_SIZED(*arr ? stbiw__sbraw(*arr) : 0, *arr ? (stbiw__sbm(*arr)*itemsize + sizeof(int)*2) : 0, itemsize * m + sizeof(int)*2);
793 Вызывает STBIW_ASSERT(p)
794 Если (p)
795   Если (!*arr)
795     Записывает в ((int *) p)[1] значение 0
796   Записывает в *arr значение (void *) ((int *) p + 2)
797   Записывает в stbiw__sbm(*arr) значение m
799 Возвращает *arr
```

<a id="sym-1838459"></a>

## stbiw__zlib_flushf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 802 · function

```
unsigned char * stbiw__zlib_flushf(unsigned char * data,unsigned int * bitbuffer,int * bitcount)
```

AST · строки 802–810

```
804 Цикл с условием — while (*bitcount >= 8)
805   Вызывает stbiw__sbpush(data, STBIW_UCHAR(*bitbuffer))
806   Обновляет *bitbuffer операцией >>= с 8
807   Обновляет *bitcount операцией -= с 8
809 Возвращает data
```

<a id="sym-1838460"></a>

## stbiw__zlib_bitrev

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 812 · function

```
int stbiw__zlib_bitrev(int code,int codebits)
```

AST · строки 812–820

```
814 Объявляет — int res=0;
815 Цикл с условием — while (codebits--)
816   Записывает в res значение (res << 1) | (code & 1)
817   Обновляет code операцией >>= с 1
819 Возвращает res
```

<a id="sym-1838461"></a>

## stbiw__zlib_countm

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 822 · function

```
unsigned int stbiw__zlib_countm(unsigned char * a,unsigned char * b,int limit)
```

AST · строки 822–828

```
824 Объявляет — int i;
825 Цикл — for (i=0; i < limit && i < 258; ++i)
826   Если (a[i] != b[i])
826     Выходит из ближайшего цикла или switch — break;
827 Возвращает i
```

<a id="sym-1838462"></a>

## stbiw__zhash

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 830 · function

```
unsigned int stbiw__zhash(unsigned char * data)
```

AST · строки 830–840

```
832 Объявляет — stbiw_uint32 hash = data[0] + (data[1] << 8) + (data[2] << 16);
833 Обновляет hash операцией ^= с hash << 3
834 Обновляет hash операцией += с hash >> 5
835 Обновляет hash операцией ^= с hash << 4
836 Обновляет hash операцией += с hash >> 17
837 Обновляет hash операцией ^= с hash << 25
838 Обновляет hash операцией += с hash >> 6
839 Возвращает hash
```

<a id="sym-1838463"></a>

## stbi_zlib_compress

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 858 · function

```
STBIWDEF unsigned char * stbi_zlib_compress(unsigned char * data,int data_len,int * out_len,int quality)
```

AST · строки 858–968

```
860 Ветка препроцессора — #ifdef STBIW_ZLIB_COMPRESS
862   Возвращает STBIW_ZLIB_COMPRESS(data, data_len, out_len, quality)
863   Ветка препроцессора — #else // use builtin
864     Объявляет — static unsigned short lengthc[] = { 3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258, 259 };
865     Объявляет — static unsigned char lengtheb[]= { 0,0,0,0,0,0,0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0 };
866     Объявляет — static unsigned short distc[] = { 1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577, 32768 };
867     Объявляет — static unsigned char disteb[] = { 0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13 };
868     Объявляет — unsigned int bitbuf=0;
869     Объявляет — int i,j, bitcount=0;
870     Объявляет — unsigned char *out = NULL;
871     Объявляет — unsigned char ***hash_table = (unsigned char***) STBIW_MALLOC(stbiw__ZHASH * sizeof(unsigned char**));
872     Если (hash_table == NULL)
873       Возвращает NULL
874     Если (quality < 5)
874       Записывает в quality значение 5
876     Вызывает stbiw__sbpush(out, 0x78)
877     Вызывает stbiw__sbpush(out, 0x5e)
878     Вызывает stbiw__zlib_add(1,1)
879     Вызывает stbiw__zlib_add(1,2)
881     Цикл — for (i=0; i < stbiw__ZHASH; ++i)
882       Записывает в hash_table[i] значение NULL
884     Записывает в i значение 0
885     Цикл с условием — while (i < data_len-3)
887       Объявляет — int h = stbiw__zhash(data+i)&(stbiw__ZHASH-1), best=3;
888       Объявляет — unsigned char *bestloc = 0;
889       Объявляет — unsigned char **hlist = hash_table[h];
890       Объявляет — int n = stbiw__sbcount(hlist);
891       Цикл — for (j=0; j < n; ++j)
892         Если (hlist[j]-data > i-32768)
893           Объявляет — int d = stbiw__zlib_countm(hlist[j], data+i, data_len-i);
894           Если (d >= best)
894             Записывает в best значение d
894             Записывает в bestloc значение hlist[j]
898       Если (hash_table[h] && stbiw__sbn(hash_table[h]) == 2*quality)
899         Вызывает STBIW_MEMMOVE(hash_table[h], hash_table[h]+quality, sizeof(hash_table[h][0])*quality)
900         Записывает в stbiw__sbn(hash_table[h]) значение quality
902       Вызывает stbiw__sbpush(hash_table[h],data+i)
904       Если (bestloc)
906         Записывает в h значение stbiw__zhash(data+i+1)&(stbiw__ZHASH-1)
907         Записывает в hlist значение hash_table[h]
908         Записывает в n значение stbiw__sbcount(hlist)
909         Цикл — for (j=0; j < n; ++j)
910           Если (hlist[j]-data > i-32767)
911             Объявляет — int e = stbiw__zlib_countm(hlist[j], data+i+1, data_len-i-1);
912             Если (e > best)
913               Записывает в bestloc значение NULL
914               Выходит из ближайшего цикла или switch — break;
920       Если (bestloc)
921         Объявляет — int d = (int) (data+i - bestloc);
922         Вызывает STBIW_ASSERT(d <= 32767 && best <= 258)
923         Цикл — for (j=0; best > lengthc[j+1]-1; ++j)
923           Операция — ;
924         Вызывает stbiw__zlib_huff(j+257)
925         Если (lengtheb[j])
925           Вызывает stbiw__zlib_add(best - lengthc[j], lengtheb[j])
926         Цикл — for (j=0; d > distc[j+1]-1; ++j)
926           Операция — ;
927         Вызывает stbiw__zlib_add(stbiw__zlib_bitrev(j,5),5)
928         Если (disteb[j])
928           Вызывает stbiw__zlib_add(d - distc[j], disteb[j])
929         Обновляет i операцией += с best
930       Иначе
931         Вызывает stbiw__zlib_huffb(data[i])
932         Операция — ++i
936     Цикл — for (;i < data_len; ++i)
937       Вызывает stbiw__zlib_huffb(data[i])
938     Вызывает stbiw__zlib_huff(256)
940     Цикл с условием — while (bitcount)
941       Вызывает stbiw__zlib_add(0,1)
943     Цикл — for (i=0; i < stbiw__ZHASH; ++i)
944       Операция — (void) stbiw__sbfree(hash_table[i])
945     Вызывает STBIW_FREE(hash_table)
949     Объявляет — unsigned int s1=1, s2=0;
950     Объявляет — int blocklen = (int) (data_len % 5552);
951     Записывает в j значение 0
952     Цикл с условием — while (j < data_len)
953       Цикл — for (i=0; i < blocklen; ++i)
953         Обновляет s1 операцией += с data[j+i]
953         Обновляет s2 операцией += с s1
954       Обновляет s1 операцией %= с 65521
954       Обновляет s2 операцией %= с 65521
955       Обновляет j операцией += с blocklen
956       Записывает в blocklen значение 5552
958     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s2 >> 8))
959     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s2))
960     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s1 >> 8))
961     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s1))
963     Записывает в *out_len значение stbiw__sbn(out)
965     Вызывает STBIW_MEMMOVE(stbiw__sbraw(out), out, *out_len)
966     Возвращает (unsigned char *) stbiw__sbraw(out)
```

<a id="sym-1838464"></a>

## stbiw__crc32

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 970 · function

```
unsigned int stbiw__crc32(unsigned char * buffer,int len)
```

AST · строки 970–1017

```
972 Ветка препроцессора — #ifdef STBIW_CRC32
973   Возвращает STBIW_CRC32(buffer, len)
974   Ветка препроцессора — #else
975     Объявляет — static unsigned int crc_table[256] = { 0x00000000, 0x77073096, 0xEE0E612C, 0x990951BA, 0x076DC419, 0x706AF48F, 0xE963A535, 0x9E6495A3, 0x0eDB8832, 0x79DCB8A4, 0xE0D5E91E, 0x97D2D988, 0x09B64C2B, 0x7EB17CBD, 0xE7B82D07, 0x90BF1D91, 0x1DB71064, 0x6AB020F2, 0xF3B97148, 0x84BE41DE, 0x1ADAD47D, 0x6DDDE4EB, 0xF4D4B551, 0x83D385C7, 0x136C9856, 0x646BA8C0, 0xFD62F97A, 0x8A65C9EC, 0x14015C4F, 0x63066CD9, 0xFA0F3D63, 0x8D080DF5, 0x3B6E20C8, 0x4C69105E, 0xD56041E4, 0xA2677172, 0x3C03E4D1, 0x4B04D447, 0xD20D85FD, 0xA50AB56B, 0x35B5A8FA, 0x42B2986C, 0xDBBBC9D6, 0xACBCF940, 0x32D86CE3, 0x45DF5C75, 0xDCD60DCF, 0xABD13D59, 0x26D930AC, 0x51DE003A, 0xC8D75180, 0xBFD06116, 0x21B4F4B5, 0x56B3C423, 0xCFBA9599, 0xB8BDA50F, 0x2802B89E, 0x5F058808, 0xC60CD9B2, 0xB10BE924, 0x2F6F7C87, 0x58684C11, 0xC1611DAB, 0xB6662D3D, 0x76DC4190, 0x01DB7106, 0x98D220BC, 0xEFD5102A, 0x71B18589, 0x06B6B51F, 0x9FBFE4A5, 0xE8B8D433, 0x7807C9A2, 0x0F00F934, 0x9609A88E, 0xE10E9818, 0x7F6A0DBB, 0x086D3D2D, 0x91646C97, 0xE6635C01, 0x6B6B51F4, 0x1C6C6162, 0x856530D8, 0xF262004E, 0x6C0695ED, 0x1B01A57B, 0x8208F4C1, 0xF50FC457, 0x65B0D9C6, 0x12B7E950, 0x8BBEB8EA, 0xFCB9887C, 0x62DD1DDF, 0x15DA2D49, 0x8CD37CF3, 0xFBD44C65, 0x4DB26158, 0x3AB551CE, 0xA3BC0074, 0xD4BB30E2, 0x4ADFA541, 0x3DD895D7, 0xA4D1C46D, 0xD3D6F4FB, 0x4369E96A, 0x346ED9FC, 0xAD678846, 0xDA60B8D0, 0x44042D73, 0x33031DE5, 0xAA0A4C5F, 0xDD0D7CC9, 0x5005713C, 0x270241AA, 0xBE0B1010, 0xC90C2086, 0x5768B525, 0x206F85B3, 0xB966D409, 0xCE61E49F, 0x5EDEF90E, 0x29D9C998, 0xB0D09822, 0xC7D7A8B4, 0x59B33D17, 0x2EB40D81, 0xB7BD5C3B, 0xC0BA6CAD, 0xEDB88320, 0x9ABFB3B6, 0x03B6E20C, 0x74B1D29A, 0xEAD54739, 0x9DD277AF, 0x04DB2615, 0x73DC1683, 0xE3630B12, 0x94643B84, 0x0D6D6A3E, 0x7A6A5AA8, 0xE40ECF0B, 0x9309FF9D, 0x0A00AE27, 0x7D079EB1, 0xF00F9344, 0x8708A3D2, 0x1E01F268, 0x6906C2FE, 0xF762575D, 0x806567CB, 0x196C3671, 0x6E6B06E7, 0xFED41B76, 0x89D32BE0, 0x10DA7A5A, 0x67DD4ACC, 0xF9B9DF6F, 0x8EBEEFF9, 0x17B7BE43, 0x60B08ED5, 0xD6D6A3E8, 0xA1D1937E, 0x38D8C2C4, 0x4FDFF252, 0xD1BB67F1, 0xA6BC5767, 0x3FB506DD, 0x48B2364B, 0xD80D2BDA, 0xAF0A1B4C, 0x36034AF6, 0x41047A60, 0xDF60EFC3, 0xA867DF55, 0x316E8EEF, 0x4669BE79, 0xCB61B38C, 0xBC66831A, 0x256FD2A0, 0x5268E236, 0xCC0C7795, 0xBB0B4703, 0x220216B9, 0x5505262F, 0xC5BA3BBE, 0xB2BD0B28, 0x2BB45A92, 0x5CB36A04, 0xC2D7FFA7, 0xB5D0CF31, 0x2CD99E8B, 0x5BDEAE1D, 0x9B64C2B0, 0xEC63F226, 0x756AA39C, 0x026D930A, 0x9C0906A9, 0xEB0E363F, 0x72076785, 0x05005713, 0x95BF4A82, 0xE2B87A14, 0x7BB12BAE, 0x0CB61B38, 0x92D28E9B, 0xE5D5BE0D, 0x7CDCEFB7, 0x0BDBDF21, 0x86D3D2D4, 0xF1D4E242, 0x68DDB3F8, 0x1FDA836E, 0x81BE16CD, 0xF6B9265B, 0x6FB077E1, 0x18B74777, 0x88085AE6, 0xFF0F6A70, 0x66063BCA, 0x11010B5C, 0x8F659EFF, 0xF862AE69, 0x616BFFD3, 0x166CCF45, 0xA00AE278, 0xD70DD2EE, 0x4E048354, 0x3903B3C2, 0xA7672661, 0xD06016F7, 0x4969474D, 0x3E6E77DB, 0xAED16A4A, 0xD9D65ADC, 0x40DF0B66, 0x37D83BF0, 0xA9BCAE53, 0xDEBB9EC5, 0x47B2CF7F, 0x30B5FFE9, 0xBDBDF21C, 0xCABAC28A, 0x53B39330, 0x24B4A3A6, 0xBAD03605, 0xCDD70693, 0x54DE5729, 0x23D967BF, 0xB3667A2E, 0xC4614AB8, 0x5D681B02, 0x2A6F2B94, 0xB40BBE37, 0xC30C8EA1, 0x5A05DF1B, 0x2D02EF8D };
1011     Объявляет — unsigned int crc = ~0u;
1012     Объявляет — int i;
1013     Цикл — for (i=0; i < len; ++i)
1014       Записывает в crc значение (crc >> 8) ^ crc_table[buffer[i] ^ (crc & 0xff)]
1015     Возвращает ~crc
```

<a id="sym-1838465"></a>

## stbiw__wpcrc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1023 · function

```
void stbiw__wpcrc(unsigned char ** data,int len)
```

AST · строки 1023–1027

```
1025 Объявляет — unsigned int crc = stbiw__crc32(*data - len - 4, len+4);
1026 Вызывает stbiw__wp32(*data, crc)
```

<a id="sym-1838466"></a>

## stbiw__paeth

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1029 · function

```
unsigned char stbiw__paeth(int a,int b,int c)
```

AST · строки 1029–1035

```
1031 Объявляет — int p = a + b - c, pa = abs(p-a), pb = abs(p-b), pc = abs(p-c);
1032 Если (pa <= pb && pa <= pc)
1032   Возвращает STBIW_UCHAR(a)
1033 Если (pb <= pc)
1033   Возвращает STBIW_UCHAR(b)
1034 Возвращает STBIW_UCHAR(c)
```

<a id="sym-1838467"></a>

## stbiw__encode_png_line

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1038 · function

```
void stbiw__encode_png_line(unsigned char * pixels,int stride_bytes,int width,int height,int y,int n,int filter_type,signed char * line_buffer)
```

AST · строки 1038–1072

```
1040 Объявляет — static int mapping[] = { 0,1,2,3,4 };
1041 Объявляет — static int firstmap[] = { 0,1,0,5,6 };
1042 Объявляет — int *mymap = (y != 0) ? mapping : firstmap;
1043 Объявляет — int i;
1044 Объявляет — int type = mymap[filter_type];
1045 Объявляет — unsigned char *z = pixels + stride_bytes * (stbi__flip_vertically_on_write ? height-1-y : y);
1046 Объявляет — int signed_stride = stbi__flip_vertically_on_write ? -stride_bytes : stride_bytes;
1048 Если (type==0)
1049   Вызывает memcpy(line_buffer, z, width*n)
1050   Завершает вызов без значения
1054 Цикл — for (i = 0; i < n; ++i)
1055   Выбор ветви — switch (type)
1056     Ветка 1
1056       Записывает в line_buffer[i] значение z[i]
1056       Выходит из ближайшего цикла или switch — break;
1057     Ветка 2
1057       Записывает в line_buffer[i] значение z[i] - z[i-signed_stride]
1057       Выходит из ближайшего цикла или switch — break;
1058     Ветка 3
1058       Записывает в line_buffer[i] значение z[i] - (z[i-signed_stride]>>1)
1058       Выходит из ближайшего цикла или switch — break;
1059     Ветка 4
1059       Записывает в line_buffer[i] значение (signed char) (z[i] - stbiw__paeth(0,z[i-signed_stride],0))
1059       Выходит из ближайшего цикла или switch — break;
1060     Ветка 5
1060       Записывает в line_buffer[i] значение z[i]
1060       Выходит из ближайшего цикла или switch — break;
1061     Ветка 6
1061       Записывает в line_buffer[i] значение z[i]
1061       Выходит из ближайшего цикла или switch — break;
1064 Выбор ветви — switch (type)
1065   Ветка 1
1065     Цикл — for (i=n; i < width*n; ++i)
1065       Записывает в line_buffer[i] значение z[i] - z[i-n]
1065     Выходит из ближайшего цикла или switch — break;
1066   Ветка 2
1066     Цикл — for (i=n; i < width*n; ++i)
1066       Записывает в line_buffer[i] значение z[i] - z[i-signed_stride]
1066     Выходит из ближайшего цикла или switch — break;
1067   Ветка 3
1067     Цикл — for (i=n; i < width*n; ++i)
1067       Записывает в line_buffer[i] значение z[i] - ((z[i-n] + z[i-signed_stride])>>1)
1067     Выходит из ближайшего цикла или switch — break;
1068   Ветка 4
1068     Цикл — for (i=n; i < width*n; ++i)
1068       Записывает в line_buffer[i] значение z[i] - stbiw__paeth(z[i-n], z[i-signed_stride], z[i-signed_stride-n])
1068     Выходит из ближайшего цикла или switch — break;
1069   Ветка 5
1069     Цикл — for (i=n; i < width*n; ++i)
1069       Записывает в line_buffer[i] значение z[i] - (z[i-n]>>1)
1069     Выходит из ближайшего цикла или switch — break;
1070   Ветка 6
1070     Цикл — for (i=n; i < width*n; ++i)
1070       Записывает в line_buffer[i] значение z[i] - stbiw__paeth(z[i-n], 0,0)
1070     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1838468"></a>

## stbi_write_png_to_mem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1074 · function

```
STBIWDEF unsigned char * stbi_write_png_to_mem(const unsigned char * pixels,int stride_bytes,int x,int y,int n,int * out_len)
```

AST · строки 1074–1158

```
1076 Объявляет — int force_filter = stbi_write_force_png_filter;
1077 Объявляет — int ctype[5] = { -1, 0, 4, 2, 6 };
1078 Объявляет — unsigned char sig[8] = { 137,80,78,71,13,10,26,10 };
1079 Объявляет — unsigned char *out,*o, *filt, *zlib;
1080 Объявляет — signed char *line_buffer;
1081 Объявляет — int j,zlen;
1083 Если (stride_bytes == 0)
1084   Записывает в stride_bytes значение x * n
1086 Если (force_filter >= 5)
1087   Записывает в force_filter значение -1
1090 Записывает в filt значение (unsigned char *) STBIW_MALLOC((x*n+1) * y)
1090 Если (!filt)
1090   Возвращает 0
1091 Записывает в line_buffer значение (signed char *) STBIW_MALLOC(x * n)
1091 Если (!line_buffer)
1091   Вызывает STBIW_FREE(filt)
1091   Возвращает 0
1092 Цикл — for (j=0; j < y; ++j)
1093   Объявляет — int filter_type;
1094   Если (force_filter > -1)
1095     Записывает в filter_type значение force_filter
1096     Вызывает stbiw__encode_png_line((unsigned char*)(pixels), stride_bytes, x, y, j, n, force_filter, line_buffer)
1097   Иначе
1098     Объявляет — int best_filter = 0, best_filter_val = 0x7fffffff, est, i;
1099     Цикл — for (filter_type = 0; filter_type < 5; filter_type++)
1100       Вызывает stbiw__encode_png_line((unsigned char*)(pixels), stride_bytes, x, y, j, n, filter_type, line_buffer)
1103       Записывает в est значение 0
1104       Цикл — for (i = 0; i < x*n; ++i)
1105         Обновляет est операцией += с abs((signed char) line_buffer[i])
1107       Если (est < best_filter_val)
1108         Записывает в best_filter_val значение est
1109         Записывает в best_filter значение filter_type
1112     Если (filter_type != best_filter)
1113       Вызывает stbiw__encode_png_line((unsigned char*)(pixels), stride_bytes, x, y, j, n, best_filter, line_buffer)
1114       Записывает в filter_type значение best_filter
1118   Записывает в filt[j*(x*n+1)] значение (unsigned char) filter_type
1119   Вызывает STBIW_MEMMOVE(filt+j*(x*n+1)+1, line_buffer, x*n)
1121 Вызывает STBIW_FREE(line_buffer)
1122 Записывает в zlib значение stbi_zlib_compress(filt, y*( x*n+1), &zlen, stbi_write_png_compression_level)
1123 Вызывает STBIW_FREE(filt)
1124 Если (!zlib)
1124   Возвращает 0
1127 Записывает в out значение (unsigned char *) STBIW_MALLOC(8 + 12+13 + 12+zlen + 12)
1128 Если (!out)
1128   Возвращает 0
1129 Записывает в *out_len значение 8 + 12+13 + 12+zlen + 12
1131 Записывает в o значение out
1132 Вызывает STBIW_MEMMOVE(o,sig,8)
1132 Обновляет o операцией += с 8
1133 Вызывает stbiw__wp32(o, 13)
1134 Вызывает stbiw__wptag(o, "IHDR")
1135 Вызывает stbiw__wp32(o, x)
1136 Вызывает stbiw__wp32(o, y)
1137 Записывает в *o++ значение 8
1138 Записывает в *o++ значение STBIW_UCHAR(ctype[n])
1139 Записывает в *o++ значение 0
1140 Записывает в *o++ значение 0
1141 Записывает в *o++ значение 0
1142 Вызывает stbiw__wpcrc(&o,13)
1144 Вызывает stbiw__wp32(o, zlen)
1145 Вызывает stbiw__wptag(o, "IDAT")
1146 Вызывает STBIW_MEMMOVE(o, zlib, zlen)
1147 Обновляет o операцией += с zlen
1148 Вызывает STBIW_FREE(zlib)
1149 Вызывает stbiw__wpcrc(&o, zlen)
1151 Вызывает stbiw__wp32(o,0)
1152 Вызывает stbiw__wptag(o, "IEND")
1153 Вызывает stbiw__wpcrc(&o,0)
1155 Вызывает STBIW_ASSERT(o == out + *out_len)
1157 Возвращает out
```

<a id="sym-1838469"></a>

## stbi_write_png

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1161 · function

```
STBIWDEF int stbi_write_png(char const * filename,int x,int y,int comp,const void * data,int stride_bytes)
```

AST · строки 1161–1174

```
1163 Объявляет — FILE *f;
1164 Объявляет — int len;
1165 Объявляет — unsigned char *png = stbi_write_png_to_mem((const unsigned char *) data, stride_bytes, x, y, comp, &len);
1166 Если (png == NULL)
1166   Возвращает 0
1168 Записывает в f значение stbiw__fopen(filename, "wb")
1169 Если (!f)
1169   Вызывает STBIW_FREE(png)
1169   Возвращает 0
1170 Вызывает fwrite(png, 1, len, f)
1171 Вызывает fclose(f)
1172 Вызывает STBIW_FREE(png)
1173 Возвращает 1
```

<a id="sym-1838470"></a>

## stbi_write_png_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1177 · function

```
STBIWDEF int stbi_write_png_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data,int stride_bytes)
```

AST · строки 1177–1185

```
1179 Объявляет — int len;
1180 Объявляет — unsigned char *png = stbi_write_png_to_mem((const unsigned char *) data, stride_bytes, x, y, comp, &len);
1181 Если (png == NULL)
1181   Возвращает 0
1182 Вызывает func(context, png, len)
1183 Вызывает STBIW_FREE(png)
1184 Возвращает 1
```

<a id="sym-1838471"></a>

## stbiw__jpg_writeBits

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1199 · function

```
void stbiw__jpg_writeBits(stbi__write_context * s,int * bitBufP,int * bitCntP,const unsigned short * bs)
```

AST · строки 1199–1214

```
1200 Объявляет — int bitBuf = *bitBufP, bitCnt = *bitCntP;
1201 Обновляет bitCnt операцией += с bs[1]
1202 Обновляет bitBuf операцией |= с bs[0] << (24 - bitCnt)
1203 Цикл с условием — while(bitCnt >= 8)
1204   Объявляет — unsigned char c = (bitBuf >> 16) & 255;
1205   Вызывает stbiw__putc(s, c)
1206   Если (c == 255)
1207     Вызывает stbiw__putc(s, 0)
1209   Обновляет bitBuf операцией <<= с 8
1210   Обновляет bitCnt операцией -= с 8
1212 Записывает в *bitBufP значение bitBuf
1213 Записывает в *bitCntP значение bitCnt
```

<a id="sym-1838472"></a>

## stbiw__jpg_DCT

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1216 · function

```
void stbiw__jpg_DCT(float * d0p,float * d1p,float * d2p,float * d3p,float * d4p,float * d5p,float * d6p,float * d7p)
```

AST · строки 1216–1262

```
1217 Объявляет — float d0 = *d0p, d1 = *d1p, d2 = *d2p, d3 = *d3p, d4 = *d4p, d5 = *d5p, d6 = *d6p, d7 = *d7p;
1218 Объявляет — float z1, z2, z3, z4, z5, z11, z13;
1220 Объявляет — float tmp0 = d0 + d7;
1221 Объявляет — float tmp7 = d0 - d7;
1222 Объявляет — float tmp1 = d1 + d6;
1223 Объявляет — float tmp6 = d1 - d6;
1224 Объявляет — float tmp2 = d2 + d5;
1225 Объявляет — float tmp5 = d2 - d5;
1226 Объявляет — float tmp3 = d3 + d4;
1227 Объявляет — float tmp4 = d3 - d4;
1230 Объявляет — float tmp10 = tmp0 + tmp3;
1231 Объявляет — float tmp13 = tmp0 - tmp3;
1232 Объявляет — float tmp11 = tmp1 + tmp2;
1233 Объявляет — float tmp12 = tmp1 - tmp2;
1235 Записывает в d0 значение tmp10 + tmp11
1236 Записывает в d4 значение tmp10 - tmp11
1238 Записывает в z1 значение (tmp12 + tmp13) * 0.707106781f
1239 Записывает в d2 значение tmp13 + z1
1240 Записывает в d6 значение tmp13 - z1
1243 Записывает в tmp10 значение tmp4 + tmp5
1244 Записывает в tmp11 значение tmp5 + tmp6
1245 Записывает в tmp12 значение tmp6 + tmp7
1248 Записывает в z5 значение (tmp10 - tmp12) * 0.382683433f
1249 Записывает в z2 значение tmp10 * 0.541196100f + z5
1250 Записывает в z4 значение tmp12 * 1.306562965f + z5
1251 Записывает в z3 значение tmp11 * 0.707106781f
1253 Записывает в z11 значение tmp7 + z3
1254 Записывает в z13 значение tmp7 - z3
1256 Записывает в *d5p значение z13 + z2
1257 Записывает в *d3p значение z13 - z2
1258 Записывает в *d1p значение z11 + z4
1259 Записывает в *d7p значение z11 - z4
1261 Записывает в *d0p значение d0
1261 Записывает в *d2p значение d2
1261 Записывает в *d4p значение d4
1261 Записывает в *d6p значение d6
```

<a id="sym-1838473"></a>

## stbiw__jpg_calcBits

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1264 · function

```
void stbiw__jpg_calcBits(int val,unsigned short bits[2])
```

AST · строки 1264–1272

```
1265 Объявляет — int tmp1 = val < 0 ? -val : val;
1266 Записывает в val значение val < 0 ? val-1 : val
1267 Записывает в bits[1] значение 1
1268 Цикл с условием — while(tmp1 >>= 1)
1269   Операция — ++bits[1]
1271 Записывает в bits[0] значение val & ((1<<bits[1])-1)
```

<a id="sym-1838474"></a>

## stbiw__jpg_processDU

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1274 · function

```
int stbiw__jpg_processDU(stbi__write_context * s,int * bitBuf,int * bitCnt,float * CDU,float * fdtbl,int DC,const unsigned short HTDC[256][2],const unsigned short HTAC[256][2])
```

AST · строки 1274–1337

```
1275 Объявляет — const unsigned short EOB[2] = { HTAC[0x00][0], HTAC[0x00][1] };
1276 Объявляет — const unsigned short M16zeroes[2] = { HTAC[0xF0][0], HTAC[0xF0][1] };
1277 Объявляет — int dataOff, i, diff, end0pos;
1278 Объявляет — int DU[64];
1281 Цикл — for(dataOff=0; dataOff<64; dataOff+=8)
1282   Вызывает stbiw__jpg_DCT(&CDU[dataOff], &CDU[dataOff+1], &CDU[dataOff+2], &CDU[dataOff+3], &CDU[dataOff+4], &CDU[dataOff+5], &CDU[dataOff+6], &CDU[dataOff+7])
1285 Цикл — for(dataOff=0; dataOff<8; ++dataOff)
1286   Вызывает stbiw__jpg_DCT(&CDU[dataOff], &CDU[dataOff+8], &CDU[dataOff+16], &CDU[dataOff+24], &CDU[dataOff+32], &CDU[dataOff+40], &CDU[dataOff+48], &CDU[dataOff+56])
1289 Цикл — for(i=0; i<64; ++i)
1290   Объявляет — float v = CDU[i]*fdtbl[i];
1293   Записывает в DU[stbiw__jpg_ZigZag[i]] значение (int)(v < 0 ? v - 0.5f : v + 0.5f)
1297 Записывает в diff значение DU[0] - DC
1298 Если (diff == 0)
1299   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, HTDC[0])
1300 Иначе
1301   Объявляет — unsigned short bits[2];
1302   Вызывает stbiw__jpg_calcBits(diff, bits)
1303   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, HTDC[bits[1]])
1304   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, bits)
1307 Записывает в end0pos значение 63
1308 Цикл — for(; (end0pos>0)&&(DU[end0pos]==0); --end0pos)
1311 Если (end0pos == 0)
1312   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, EOB)
1313   Возвращает DU[0]
1315 Цикл — for(i = 1; i <= end0pos; ++i)
1316   Объявляет — int startpos = i;
1317   Объявляет — int nrzeroes;
1318   Объявляет — unsigned short bits[2];
1319   Цикл — for (; DU[i]==0 && i<=end0pos; ++i)
1321   Записывает в nrzeroes значение i-startpos
1322   Если ( nrzeroes >= 16 )
1323     Объявляет — int lng = nrzeroes>>4;
1324     Объявляет — int nrmarker;
1325     Цикл — for (nrmarker=1; nrmarker <= lng; ++nrmarker)
1326       Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, M16zeroes)
1327     Обновляет nrzeroes операцией &= с 15
1329   Вызывает stbiw__jpg_calcBits(DU[i], bits)
1330   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, HTAC[(nrzeroes<<4)+bits[1]])
1331   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, bits)
1333 Если (end0pos != 63)
1334   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, EOB)
1336 Возвращает DU[0]
```

<a id="sym-1838475"></a>

## stbi_write_jpg_core

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1339 · function

```
int stbi_write_jpg_core(stbi__write_context * s,int width,int height,int comp,const void * data,int quality)
```

AST · строки 1339–1507

```
1341 Объявляет — static const unsigned char std_dc_luminance_nrcodes[] = {0,0,1,5,1,1,1,1,1,1,0,0,0,0,0,0,0};
1342 Объявляет — static const unsigned char std_dc_luminance_values[] = {0,1,2,3,4,5,6,7,8,9,10,11};
1343 Объявляет — static const unsigned char std_ac_luminance_nrcodes[] = {0,0,2,1,3,3,2,4,3,5,5,4,4,0,0,1,0x7d};
1344 Объявляет — static const unsigned char std_ac_luminance_values[] = { 0x01,0x02,0x03,0x00,0x04,0x11,0x05,0x12,0x21,0x31,0x41,0x06,0x13,0x51,0x61,0x07,0x22,0x71,0x14,0x32,0x81,0x91,0xa1,0x08, 0x23,0x42,0xb1,0xc1,0x15,0x52,0xd1,0xf0,0x24,0x33,0x62,0x72,0x82,0x09,0x0a,0x16,0x17,0x18,0x19,0x1a,0x25,0x26,0x27,0x28, 0x29,0x2a,0x34,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59, 0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x83,0x84,0x85,0x86,0x87,0x88,0x89, 0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6, 0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe1,0xe2, 0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf1,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,0xf9,0xfa };
1353 Объявляет — static const unsigned char std_dc_chrominance_nrcodes[] = {0,0,3,1,1,1,1,1,1,1,1,1,0,0,0,0,0};
1354 Объявляет — static const unsigned char std_dc_chrominance_values[] = {0,1,2,3,4,5,6,7,8,9,10,11};
1355 Объявляет — static const unsigned char std_ac_chrominance_nrcodes[] = {0,0,2,1,2,4,4,3,4,7,5,4,4,0,1,2,0x77};
1356 Объявляет — static const unsigned char std_ac_chrominance_values[] = { 0x00,0x01,0x02,0x03,0x11,0x04,0x05,0x21,0x31,0x06,0x12,0x41,0x51,0x07,0x61,0x71,0x13,0x22,0x32,0x81,0x08,0x14,0x42,0x91, 0xa1,0xb1,0xc1,0x09,0x23,0x33,0x52,0xf0,0x15,0x62,0x72,0xd1,0x0a,0x16,0x24,0x34,0xe1,0x25,0xf1,0x17,0x18,0x19,0x1a,0x26, 0x27,0x28,0x29,0x2a,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58, 0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x82,0x83,0x84,0x85,0x86,0x87, 0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4, 0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda, 0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,0xf9,0xfa };
1366 Объявляет — static const unsigned short YDC_HT[256][2] = { {0,2},{2,3},{3,3},{4,3},{5,3},{6,3},{14,4},{30,5},{62,6},{126,7},{254,8},{510,9}};
1367 Объявляет — static const unsigned short UVDC_HT[256][2] = { {0,2},{1,2},{2,2},{6,3},{14,4},{30,5},{62,6},{126,7},{254,8},{510,9},{1022,10},{2046,11}};
1368 Объявляет — static const unsigned short YAC_HT[256][2] = { {10,4},{0,2},{1,2},{4,3},{11,4},{26,5},{120,7},{248,8},{1014,10},{65410,16},{65411,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {12,4},{27,5},{121,7},{502,9},{2038,11},{65412,16},{65413,16},{65414,16},{65415,16},{65416,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {28,5},{249,8},{1015,10},{4084,12},{65417,16},{65418,16},{65419,16},{65420,16},{65421,16},{65422,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {58,6},{503,9},{4085,12},{65423,16},{65424,16},{65425,16},{65426,16},{65427,16},{65428,16},{65429,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {59,6},{1016,10},{65430,16},{65431,16},{65432,16},{65433,16},{65434,16},{65435,16},{65436,16},{65437,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {122,7},{2039,11},{65438,16},{65439,16},{65440,16},{65441,16},{65442,16},{65443,16},{65444,16},{65445,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {123,7},{4086,12},{65446,16},{65447,16},{65448,16},{65449,16},{65450,16},{65451,16},{65452,16},{65453,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {250,8},{4087,12},{65454,16},{65455,16},{65456,16},{65457,16},{65458,16},{65459,16},{65460,16},{65461,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {504,9},{32704,15},{65462,16},{65463,16},{65464,16},{65465,16},{65466,16},{65467,16},{65468,16},{65469,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {505,9},{65470,16},{65471,16},{65472,16},{65473,16},{65474,16},{65475,16},{65476,16},{65477,16},{65478,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {506,9},{65479,16},{65480,16},{65481,16},{65482,16},{65483,16},{65484,16},{65485,16},{65486,16},{65487,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {1017,10},{65488,16},{65489,16},{65490,16},{65491,16},{65492,16},{65493,16},{65494,16},{65495,16},{65496,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {1018,10},{65497,16},{65498,16},{65499,16},{65500,16},{65501,16},{65502,16},{65503,16},{65504,16},{65505,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {2040,11},{65506,16},{65507,16},{65508,16},{65509,16},{65510,16},{65511,16},{65512,16},{65513,16},{65514,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {65515,16},{65516,16},{65517,16},{65518,16},{65519,16},{65520,16},{65521,16},{65522,16},{65523,16},{65524,16},{0,0},{0,0},{0,0},{0,0},{0,0}, {2041,11},{65525,16},{65526,16},{65527,16},{65528,16},{65529,16},{65530,16},{65531,16},{65532,16},{65533,16},{65534,16},{0,0},{0,0},{0,0},{0,0},{0,0} };
1386 Объявляет — static const unsigned short UVAC_HT[256][2] = { {0,2},{1,2},{4,3},{10,4},{24,5},{25,5},{56,6},{120,7},{500,9},{1014,10},{4084,12},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {11,4},{57,6},{246,8},{501,9},{2038,11},{4085,12},{65416,16},{65417,16},{65418,16},{65419,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {26,5},{247,8},{1015,10},{4086,12},{32706,15},{65420,16},{65421,16},{65422,16},{65423,16},{65424,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {27,5},{248,8},{1016,10},{4087,12},{65425,16},{65426,16},{65427,16},{65428,16},{65429,16},{65430,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {58,6},{502,9},{65431,16},{65432,16},{65433,16},{65434,16},{65435,16},{65436,16},{65437,16},{65438,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {59,6},{1017,10},{65439,16},{65440,16},{65441,16},{65442,16},{65443,16},{65444,16},{65445,16},{65446,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {121,7},{2039,11},{65447,16},{65448,16},{65449,16},{65450,16},{65451,16},{65452,16},{65453,16},{65454,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {122,7},{2040,11},{65455,16},{65456,16},{65457,16},{65458,16},{65459,16},{65460,16},{65461,16},{65462,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {249,8},{65463,16},{65464,16},{65465,16},{65466,16},{65467,16},{65468,16},{65469,16},{65470,16},{65471,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {503,9},{65472,16},{65473,16},{65474,16},{65475,16},{65476,16},{65477,16},{65478,16},{65479,16},{65480,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {504,9},{65481,16},{65482,16},{65483,16},{65484,16},{65485,16},{65486,16},{65487,16},{65488,16},{65489,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {505,9},{65490,16},{65491,16},{65492,16},{65493,16},{65494,16},{65495,16},{65496,16},{65497,16},{65498,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {506,9},{65499,16},{65500,16},{65501,16},{65502,16},{65503,16},{65504,16},{65505,16},{65506,16},{65507,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {2041,11},{65508,16},{65509,16},{65510,16},{65511,16},{65512,16},{65513,16},{65514,16},{65515,16},{65516,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {16352,14},{65517,16},{65518,16},{65519,16},{65520,16},{65521,16},{65522,16},{65523,16},{65524,16},{65525,16},{0,0},{0,0},{0,0},{0,0},{0,0}, {1018,10},{32707,15},{65526,16},{65527,16},{65528,16},{65529,16},{65530,16},{65531,16},{65532,16},{65533,16},{65534,16},{0,0},{0,0},{0,0},{0,0},{0,0} };
1404 Объявляет — static const int YQT[] = {16,11,10,16,24,40,51,61,12,12,14,19,26,58,60,55,14,13,16,24,40,57,69,56,14,17,22,29,51,87,80,62,18,22, 37,56,68,109,103,77,24,35,55,64,81,104,113,92,49,64,78,87,103,121,120,101,72,92,95,98,112,100,103,99};
1406 Объявляет — static const int UVQT[] = {17,18,24,47,99,99,99,99,18,21,26,66,99,99,99,99,24,26,56,99,99,99,99,99,47,66,99,99,99,99,99,99, 99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99};
1408 Объявляет — static const float aasf[] = { 1.0f * 2.828427125f, 1.387039845f * 2.828427125f, 1.306562965f * 2.828427125f, 1.175875602f * 2.828427125f, 1.0f * 2.828427125f, 0.785694958f * 2.828427125f, 0.541196100f * 2.828427125f, 0.275899379f * 2.828427125f };
1411 Объявляет — int row, col, i, k;
1412 Объявляет — float fdtbl_Y[64], fdtbl_UV[64];
1413 Объявляет — unsigned char YTable[64], UVTable[64];
1415 Если (!data || !width || !height || comp > 4 || comp < 1)
1416   Возвращает 0
1419 Записывает в quality значение quality ? quality : 90
1420 Записывает в quality значение quality < 1 ? 1 : quality > 100 ? 100 : quality
1421 Записывает в quality значение quality < 50 ? 5000 / quality : 200 - quality * 2
1423 Цикл — for(i = 0; i < 64; ++i)
1424   Объявляет — int uvti, yti = (YQT[i]*quality+50)/100;
1425   Записывает в YTable[stbiw__jpg_ZigZag[i]] значение (unsigned char) (yti < 1 ? 1 : yti > 255 ? 255 : yti)
1426   Записывает в uvti значение (UVQT[i]*quality+50)/100
1427   Записывает в UVTable[stbiw__jpg_ZigZag[i]] значение (unsigned char) (uvti < 1 ? 1 : uvti > 255 ? 255 : uvti)
1430 Цикл — for(row = 0, k = 0; row < 8; ++row)
1431   Цикл — for(col = 0; col < 8; ++col, ++k)
1432     Записывает в fdtbl_Y[k] значение 1 / (YTable [stbiw__jpg_ZigZag[k]] * aasf[row] * aasf[col])
1433     Записывает в fdtbl_UV[k] значение 1 / (UVTable[stbiw__jpg_ZigZag[k]] * aasf[row] * aasf[col])
1439 Объявляет — static const unsigned char head0[] = { 0xFF,0xD8,0xFF,0xE0,0,0x10,'J','F','I','F',0,1,1,0,0,1,0,1,0,0,0xFF,0xDB,0,0x84,0 };
1440 Объявляет — static const unsigned char head2[] = { 0xFF,0xDA,0,0xC,3,1,0,2,0x11,3,0x11,0,0x3F,0 };
1441 Объявляет — const unsigned char head1[] = { 0xFF,0xC0,0,0x11,8,(unsigned char)(height>>8),STBIW_UCHAR(height),(unsigned char)(width>>8),STBIW_UCHAR(width), 3,1,0x11,0,2,0x11,1,3,0x11,1,0xFF,0xC4,0x01,0xA2,0 };
1443 Вызывает s->func(s->context, (void*)head0, sizeof(head0))
1444 Вызывает s->func(s->context, (void*)YTable, sizeof(YTable))
1445 Вызывает stbiw__putc(s, 1)
1446 Вызывает s->func(s->context, UVTable, sizeof(UVTable))
1447 Вызывает s->func(s->context, (void*)head1, sizeof(head1))
1448 Вызывает s->func(s->context, (void*)(std_dc_luminance_nrcodes+1), sizeof(std_dc_luminance_nrcodes)-1)
1449 Вызывает s->func(s->context, (void*)std_dc_luminance_values, sizeof(std_dc_luminance_values))
1450 Вызывает stbiw__putc(s, 0x10)
1451 Вызывает s->func(s->context, (void*)(std_ac_luminance_nrcodes+1), sizeof(std_ac_luminance_nrcodes)-1)
1452 Вызывает s->func(s->context, (void*)std_ac_luminance_values, sizeof(std_ac_luminance_values))
1453 Вызывает stbiw__putc(s, 1)
1454 Вызывает s->func(s->context, (void*)(std_dc_chrominance_nrcodes+1), sizeof(std_dc_chrominance_nrcodes)-1)
1455 Вызывает s->func(s->context, (void*)std_dc_chrominance_values, sizeof(std_dc_chrominance_values))
1456 Вызывает stbiw__putc(s, 0x11)
1457 Вызывает s->func(s->context, (void*)(std_ac_chrominance_nrcodes+1), sizeof(std_ac_chrominance_nrcodes)-1)
1458 Вызывает s->func(s->context, (void*)std_ac_chrominance_values, sizeof(std_ac_chrominance_values))
1459 Вызывает s->func(s->context, (void*)head2, sizeof(head2))
1464 Объявляет — static const unsigned short fillBits[] = {0x7F, 7};
1465 Объявляет — const unsigned char *imageData = (const unsigned char *)data;
1466 Объявляет — int DCY=0, DCU=0, DCV=0;
1467 Объявляет — int bitBuf=0, bitCnt=0;
1469 Объявляет — int ofsG = comp > 2 ? 1 : 0, ofsB = comp > 2 ? 2 : 0;
1470 Объявляет — int x, y, pos;
1471 Цикл — for(y = 0; y < height; y += 8)
1472   Цикл — for(x = 0; x < width; x += 8)
1473     Объявляет — float YDU[64], UDU[64], VDU[64];
1474     Цикл — for(row = y, pos = 0; row < y+8; ++row)
1476       Объявляет — int clamped_row = (row < height) ? row : height - 1;
1477       Объявляет — int base_p = (stbi__flip_vertically_on_write ? (height-1-clamped_row) : clamped_row)*width*comp;
1478       Цикл — for(col = x; col < x+8; ++col, ++pos)
1479         Объявляет — float r, g, b;
1481         Объявляет — int p = base_p + ((col < width) ? col : (width-1))*comp;
1483         Записывает в r значение imageData[p+0]
1484         Записывает в g значение imageData[p+ofsG]
1485         Записывает в b значение imageData[p+ofsB]
1486         Записывает в YDU[pos] значение +0.29900f*r+0.58700f*g+0.11400f*b-128
1487         Записывает в UDU[pos] значение -0.16874f*r-0.33126f*g+0.50000f*b
1488         Записывает в VDU[pos] значение +0.50000f*r-0.41869f*g-0.08131f*b
1492     Записывает в DCY значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, YDU, fdtbl_Y, DCY, YDC_HT, YAC_HT)
1493     Записывает в DCU значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, UDU, fdtbl_UV, DCU, UVDC_HT, UVAC_HT)
1494     Записывает в DCV значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, VDU, fdtbl_UV, DCV, UVDC_HT, UVAC_HT)
1499 Вызывает stbiw__jpg_writeBits(s, &bitBuf, &bitCnt, fillBits)
1503 Вызывает stbiw__putc(s, 0xFF)
1504 Вызывает stbiw__putc(s, 0xD9)
1506 Возвращает 1
```

<a id="sym-1838476"></a>

## stbi_write_jpg_to_func

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1509 · function

```
STBIWDEF int stbi_write_jpg_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data,int quality)
```

AST · строки 1509–1514

```
1511 Объявляет — stbi__write_context s;
1512 Вызывает stbi__start_write_callbacks(&s, func, context)
1513 Возвращает stbi_write_jpg_core(&s, x, y, comp, (void *) data, quality)
```

<a id="sym-1838477"></a>

## stbi_write_jpg

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/StbImage/stb_image_write.h, строка 1518 · function

```
STBIWDEF int stbi_write_jpg(char const * filename,int x,int y,int comp,const void * data,int quality)
```

AST · строки 1518–1527

```
1520 Объявляет — stbi__write_context s;
1521 Если (stbi__start_write_file(&s,filename))
1522   Объявляет — int r = stbi_write_jpg_core(&s, x, y, comp, data, quality);
1523   Вызывает stbi__end_write_file(&s)
1524   Возвращает r
1525 Иначе
1526   Возвращает 0
```

<a id="sym-1838478"></a>

## tinyobj::callback_t_::callback_t_

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 296 · function

```
tinyobj::callback_t_::callback_t_()
```

AST · строки 296–304

```
297 Инициализирует — : vertex_cb(NULL), normal_cb(NULL), texcoord_cb(NULL), index_cb(NULL), usemtl_cb(NULL), mtllib_cb(NULL), group_cb(NULL), object_cb(NULL)
304 Пустое тело функции.
```

<a id="sym-1838479"></a>

## tinyobj::MaterialReader::MaterialReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 309 · function

```
tinyobj::MaterialReader::MaterialReader()
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-1838480"></a>

## tinyobj::MaterialReader::~MaterialReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 310 · prototype

```
tinyobj::MaterialReader::~MaterialReader()
```

[Разбор связанной реализации](symbols-1839.md#sym-1838493)

<a id="sym-1838481"></a>

## tinyobj::MaterialReader::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 312 · prototype

```
bool tinyobj::MaterialReader::operator ()(const std::string & matId,std::vector<material_t> * materials,std::map<std::string,int> * matMap,std::string * warn,std::string * err)
```

Явное объявление · строки 312–312

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1838482"></a>

## tinyobj::MaterialFileReader::MaterialFileReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 320 · function

```
tinyobj::MaterialFileReader::MaterialFileReader(const std::string & mtl_basedir)
```

AST · строки 320–321

```
321 Инициализирует — : m_mtlBaseDir(mtl_basedir)
321 Пустое тело функции.
```

<a id="sym-1838483"></a>

## tinyobj::MaterialFileReader::~MaterialFileReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 322 · function

```
tinyobj::MaterialFileReader::~MaterialFileReader()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1838484"></a>

## tinyobj::MaterialFileReader::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 323 · prototype

```
bool tinyobj::MaterialFileReader::operator ()(const std::string & matId,std::vector<material_t> * materials,std::map<std::string,int> * matMap,std::string * warn,std::string * err)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838521)

<a id="sym-1838485"></a>

## tinyobj::MaterialStreamReader::MaterialStreamReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 334 · function

```
tinyobj::MaterialStreamReader::MaterialStreamReader(std::istream & inStream)
```

AST · строки 334–335

```
335 Инициализирует — : m_inStream(inStream)
335 Пустое тело функции.
```

<a id="sym-1838486"></a>

## tinyobj::MaterialStreamReader::~MaterialStreamReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 336 · function

```
tinyobj::MaterialStreamReader::~MaterialStreamReader()
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-1838487"></a>

## tinyobj::MaterialStreamReader::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 337 · prototype

```
bool tinyobj::MaterialStreamReader::operator ()(const std::string & matId,std::vector<material_t> * materials,std::map<std::string,int> * matMap,std::string * warn,std::string * err)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838522)

<a id="sym-1838488"></a>

## tinyobj::LoadObj

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 358 · prototype

```
bool tinyobj::LoadObj(attrib_t * attrib,std::vector<shape_t> * shapes,std::vector<material_t> * materials,std::string * warn,std::string * err,const char * filename,const char * mtl_basedir=NULL,bool triangulate=true,bool default_vcols_fallback=true)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838523)

Комментарий исходника

```
Loads .obj from a file.
'attrib', 'shapes' and 'materials' will be filled with parsed shape data
'shapes' will be filled with parsed shape data
Returns true when loading .obj become success.
Returns warning message into `warn`, and error message into `err`
'mtl_basedir' is optional, and used for base directory for .mtl file.
In default(`NULL'), .mtl file is searched from an application's working
directory.
'triangulate' is optional, and used whether triangulate polygon face in .obj
or not.
Option 'default_vcols_fallback' specifies whether vertex colors should
always be defined, even if no colors are given (fallback to white).
```

<a id="sym-1838489"></a>

## tinyobj::LoadObjWithCallback

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 370 · prototype

```
bool tinyobj::LoadObjWithCallback(std::istream & inStream,const callback_t & callback,void * user_data=NULL,MaterialReader * readMatFn=NULL,std::string * warn=NULL,std::string * err=NULL)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838525)

Комментарий исходника

```
Loads .obj from a file with custom user callback.
.mtl is loaded as usual and parsed material_t data will be passed to
`callback.mtllib_cb`.
Returns true when loading .obj/.mtl become success.
Returns warning message into `warn`, and error message into `err`
See `examples/callback_api/` for how to use this function.
```

<a id="sym-1838490"></a>

## tinyobj::LoadObj

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 379 · prototype

```
bool tinyobj::LoadObj(attrib_t * attrib,std::vector<shape_t> * shapes,std::vector<material_t> * materials,std::string * warn,std::string * err,std::istream * inStream,MaterialReader * readMatFn=NULL,bool triangulate=true,bool default_vcols_fallback=true)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838524)

Комментарий исходника

```
Loads object from a std::istream, uses GetMtlIStreamFn to retrieve
std::istream for materials.
Returns true when loading .obj become success.
Returns warning and error message into `err`
```

<a id="sym-1838491"></a>

## tinyobj::LoadMtl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 386 · prototype

```
void tinyobj::LoadMtl(std::map<std::string,int> * material_map,std::vector<material_t> * materials,std::istream * inStream,std::string * warning,std::string * err)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838520)

Комментарий исходника

```
Loads materials into std::map
```

<a id="sym-1838492"></a>

## tinyobj::ParseTextureNameAndOption

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 398 · prototype

```
bool tinyobj::ParseTextureNameAndOption(std::string * texname,texture_option_t * texopt,const char * linebuf,const bool is_bump)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838515)

Комментарий исходника

```

Parse texture name and texture option for custom texture parameter through material::unknown_parameter

@param[out] texname Parsed texture name
@param[out] texopt Parsed texopt
@param[in] linebuf Input string
@param[in] is_bump Is this texture bump/normal?
```

<a id="sym-1838493"></a>

## tinyobj::MaterialReader::~MaterialReader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 421 · function

```
tinyobj::MaterialReader::~MaterialReader()
```

AST · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-1838494"></a>

## tinyobj::vertex_index_t::vertex_index_t

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 425 · function

```
tinyobj::vertex_index_t::vertex_index_t()
```

AST · строки 425–425

```
425 Инициализирует — : v_idx(-1), vt_idx(-1), vn_idx(-1)
425 Пустое тело функции.
```

<a id="sym-1838495"></a>

## tinyobj::vertex_index_t::vertex_index_t

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 426 · function

```
tinyobj::vertex_index_t::vertex_index_t(int idx)
```

AST · строки 426–426

```
426 Инициализирует — : v_idx(idx), vt_idx(idx), vn_idx(idx)
426 Пустое тело функции.
```

<a id="sym-1838496"></a>

## tinyobj::vertex_index_t::vertex_index_t

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 427 · function

```
tinyobj::vertex_index_t::vertex_index_t(int vidx,int vtidx,int vnidx)
```

AST · строки 427–428

```
428 Инициализирует — : v_idx(vidx), vt_idx(vtidx), vn_idx(vnidx)
428 Пустое тело функции.
```

<a id="sym-1838497"></a>

## tinyobj::face_t::face_t

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 439 · function

```
tinyobj::face_t::face_t()
```

AST · строки 439–439

```
439 Инициализирует — : smoothing_group_id(0)
439 Пустое тело функции.
```

<a id="sym-1838498"></a>

## tinyobj::tag_sizes::tag_sizes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 448 · function

```
tinyobj::tag_sizes::tag_sizes()
```

AST · строки 448–448

```
448 Инициализирует — : num_ints(0), num_reals(0), num_strings(0)
448 Пустое тело функции.
```

<a id="sym-1838499"></a>

## tinyobj::safeGetline

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 462 · function

```
std::istream & tinyobj::safeGetline(std::istream & is,std::string & t)
```

Границы Ctags · строки 462–494

```
463 Вызывает t.clear()
471 Объявляет — std::istream::sentry se(is, true);
472 Объявляет — std::streambuf *sb = is.rdbuf();
474 Если (se)
475   Цикл — for (;;)
476     Объявляет — int c = sb->sbumpc();
477     Выбор ветви — switch (c)
478       Ветка '\n'
479         Возвращает is
480       Ветка '\r'
481         Если (sb->sgetc() == '\n')
481           Вызывает sb->sbumpc()
482         Возвращает is
483       Ветка EOF
485         Если (t.empty())
485           Вызывает is.setstate(std::ios::eofbit)
486         Возвращает is
487       Ветка default
488         Обновляет t операцией += с static_cast<char>(c)
493 Возвращает is
```

<a id="sym-1838500"></a>

## tinyobj::fixIndex

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 502 · function

```
bool tinyobj::fixIndex(int idx,int n,int * ret)
```

AST · строки 502–523

```
503 Если (!ret)
504   Возвращает false
507 Если (idx > 0)
508   Записывает в (*ret) значение idx - 1
509   Возвращает true
512 Если (idx == 0)
514   Возвращает false
517 Если (idx < 0)
518   Записывает в (*ret) значение n + idx
519   Возвращает true
522 Возвращает false
```

<a id="sym-1838501"></a>

## tinyobj::parseString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 525 · function

```
std::string tinyobj::parseString(const char ** token)
```

AST · строки 525–532

```
526 Объявляет — std::string s;
527 Обновляет (*token) операцией += с strspn((*token), " \t")
528 Объявляет — size_t e = strcspn((*token), " \t\r");
529 Записывает в s значение std::string((*token), &(*token)[e])
530 Обновляет (*token) операцией += с e
531 Возвращает s
```

<a id="sym-1838502"></a>

## tinyobj::parseInt

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 534 · function

```
int tinyobj::parseInt(const char ** token)
```

AST · строки 534–539

```
535 Обновляет (*token) операцией += с strspn((*token), " \t")
536 Объявляет — int i = atoi((*token));
537 Обновляет (*token) операцией += с strcspn((*token), " \t\r")
538 Возвращает i
```

<a id="sym-1838503"></a>

## tinyobj::tryParseDouble

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 568 · function

```
bool tinyobj::tryParseDouble(const char * s,const char * s_end,double * result)
```

AST · строки 568–681

```
569 Если (s >= s_end)
570   Возвращает false
573 Объявляет — double mantissa = 0.0;
581 Объявляет — int exponent = 0;
585 Объявляет — char sign = '+';
586 Объявляет — char exp_sign = '+';
587 Объявляет — char const *curr = s;
590 Объявляет — int read = 0;
592 Объявляет — bool end_not_reached = false;
599 Если (*curr == '+' || *curr == '-')
600   Записывает в sign значение *curr
601   Операция — curr++
602 Иначе
602   Если (IS_DIGIT(*curr))
603   Иначе
604     Переходит к метке — goto fail;
608 Записывает в end_not_reached значение (curr != s_end)
609 Цикл с условием — while (end_not_reached && IS_DIGIT(*curr))
610   Обновляет mantissa операцией *= с 10
611   Обновляет mantissa операцией += с static_cast<int>(*curr - 0x30)
612   Операция — curr++
613   Операция — read++
614   Записывает в end_not_reached значение (curr != s_end)
618 Если (read == 0)
618   Переходит к метке — goto fail;
620 Если (!end_not_reached)
620   Переходит к метке — goto assemble;
623 Если (*curr == '.')
624   Операция — curr++
625   Записывает в read значение 1
626   Записывает в end_not_reached значение (curr != s_end)
627   Цикл с условием — while (end_not_reached && IS_DIGIT(*curr))
628     Объявляет — static const double pow_lut[] = { 1.0, 0.1, 0.01, 0.001, 0.0001, 0.00001, 0.000001, 0.0000001, };
631     Объявляет — const int lut_entries = sizeof pow_lut / sizeof pow_lut[0];
634     Обновляет mantissa операцией += с static_cast<int>(*curr - 0x30) * (read < lut_entries ? pow_lut[read] : std::pow(10.0, -read))
636     Операция — read++
637     Операция — curr++
638     Записывает в end_not_reached значение (curr != s_end)
640 Иначе
640   Если (*curr == 'e' || *curr == 'E')
641   Иначе
642     Переходит к метке — goto assemble;
645 Если (!end_not_reached)
645   Переходит к метке — goto assemble;
648 Если (*curr == 'e' || *curr == 'E')
649   Операция — curr++
651   Записывает в end_not_reached значение (curr != s_end)
652   Если (end_not_reached && (*curr == '+' || *curr == '-'))
653     Записывает в exp_sign значение *curr
654     Операция — curr++
655   Иначе
655     Если (IS_DIGIT(*curr))
656     Иначе
658       Переходит к метке — goto fail;
661   Записывает в read значение 0
662   Записывает в end_not_reached значение (curr != s_end)
663   Цикл с условием — while (end_not_reached && IS_DIGIT(*curr))
664     Обновляет exponent операцией *= с 10
665     Обновляет exponent операцией += с static_cast<int>(*curr - 0x30)
666     Операция — curr++
667     Операция — read++
668     Записывает в end_not_reached значение (curr != s_end)
670   Обновляет exponent операцией *= с (exp_sign == '+' ? 1 : -1)
671   Если (read == 0)
671     Переходит к метке — goto fail;
674 Операция — assemble: *result = (sign == '+' ? 1 : -1) * (exponent ? std::ldexp(mantissa * std::pow(5.0, exponent), exponent) : mantissa);
678 Возвращает true
679 Операция — fail: return false;
```

<a id="sym-1838504"></a>

## tinyobj::parseReal

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 683 · function

```
real_t tinyobj::parseReal(const char ** token,double default_value=0.0)
```

AST · строки 683–691

```
684 Обновляет (*token) операцией += с strspn((*token), " \t")
685 Объявляет — const char *end = (*token) + strcspn((*token), " \t\r");
686 Объявляет — double val = default_value;
687 Вызывает tryParseDouble((*token), end, &val)
688 Объявляет — real_t f = static_cast<real_t>(val);
689 Записывает в (*token) значение end
690 Возвращает f
```

<a id="sym-1838505"></a>

## tinyobj::parseReal

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 693 · function

```
bool tinyobj::parseReal(const char ** token,real_t * out)
```

AST · строки 693–704

```
694 Обновляет (*token) операцией += с strspn((*token), " \t")
695 Объявляет — const char *end = (*token) + strcspn((*token), " \t\r");
696 Объявляет — double val;
697 Объявляет — bool ret = tryParseDouble((*token), end, &val);
698 Если (ret)
699   Объявляет — real_t f = static_cast<real_t>(val);
700   Записывает в (*out) значение f
702 Записывает в (*token) значение end
703 Возвращает ret
```

<a id="sym-1838506"></a>

## tinyobj::parseReal2

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 706 · function

```
void tinyobj::parseReal2(real_t * x,real_t * y,const char ** token,const double default_x=0.0,const double default_y=0.0)
```

AST · строки 706–711

```
709 Записывает в (*x) значение parseReal(token, default_x)
710 Записывает в (*y) значение parseReal(token, default_y)
```

<a id="sym-1838507"></a>

## tinyobj::parseReal3

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 713 · function

```
void tinyobj::parseReal3(real_t * x,real_t * y,real_t * z,const char ** token,const double default_x=0.0,const double default_y=0.0,const double default_z=0.0)
```

AST · строки 713–720

```
717 Записывает в (*x) значение parseReal(token, default_x)
718 Записывает в (*y) значение parseReal(token, default_y)
719 Записывает в (*z) значение parseReal(token, default_z)
```

<a id="sym-1838508"></a>

## tinyobj::parseV

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 722 · function

```
void tinyobj::parseV(real_t * x,real_t * y,real_t * z,real_t * w,const char ** token,const double default_x=0.0,const double default_y=0.0,const double default_z=0.0,const double default_w=1.0)
```

AST · строки 722–731

```
727 Записывает в (*x) значение parseReal(token, default_x)
728 Записывает в (*y) значение parseReal(token, default_y)
729 Записывает в (*z) значение parseReal(token, default_z)
730 Записывает в (*w) значение parseReal(token, default_w)
```

<a id="sym-1838509"></a>

## tinyobj::parseVertexWithColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 734 · function

```
bool tinyobj::parseVertexWithColor(real_t * x,real_t * y,real_t * z,real_t * r,real_t * g,real_t * b,const char ** token,const double default_x=0.0,const double default_y=0.0,const double default_z=0.0)
```

AST · строки 734–752

```
740 Записывает в (*x) значение parseReal(token, default_x)
741 Записывает в (*y) значение parseReal(token, default_y)
742 Записывает в (*z) значение parseReal(token, default_z)
744 Объявляет — const bool found_color = parseReal(token, r) && parseReal(token, g) && parseReal(token, b);
747 Если (!found_color)
748   Записывает в (*r) значение (*g) = (*b) = 1.0
751 Возвращает found_color
```

<a id="sym-1838510"></a>

## tinyobj::parseOnOff

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 754 · function

```
bool tinyobj::parseOnOff(const char ** token,bool default_value=true)
```

AST · строки 754–767

```
755 Обновляет (*token) операцией += с strspn((*token), " \t")
756 Объявляет — const char *end = (*token) + strcspn((*token), " \t\r");
758 Объявляет — bool ret = default_value;
759 Если ((0 == strncmp((*token), "on", 2)))
760   Записывает в ret значение true
761 Иначе
761   Если ((0 == strncmp((*token), "off", 3)))
762     Записывает в ret значение false
765 Записывает в (*token) значение end
766 Возвращает ret
```

<a id="sym-1838511"></a>

## tinyobj::parseTextureType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 769 · function

```
texture_type_t tinyobj::parseTextureType(const char ** token,texture_type_t default_value=TEXTURE_TYPE_NONE)
```

AST · строки 769–793

```
771 Обновляет (*token) операцией += с strspn((*token), " \t")
772 Объявляет — const char *end = (*token) + strcspn((*token), " \t\r");
773 Объявляет — texture_type_t ty = default_value;
775 Если ((0 == strncmp((*token), "cube_top", strlen("cube_top"))))
776   Записывает в ty значение TEXTURE_TYPE_CUBE_TOP
777 Иначе
777   Если ((0 == strncmp((*token), "cube_bottom", strlen("cube_bottom"))))
778     Записывает в ty значение TEXTURE_TYPE_CUBE_BOTTOM
779   Иначе
779     Если ((0 == strncmp((*token), "cube_left", strlen("cube_left"))))
780       Записывает в ty значение TEXTURE_TYPE_CUBE_LEFT
781     Иначе
781       Если ((0 == strncmp((*token), "cube_right", strlen("cube_right"))))
782         Записывает в ty значение TEXTURE_TYPE_CUBE_RIGHT
783       Иначе
783         Если ((0 == strncmp((*token), "cube_front", strlen("cube_front"))))
784           Записывает в ty значение TEXTURE_TYPE_CUBE_FRONT
785         Иначе
785           Если ((0 == strncmp((*token), "cube_back", strlen("cube_back"))))
786             Записывает в ty значение TEXTURE_TYPE_CUBE_BACK
787           Иначе
787             Если ((0 == strncmp((*token), "sphere", strlen("sphere"))))
788               Записывает в ty значение TEXTURE_TYPE_SPHERE
791 Записывает в (*token) значение end
792 Возвращает ty
```

<a id="sym-1838512"></a>

## tinyobj::parseTagTriple

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 795 · function

```
tag_sizes tinyobj::parseTagTriple(const char ** token)
```

AST · строки 795–818

```
796 Объявляет — tag_sizes ts;
798 Обновляет (*token) операцией += с strspn((*token), " \t")
799 Записывает в ts.num_ints значение atoi((*token))
800 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
801 Если ((*token)[0] != '/')
802   Возвращает ts
805 Операция — (*token)++
807 Обновляет (*token) операцией += с strspn((*token), " \t")
808 Записывает в ts.num_reals значение atoi((*token))
809 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
810 Если ((*token)[0] != '/')
811   Возвращает ts
813 Операция — (*token)++
815 Записывает в ts.num_strings значение parseInt(token)
817 Возвращает ts
```

<a id="sym-1838513"></a>

## tinyobj::parseTriple

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 821 · function

```
bool tinyobj::parseTriple(const char ** token,int vsize,int vnsize,int vtsize,vertex_index_t * ret)
```

AST · строки 821–872

```
823 Если (!ret)
824   Возвращает false
827 Объявляет — vertex_index_t vi(-1);
829 Если (!fixIndex(atoi((*token)), vsize, &(vi.v_idx)))
830   Возвращает false
833 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
834 Если ((*token)[0] != '/')
835   Записывает в (*ret) значение vi
836   Возвращает true
838 Операция — (*token)++
841 Если ((*token)[0] == '/')
842   Операция — (*token)++
843   Если (!fixIndex(atoi((*token)), vnsize, &(vi.vn_idx)))
844     Возвращает false
846   Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
847   Записывает в (*ret) значение vi
848   Возвращает true
852 Если (!fixIndex(atoi((*token)), vtsize, &(vi.vt_idx)))
853   Возвращает false
856 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
857 Если ((*token)[0] != '/')
858   Записывает в (*ret) значение vi
859   Возвращает true
863 Операция — (*token)++
864 Если (!fixIndex(atoi((*token)), vnsize, &(vi.vn_idx)))
865   Возвращает false
867 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
869 Записывает в (*ret) значение vi
871 Возвращает true
```

<a id="sym-1838514"></a>

## tinyobj::parseRawTriple

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 875 · function

```
vertex_index_t tinyobj::parseRawTriple(const char ** token)
```

AST · строки 875–905

```
876 Объявляет — vertex_index_t vi(static_cast<int>(0));
878 Записывает в vi.v_idx значение atoi((*token))
879 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
880 Если ((*token)[0] != '/')
881   Возвращает vi
883 Операция — (*token)++
886 Если ((*token)[0] == '/')
887   Операция — (*token)++
888   Записывает в vi.vn_idx значение atoi((*token))
889   Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
890   Возвращает vi
894 Записывает в vi.vt_idx значение atoi((*token))
895 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
896 Если ((*token)[0] != '/')
897   Возвращает vi
901 Операция — (*token)++
902 Записывает в vi.vn_idx значение atoi((*token))
903 Обновляет (*token) операцией += с strcspn((*token), "/ \t\r")
904 Возвращает vi
```

<a id="sym-1838515"></a>

## tinyobj::ParseTextureNameAndOption

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 907 · function

```
bool tinyobj::ParseTextureNameAndOption(std::string * texname,texture_option_t * texopt,const char * linebuf,const bool is_bump)
```

AST · строки 907–1012

```
911 Объявляет — bool found_texname = false;
912 Объявляет — std::string texture_name;
915 Если (is_bump)
916   Записывает в texopt->imfchan значение 'l'
917 Иначе
918   Записывает в texopt->imfchan значение 'm'
920 Записывает в texopt->bump_multiplier значение static_cast<real_t>(1.0)
921 Записывает в texopt->clamp значение false
922 Записывает в texopt->blendu значение true
923 Записывает в texopt->blendv значение true
924 Записывает в texopt->sharpness значение static_cast<real_t>(1.0)
925 Записывает в texopt->brightness значение static_cast<real_t>(0.0)
926 Записывает в texopt->contrast значение static_cast<real_t>(1.0)
927 Записывает в texopt->origin_offset[0] значение static_cast<real_t>(0.0)
928 Записывает в texopt->origin_offset[1] значение static_cast<real_t>(0.0)
929 Записывает в texopt->origin_offset[2] значение static_cast<real_t>(0.0)
930 Записывает в texopt->scale[0] значение static_cast<real_t>(1.0)
931 Записывает в texopt->scale[1] значение static_cast<real_t>(1.0)
932 Записывает в texopt->scale[2] значение static_cast<real_t>(1.0)
933 Записывает в texopt->turbulence[0] значение static_cast<real_t>(0.0)
934 Записывает в texopt->turbulence[1] значение static_cast<real_t>(0.0)
935 Записывает в texopt->turbulence[2] значение static_cast<real_t>(0.0)
936 Записывает в texopt->type значение TEXTURE_TYPE_NONE
938 Объявляет — const char *token = linebuf;
940 Цикл с условием — while (!IS_NEW_LINE((*token)))
941   Обновляет token операцией += с strspn(token, " \t")
942   Если ((0 == strncmp(token, "-blendu", 7)) && IS_SPACE((token[7])))
943     Обновляет token операцией += с 8
944     Записывает в texopt->blendu значение parseOnOff(&token, /* default */ true)
945   Иначе
945     Если ((0 == strncmp(token, "-blendv", 7)) && IS_SPACE((token[7])))
946       Обновляет token операцией += с 8
947       Записывает в texopt->blendv значение parseOnOff(&token, /* default */ true)
948     Иначе
948       Если ((0 == strncmp(token, "-clamp", 6)) && IS_SPACE((token[6])))
949         Обновляет token операцией += с 7
950         Записывает в texopt->clamp значение parseOnOff(&token, /* default */ true)
951       Иначе
951         Если ((0 == strncmp(token, "-boost", 6)) && IS_SPACE((token[6])))
952           Обновляет token операцией += с 7
953           Записывает в texopt->sharpness значение parseReal(&token, 1.0)
954         Иначе
954           Если ((0 == strncmp(token, "-bm", 3)) && IS_SPACE((token[3])))
955             Обновляет token операцией += с 4
956             Записывает в texopt->bump_multiplier значение parseReal(&token, 1.0)
957           Иначе
957             Если ((0 == strncmp(token, "-o", 2)) && IS_SPACE((token[2])))
958               Обновляет token операцией += с 3
959               Вызывает parseReal3(&(texopt->origin_offset[0]), &(texopt->origin_offset[1]), &(texopt->origin_offset[2]), &token)
961             Иначе
961               Если ((0 == strncmp(token, "-s", 2)) && IS_SPACE((token[2])))
962                 Обновляет token операцией += с 3
963                 Вызывает parseReal3(&(texopt->scale[0]), &(texopt->scale[1]), &(texopt->scale[2]), &token, 1.0, 1.0, 1.0)
965               Иначе
965                 Если ((0 == strncmp(token, "-t", 2)) && IS_SPACE((token[2])))
966                   Обновляет token операцией += с 3
967                   Вызывает parseReal3(&(texopt->turbulence[0]), &(texopt->turbulence[1]), &(texopt->turbulence[2]), &token)
969                 Иначе
969                   Если ((0 == strncmp(token, "-type", 5)) && IS_SPACE((token[5])))
970                     Обновляет token операцией += с 5
971                     Записывает в texopt->type значение parseTextureType((&token), TEXTURE_TYPE_NONE)
972                   Иначе
972                     Если ((0 == strncmp(token, "-imfchan", 8)) && IS_SPACE((token[8])))
973                       Обновляет token операцией += с 9
974                       Обновляет token операцией += с strspn(token, " \t")
975                       Объявляет — const char *end = token + strcspn(token, " \t\r");
976                       Если ((end - token) == 1)
977                         Записывает в texopt->imfchan значение (*token)
979                       Записывает в token значение end
980                     Иначе
980                       Если ((0 == strncmp(token, "-mm", 3)) && IS_SPACE((token[3])))
981                         Обновляет token операцией += с 4
982                         Вызывает parseReal2(&(texopt->brightness), &(texopt->contrast), &token, 0.0, 1.0)
983                       Иначе
983                         Если ((0 == strncmp(token, "-colorspace", 11)) && IS_SPACE((token[11])))
985                           Обновляет token операцией += с 12
986                           Записывает в texopt->colorspace значение parseString(&token)
987                         Иначе
989                           Ветка препроцессора — #if 0
990                             Объявляет — size_t len = strcspn(token, " \t\r");
991                             Записывает в texture_name значение std::string(token, token + len)
992                             Обновляет token операцией += с len
994                             Обновляет token операцией += с strspn(token, " \t")
995                             Ветка препроцессора — #else
998                               Записывает в texture_name значение std::string(token)
999                               Обновляет token операцией += с texture_name.length()
1002                           Записывает в found_texname значение true
1006 Если (found_texname)
1007   Записывает в (*texname) значение texture_name
1008   Возвращает true
1009 Иначе
1010   Возвращает false
```

<a id="sym-1838516"></a>

## tinyobj::InitMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1014 · function

```
void tinyobj::InitMaterial(material_t * material)
```

AST · строки 1014–1050

```
1015 Записывает в material->name значение ""
1016 Записывает в material->ambient_texname значение ""
1017 Записывает в material->diffuse_texname значение ""
1018 Записывает в material->specular_texname значение ""
1019 Записывает в material->specular_highlight_texname значение ""
1020 Записывает в material->bump_texname значение ""
1021 Записывает в material->displacement_texname значение ""
1022 Записывает в material->reflection_texname значение ""
1023 Записывает в material->alpha_texname значение ""
1024 Цикл — for (int i = 0; i < 3; i++)
1025   Записывает в material->ambient[i] значение static_cast<real_t>(0.0)
1026   Записывает в material->diffuse[i] значение static_cast<real_t>(0.0)
1027   Записывает в material->specular[i] значение static_cast<real_t>(0.0)
1028   Записывает в material->transmittance[i] значение static_cast<real_t>(0.0)
1029   Записывает в material->emission[i] значение static_cast<real_t>(0.0)
1031 Записывает в material->illum значение 0
1032 Записывает в material->dissolve значение static_cast<real_t>(1.0)
1033 Записывает в material->shininess значение static_cast<real_t>(1.0)
1034 Записывает в material->ior значение static_cast<real_t>(1.0)
1036 Записывает в material->roughness значение static_cast<real_t>(0.0)
1037 Записывает в material->metallic значение static_cast<real_t>(0.0)
1038 Записывает в material->sheen значение static_cast<real_t>(0.0)
1039 Записывает в material->clearcoat_thickness значение static_cast<real_t>(0.0)
1040 Записывает в material->clearcoat_roughness значение static_cast<real_t>(0.0)
1041 Записывает в material->anisotropy_rotation значение static_cast<real_t>(0.0)
1042 Записывает в material->anisotropy значение static_cast<real_t>(0.0)
1043 Записывает в material->roughness_texname значение ""
1044 Записывает в material->metallic_texname значение ""
1045 Записывает в material->sheen_texname значение ""
1046 Записывает в material->emissive_texname значение ""
1047 Записывает в material->normal_texname значение ""
1049 Вызывает material->unknown_parameter.clear()
```

<a id="sym-1838517"></a>

## tinyobj::pnpoly

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1054 · function

```
int tinyobj::pnpoly(int nvert,T * vertx,T * verty,T testx,T testy)
```

AST · строки 1054–1064

```
1055 Объявляет — int i, j, c = 0;
1056 Цикл — for (i = 0, j = nvert - 1; i < nvert; j = i++)
1057   Если (((verty[i] > testy) != (verty[j] > testy)) && (testx < (vertx[j] - vertx[i]) * (testy - verty[i]) / (verty[j] - verty[i]) + vertx[i]))
1061     Записывает в c значение !c
1063 Возвращает c
```

<a id="sym-1838518"></a>

## tinyobj::exportGroupsToShape

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1067 · function

```
bool tinyobj::exportGroupsToShape(shape_t * shape,const std::vector<face_t> & faceGroup,std::vector<int> & lineGroup,const std::vector<tag_t> & tags,const int material_id,const std::string & name,bool triangulate,const std::vector<real_t> & v)
```

AST · строки 1067–1312

```
1074 Если (faceGroup.empty() && lineGroup.empty())
1075   Возвращает false
1078 Если (!faceGroup.empty())
1080   Цикл — for (size_t i = 0; i < faceGroup.size(); i++)
1081     Объявляет — const face_t &face = faceGroup[i];
1083     Объявляет — size_t npolys = face.vertex_indices.size();
1085     Если (npolys < 3)
1087       Переходит к следующей итерации — continue;
1090     Объявляет — vertex_index_t i0 = face.vertex_indices[0];
1091     Объявляет — vertex_index_t i1(-1);
1092     Объявляет — vertex_index_t i2 = face.vertex_indices[1];
1094     Если (triangulate)
1096       Объявляет — size_t axes[2] = {1, 2};
1097       Цикл — for (size_t k = 0; k < npolys; ++k)
1098         Записывает в i0 значение face.vertex_indices[(k + 0) % npolys]
1099         Записывает в i1 значение face.vertex_indices[(k + 1) % npolys]
1100         Записывает в i2 значение face.vertex_indices[(k + 2) % npolys]
1101         Объявляет — size_t vi0 = size_t(i0.v_idx);
1102         Объявляет — size_t vi1 = size_t(i1.v_idx);
1103         Объявляет — size_t vi2 = size_t(i2.v_idx);
1105         Если (((3 * vi0 + 2) >= v.size()) || ((3 * vi1 + 2) >= v.size()) || ((3 * vi2 + 2) >= v.size()))
1109           Переходит к следующей итерации — continue;
1111         Объявляет — real_t v0x = v[vi0 * 3 + 0];
1112         Объявляет — real_t v0y = v[vi0 * 3 + 1];
1113         Объявляет — real_t v0z = v[vi0 * 3 + 2];
1114         Объявляет — real_t v1x = v[vi1 * 3 + 0];
1115         Объявляет — real_t v1y = v[vi1 * 3 + 1];
1116         Объявляет — real_t v1z = v[vi1 * 3 + 2];
1117         Объявляет — real_t v2x = v[vi2 * 3 + 0];
1118         Объявляет — real_t v2y = v[vi2 * 3 + 1];
1119         Объявляет — real_t v2z = v[vi2 * 3 + 2];
1120         Объявляет — real_t e0x = v1x - v0x;
1121         Объявляет — real_t e0y = v1y - v0y;
1122         Объявляет — real_t e0z = v1z - v0z;
1123         Объявляет — real_t e1x = v2x - v1x;
1124         Объявляет — real_t e1y = v2y - v1y;
1125         Объявляет — real_t e1z = v2z - v1z;
1126         Объявляет — real_t cx = std::fabs(e0y * e1z - e0z * e1y);
1127         Объявляет — real_t cy = std::fabs(e0z * e1x - e0x * e1z);
1128         Объявляет — real_t cz = std::fabs(e0x * e1y - e0y * e1x);
1129         Объявляет — const real_t epsilon = std::numeric_limits<real_t>::epsilon();
1130         Если (cx > epsilon || cy > epsilon || cz > epsilon)
1132           Если (cx > cy && cx > cz)
1133           Иначе
1134             Записывает в axes[0] значение 0
1135             Если (cz > cx && cz > cy)
1135               Записывает в axes[1] значение 1
1137           Выходит из ближайшего цикла или switch — break;
1141       Объявляет — real_t area = 0;
1142       Цикл — for (size_t k = 0; k < npolys; ++k)
1143         Записывает в i0 значение face.vertex_indices[(k + 0) % npolys]
1144         Записывает в i1 значение face.vertex_indices[(k + 1) % npolys]
1145         Объявляет — size_t vi0 = size_t(i0.v_idx);
1146         Объявляет — size_t vi1 = size_t(i1.v_idx);
1147         Если (((vi0 * 3 + axes[0]) >= v.size()) || ((vi0 * 3 + axes[1]) >= v.size()) || ((vi1 * 3 + axes[0]) >= v.size()) || ((vi1 * 3 + axes[1]) >= v.size()))
1152           Переходит к следующей итерации — continue;
1154         Объявляет — real_t v0x = v[vi0 * 3 + axes[0]];
1155         Объявляет — real_t v0y = v[vi0 * 3 + axes[1]];
1156         Объявляет — real_t v1x = v[vi1 * 3 + axes[0]];
1157         Объявляет — real_t v1y = v[vi1 * 3 + axes[1]];
1158         Обновляет area операцией += с (v0x * v1y - v0y * v1x) * static_cast<real_t>(0.5)
1161       Объявляет — int maxRounds = 10;
1164       Объявляет — face_t remainingFace = face;
1165       Объявляет — size_t guess_vert = 0;
1166       Объявляет — vertex_index_t ind[3];
1167       Объявляет — real_t vx[3];
1168       Объявляет — real_t vy[3];
1169       Цикл с условием — while (remainingFace.vertex_indices.size() > 3 && maxRounds > 0)
1170         Записывает в npolys значение remainingFace.vertex_indices.size()
1171         Если (guess_vert >= npolys)
1172           Обновляет maxRounds операцией -= с 1
1173           Обновляет guess_vert операцией -= с npolys
1175         Цикл — for (size_t k = 0; k < 3; k++)
1176           Записывает в ind[k] значение remainingFace.vertex_indices[(guess_vert + k) % npolys]
1177           Объявляет — size_t vi = size_t(ind[k].v_idx);
1178           Если (((vi * 3 + axes[0]) >= v.size()) || ((vi * 3 + axes[1]) >= v.size()))
1181             Записывает в vx[k] значение static_cast<real_t>(0.0)
1182             Записывает в vy[k] значение static_cast<real_t>(0.0)
1183           Иначе
1184             Записывает в vx[k] значение v[vi * 3 + axes[0]]
1185             Записывает в vy[k] значение v[vi * 3 + axes[1]]
1188         Объявляет — real_t e0x = vx[1] - vx[0];
1189         Объявляет — real_t e0y = vy[1] - vy[0];
1190         Объявляет — real_t e1x = vx[2] - vx[1];
1191         Объявляет — real_t e1y = vy[2] - vy[1];
1192         Объявляет — real_t cross = e0x * e1y - e0y * e1x;
1194         Если (cross * area < static_cast<real_t>(0.0))
1195           Обновляет guess_vert операцией += с 1
1196           Переходит к следующей итерации — continue;
1200         Объявляет — bool overlap = false;
1201         Цикл — for (size_t otherVert = 3; otherVert < npolys; ++otherVert)
1202           Объявляет — size_t idx = (guess_vert + otherVert) % npolys;
1204           Если (idx >= remainingFace.vertex_indices.size())
1206             Переходит к следующей итерации — continue;
1209           Объявляет — size_t ovi = size_t(remainingFace.vertex_indices[idx].v_idx);
1211           Если (((ovi * 3 + axes[0]) >= v.size()) || ((ovi * 3 + axes[1]) >= v.size()))
1214             Переходит к следующей итерации — continue;
1216           Объявляет — real_t tx = v[ovi * 3 + axes[0]];
1217           Объявляет — real_t ty = v[ovi * 3 + axes[1]];
1218           Если (pnpoly(3, vx, vy, tx, ty))
1219             Записывает в overlap значение true
1220             Выходит из ближайшего цикла или switch — break;
1224         Если (overlap)
1225           Обновляет guess_vert операцией += с 1
1226           Переходит к следующей итерации — continue;
1231         Объявляет — index_t idx0, idx1, idx2;
1232         Записывает в idx0.vertex_index значение ind[0].v_idx
1233         Записывает в idx0.normal_index значение ind[0].vn_idx
1234         Записывает в idx0.texcoord_index значение ind[0].vt_idx
1235         Записывает в idx1.vertex_index значение ind[1].v_idx
1236         Записывает в idx1.normal_index значение ind[1].vn_idx
1237         Записывает в idx1.texcoord_index значение ind[1].vt_idx
1238         Записывает в idx2.vertex_index значение ind[2].v_idx
1239         Записывает в idx2.normal_index значение ind[2].vn_idx
1240         Записывает в idx2.texcoord_index значение ind[2].vt_idx
1242         Вызывает shape->mesh.indices.push_back(idx0)
1243         Вызывает shape->mesh.indices.push_back(idx1)
1244         Вызывает shape->mesh.indices.push_back(idx2)
1246         Вызывает shape->mesh.num_face_vertices.push_back(3)
1247         Вызывает shape->mesh.material_ids.push_back(material_id)
1248         Вызывает shape->mesh.smoothing_group_ids.push_back(face.smoothing_group_id)
1252         Объявляет — size_t removed_vert_index = (guess_vert + 1) % npolys;
1253         Цикл с условием — while (removed_vert_index + 1 < npolys)
1254           Записывает в remainingFace.vertex_indices[removed_vert_index] значение remainingFace.vertex_indices[removed_vert_index + 1]
1256           Обновляет removed_vert_index операцией += с 1
1258         Вызывает remainingFace.vertex_indices.pop_back()
1261       Если (remainingFace.vertex_indices.size() == 3)
1262         Записывает в i0 значение remainingFace.vertex_indices[0]
1263         Записывает в i1 значение remainingFace.vertex_indices[1]
1264         Записывает в i2 значение remainingFace.vertex_indices[2]
1266         Объявляет — index_t idx0, idx1, idx2;
1267         Записывает в idx0.vertex_index значение i0.v_idx
1268         Записывает в idx0.normal_index значение i0.vn_idx
1269         Записывает в idx0.texcoord_index значение i0.vt_idx
1270         Записывает в idx1.vertex_index значение i1.v_idx
1271         Записывает в idx1.normal_index значение i1.vn_idx
1272         Записывает в idx1.texcoord_index значение i1.vt_idx
1273         Записывает в idx2.vertex_index значение i2.v_idx
1274         Записывает в idx2.normal_index значение i2.vn_idx
1275         Записывает в idx2.texcoord_index значение i2.vt_idx
1277         Вызывает shape->mesh.indices.push_back(idx0)
1278         Вызывает shape->mesh.indices.push_back(idx1)
1279         Вызывает shape->mesh.indices.push_back(idx2)
1281         Вызывает shape->mesh.num_face_vertices.push_back(3)
1282         Вызывает shape->mesh.material_ids.push_back(material_id)
1283         Вызывает shape->mesh.smoothing_group_ids.push_back(face.smoothing_group_id)
1286     Иначе
1287       Цикл — for (size_t k = 0; k < npolys; k++)
1288         Объявляет — index_t idx;
1289         Записывает в idx.vertex_index значение face.vertex_indices[k].v_idx
1290         Записывает в idx.normal_index значение face.vertex_indices[k].vn_idx
1291         Записывает в idx.texcoord_index значение face.vertex_indices[k].vt_idx
1292         Вызывает shape->mesh.indices.push_back(idx)
1295       Вызывает shape->mesh.num_face_vertices.push_back( static_cast<unsigned char>(npolys))
1297       Вызывает shape->mesh.material_ids.push_back(material_id)
1298       Вызывает shape->mesh.smoothing_group_ids.push_back( face.smoothing_group_id)
1303   Записывает в shape->name значение name
1304   Записывает в shape->mesh.tags значение tags
1307 Если (!lineGroup.empty())
1308   Вызывает shape->path.indices.swap(lineGroup)
1311 Возвращает true
```

<a id="sym-1838519"></a>

## tinyobj::SplitString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1316 · function

```
void tinyobj::SplitString(const std::string & s,char delim,std::vector<std::string> & elems)
```

AST · строки 1316–1324

```
1318 Объявляет — std::stringstream ss;
1319 Вызывает ss.str(s)
1320 Объявляет — std::string item;
1321 Цикл с условием — while (std::getline(ss, item, delim))
1322   Вызывает elems.push_back(item)
```

<a id="sym-1838520"></a>

## tinyobj::LoadMtl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1326 · function

```
void tinyobj::LoadMtl(std::map<std::string,int> * material_map,std::vector<material_t> * materials,std::istream * inStream,std::string * warning,std::string * err)
```

AST · строки 1326–1716

```
1329 Операция — (void)err
1332 Объявляет — material_t material;
1333 Вызывает InitMaterial(&material)
1336 Объявляет — bool has_d = false;
1337 Объявляет — bool has_tr = false;
1339 Объявляет — std::stringstream warn_ss;
1341 Объявляет — size_t line_no = 0;
1342 Объявляет — std::string linebuf;
1343 Цикл с условием — while (inStream->peek() != -1)
1344   Вызывает safeGetline(*inStream, linebuf)
1345   Операция — line_no++
1348   Если (linebuf.size() > 0)
1349     Записывает в linebuf значение linebuf.substr(0, linebuf.find_last_not_of(" \t") + 1)
1353   Если (linebuf.size() > 0)
1354     Если (linebuf[linebuf.size() - 1] == '\n')
1355       Вызывает linebuf.erase(linebuf.size() - 1)
1357   Если (linebuf.size() > 0)
1358     Если (linebuf[linebuf.size() - 1] == '\r')
1359       Вызывает linebuf.erase(linebuf.size() - 1)
1363   Если (linebuf.empty())
1364     Переходит к следующей итерации — continue;
1368   Объявляет — const char *token = linebuf.c_str();
1369   Обновляет token операцией += с strspn(token, " \t")
1371   Вызывает assert(token)
1372   Если (token[0] == '\0')
1372     Переходит к следующей итерации — continue;
1374   Если (token[0] == '#')
1374     Переходит к следующей итерации — continue;
1377   Если ((0 == strncmp(token, "newmtl", 6)) && IS_SPACE((token[6])))
1379     Если (!material.name.empty())
1380       Вызывает material_map->insert(std::pair<std::string, int>( material.name, static_cast<int>(materials->size())))
1382       Вызывает materials->push_back(material)
1386     Вызывает InitMaterial(&material)
1388     Записывает в has_d значение false
1389     Записывает в has_tr значение false
1392     Обновляет token операцией += с 7
1394     Объявляет — std::stringstream sstr;
1395     Операция — sstr << token
1396     Записывает в material.name значение sstr.str()
1398     Переходит к следующей итерации — continue;
1402   Если (token[0] == 'K' && token[1] == 'a' && IS_SPACE((token[2])))
1403     Обновляет token операцией += с 2
1404     Объявляет — real_t r, g, b;
1405     Вызывает parseReal3(&r, &g, &b, &token)
1406     Записывает в material.ambient[0] значение r
1407     Записывает в material.ambient[1] значение g
1408     Записывает в material.ambient[2] значение b
1409     Переходит к следующей итерации — continue;
1413   Если (token[0] == 'K' && token[1] == 'd' && IS_SPACE((token[2])))
1414     Обновляет token операцией += с 2
1415     Объявляет — real_t r, g, b;
1416     Вызывает parseReal3(&r, &g, &b, &token)
1417     Записывает в material.diffuse[0] значение r
1418     Записывает в material.diffuse[1] значение g
1419     Записывает в material.diffuse[2] значение b
1420     Переходит к следующей итерации — continue;
1424   Если (token[0] == 'K' && token[1] == 's' && IS_SPACE((token[2])))
1425     Обновляет token операцией += с 2
1426     Объявляет — real_t r, g, b;
1427     Вызывает parseReal3(&r, &g, &b, &token)
1428     Записывает в material.specular[0] значение r
1429     Записывает в material.specular[1] значение g
1430     Записывает в material.specular[2] значение b
1431     Переходит к следующей итерации — continue;
1435   Если ((token[0] == 'K' && token[1] == 't' && IS_SPACE((token[2]))) || (token[0] == 'T' && token[1] == 'f' && IS_SPACE((token[2]))))
1437     Обновляет token операцией += с 2
1438     Объявляет — real_t r, g, b;
1439     Вызывает parseReal3(&r, &g, &b, &token)
1440     Записывает в material.transmittance[0] значение r
1441     Записывает в material.transmittance[1] значение g
1442     Записывает в material.transmittance[2] значение b
1443     Переходит к следующей итерации — continue;
1447   Если (token[0] == 'N' && token[1] == 'i' && IS_SPACE((token[2])))
1448     Обновляет token операцией += с 2
1449     Записывает в material.ior значение parseReal(&token)
1450     Переходит к следующей итерации — continue;
1454   Если (token[0] == 'K' && token[1] == 'e' && IS_SPACE(token[2]))
1455     Обновляет token операцией += с 2
1456     Объявляет — real_t r, g, b;
1457     Вызывает parseReal3(&r, &g, &b, &token)
1458     Записывает в material.emission[0] значение r
1459     Записывает в material.emission[1] значение g
1460     Записывает в material.emission[2] значение b
1461     Переходит к следующей итерации — continue;
1465   Если (token[0] == 'N' && token[1] == 's' && IS_SPACE(token[2]))
1466     Обновляет token операцией += с 2
1467     Записывает в material.shininess значение parseReal(&token)
1468     Переходит к следующей итерации — continue;
1472   Если (0 == strncmp(token, "illum", 5) && IS_SPACE(token[5]))
1473     Обновляет token операцией += с 6
1474     Записывает в material.illum значение parseInt(&token)
1475     Переходит к следующей итерации — continue;
1479   Если ((token[0] == 'd' && IS_SPACE(token[1])))
1480     Обновляет token операцией += с 1
1481     Записывает в material.dissolve значение parseReal(&token)
1483     Если (has_tr)
1484       Операция — warn_ss << "Both `d` and `Tr` parameters defined for \"" << material.name << "\". Use the value of `d` for dissolve (line " << line_no << " in .mtl.)" << std::endl
1489     Записывает в has_d значение true
1490     Переходит к следующей итерации — continue;
1492   Если (token[0] == 'T' && token[1] == 'r' && IS_SPACE(token[2]))
1493     Обновляет token операцией += с 2
1494     Если (has_d)
1496       Операция — warn_ss << "Both `d` and `Tr` parameters defined for \"" << material.name << "\". Use the value of `d` for dissolve (line " << line_no << " in .mtl.)" << std::endl
1500     Иначе
1504       Записывает в material.dissolve значение static_cast<real_t>(1.0) - parseReal(&token)
1506     Записывает в has_tr значение true
1507     Переходит к следующей итерации — continue;
1511   Если (token[0] == 'P' && token[1] == 'r' && IS_SPACE(token[2]))
1512     Обновляет token операцией += с 2
1513     Записывает в material.roughness значение parseReal(&token)
1514     Переходит к следующей итерации — continue;
1518   Если (token[0] == 'P' && token[1] == 'm' && IS_SPACE(token[2]))
1519     Обновляет token операцией += с 2
1520     Записывает в material.metallic значение parseReal(&token)
1521     Переходит к следующей итерации — continue;
1525   Если (token[0] == 'P' && token[1] == 's' && IS_SPACE(token[2]))
1526     Обновляет token операцией += с 2
1527     Записывает в material.sheen значение parseReal(&token)
1528     Переходит к следующей итерации — continue;
1532   Если (token[0] == 'P' && token[1] == 'c' && IS_SPACE(token[2]))
1533     Обновляет token операцией += с 2
1534     Записывает в material.clearcoat_thickness значение parseReal(&token)
1535     Переходит к следующей итерации — continue;
1539   Если ((0 == strncmp(token, "Pcr", 3)) && IS_SPACE(token[3]))
1540     Обновляет token операцией += с 4
1541     Записывает в material.clearcoat_roughness значение parseReal(&token)
1542     Переходит к следующей итерации — continue;
1546   Если ((0 == strncmp(token, "aniso", 5)) && IS_SPACE(token[5]))
1547     Обновляет token операцией += с 6
1548     Записывает в material.anisotropy значение parseReal(&token)
1549     Переходит к следующей итерации — continue;
1553   Если ((0 == strncmp(token, "anisor", 6)) && IS_SPACE(token[6]))
1554     Обновляет token операцией += с 7
1555     Записывает в material.anisotropy_rotation значение parseReal(&token)
1556     Переходит к следующей итерации — continue;
1560   Если ((0 == strncmp(token, "map_Ka", 6)) && IS_SPACE(token[6]))
1561     Обновляет token операцией += с 7
1562     Вызывает ParseTextureNameAndOption(&(material.ambient_texname), &(material.ambient_texopt), token, /* is_bump */ false)
1565     Переходит к следующей итерации — continue;
1569   Если ((0 == strncmp(token, "map_Kd", 6)) && IS_SPACE(token[6]))
1570     Обновляет token операцией += с 7
1571     Вызывает ParseTextureNameAndOption(&(material.diffuse_texname), &(material.diffuse_texopt), token, /* is_bump */ false)
1574     Переходит к следующей итерации — continue;
1578   Если ((0 == strncmp(token, "map_Ks", 6)) && IS_SPACE(token[6]))
1579     Обновляет token операцией += с 7
1580     Вызывает ParseTextureNameAndOption(&(material.specular_texname), &(material.specular_texopt), token, /* is_bump */ false)
1583     Переходит к следующей итерации — continue;
1587   Если ((0 == strncmp(token, "map_Ns", 6)) && IS_SPACE(token[6]))
1588     Обновляет token операцией += с 7
1589     Вызывает ParseTextureNameAndOption(&(material.specular_highlight_texname), &(material.specular_highlight_texopt), token, /* is_bump */ false)
1592     Переходит к следующей итерации — continue;
1596   Если ((0 == strncmp(token, "map_bump", 8)) && IS_SPACE(token[8]))
1597     Обновляет token операцией += с 9
1598     Вызывает ParseTextureNameAndOption(&(material.bump_texname), &(material.bump_texopt), token, /* is_bump */ true)
1601     Переходит к следующей итерации — continue;
1605   Если ((0 == strncmp(token, "map_Bump", 8)) && IS_SPACE(token[8]))
1606     Обновляет token операцией += с 9
1607     Вызывает ParseTextureNameAndOption(&(material.bump_texname), &(material.bump_texopt), token, /* is_bump */ true)
1610     Переходит к следующей итерации — continue;
1614   Если ((0 == strncmp(token, "bump", 4)) && IS_SPACE(token[4]))
1615     Обновляет token операцией += с 5
1616     Вызывает ParseTextureNameAndOption(&(material.bump_texname), &(material.bump_texopt), token, /* is_bump */ true)
1619     Переходит к следующей итерации — continue;
1623   Если ((0 == strncmp(token, "map_d", 5)) && IS_SPACE(token[5]))
1624     Обновляет token операцией += с 6
1625     Записывает в material.alpha_texname значение token
1626     Вызывает ParseTextureNameAndOption(&(material.alpha_texname), &(material.alpha_texopt), token, /* is_bump */ false)
1629     Переходит к следующей итерации — continue;
1633   Если ((0 == strncmp(token, "disp", 4)) && IS_SPACE(token[4]))
1634     Обновляет token операцией += с 5
1635     Вызывает ParseTextureNameAndOption(&(material.displacement_texname), &(material.displacement_texopt), token, /* is_bump */ false)
1638     Переходит к следующей итерации — continue;
1642   Если ((0 == strncmp(token, "refl", 4)) && IS_SPACE(token[4]))
1643     Обновляет token операцией += с 5
1644     Вызывает ParseTextureNameAndOption(&(material.reflection_texname), &(material.reflection_texopt), token, /* is_bump */ false)
1647     Переходит к следующей итерации — continue;
1651   Если ((0 == strncmp(token, "map_Pr", 6)) && IS_SPACE(token[6]))
1652     Обновляет token операцией += с 7
1653     Вызывает ParseTextureNameAndOption(&(material.roughness_texname), &(material.roughness_texopt), token, /* is_bump */ false)
1656     Переходит к следующей итерации — continue;
1660   Если ((0 == strncmp(token, "map_Pm", 6)) && IS_SPACE(token[6]))
1661     Обновляет token операцией += с 7
1662     Вызывает ParseTextureNameAndOption(&(material.metallic_texname), &(material.metallic_texopt), token, /* is_bump */ false)
1665     Переходит к следующей итерации — continue;
1669   Если ((0 == strncmp(token, "map_Ps", 6)) && IS_SPACE(token[6]))
1670     Обновляет token операцией += с 7
1671     Вызывает ParseTextureNameAndOption(&(material.sheen_texname), &(material.sheen_texopt), token, /* is_bump */ false)
1674     Переходит к следующей итерации — continue;
1678   Если ((0 == strncmp(token, "map_Ke", 6)) && IS_SPACE(token[6]))
1679     Обновляет token операцией += с 7
1680     Вызывает ParseTextureNameAndOption(&(material.emissive_texname), &(material.emissive_texopt), token, /* is_bump */ false)
1683     Переходит к следующей итерации — continue;
1687   Если ((0 == strncmp(token, "norm", 4)) && IS_SPACE(token[4]))
1688     Обновляет token операцией += с 5
1689     Вызывает ParseTextureNameAndOption( &(material.normal_texname), &(material.normal_texopt), token, /* is_bump */ false)
1692     Переходит к следующей итерации — continue;
1696   Объявляет — const char *_space = strchr(token, ' ');
1697   Если (!_space)
1698     Записывает в _space значение strchr(token, '\t')
1700   Если (_space)
1701     Объявляет — std::ptrdiff_t len = _space - token;
1702     Объявляет — std::string key(token, static_cast<size_t>(len));
1703     Объявляет — std::string value = _space + 1;
1704     Вызывает material.unknown_parameter.insert( std::pair<std::string, std::string>(key, value))
1709 Вызывает material_map->insert(std::pair<std::string, int>( material.name, static_cast<int>(materials->size())))
1711 Вызывает materials->push_back(material)
1713 Если (warning)
1714   Записывает в (*warning) значение warn_ss.str()
```

<a id="sym-1838521"></a>

## tinyobj::MaterialFileReader::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1718 · function

```
bool tinyobj::MaterialFileReader::operator ()(const std::string & matId,std::vector<material_t> * materials,std::map<std::string,int> * matMap,std::string * warn,std::string * err)
```

AST · строки 1718–1743

```
1722 Объявляет — std::string filepath;
1724 Если (!m_mtlBaseDir.empty())
1725   Записывает в filepath значение std::string(m_mtlBaseDir) + matId
1726 Иначе
1727   Записывает в filepath значение matId
1730 Объявляет — std::ifstream matIStream(filepath.c_str());
1731 Если (!matIStream)
1732   Объявляет — std::stringstream ss;
1733   Операция — ss << "Material file [ " << filepath << " ] not found." << std::endl
1734   Если (warn)
1735     Обновляет (*warn) операцией += с ss.str()
1737   Возвращает false
1740 Вызывает LoadMtl(matMap, materials, &matIStream, warn, err)
1742 Возвращает true
```

<a id="sym-1838522"></a>

## tinyobj::MaterialStreamReader::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1745 · function

```
bool tinyobj::MaterialStreamReader::operator ()(const std::string & matId,std::vector<material_t> * materials,std::map<std::string,int> * matMap,std::string * warn,std::string * err)
```

AST · строки 1745–1763

```
1749 Операция — (void)err
1750 Операция — (void)matId
1751 Если (!m_inStream)
1752   Объявляет — std::stringstream ss;
1753   Операция — ss << "Material stream in error state. " << std::endl
1754   Если (warn)
1755     Обновляет (*warn) операцией += с ss.str()
1757   Возвращает false
1760 Вызывает LoadMtl(matMap, materials, &m_inStream, warn, err)
1762 Возвращает true
```

<a id="sym-1838523"></a>

## tinyobj::LoadObj

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1765 · function

```
bool tinyobj::LoadObj(attrib_t * attrib,std::vector<shape_t> * shapes,std::vector<material_t> * materials,std::string * warn,std::string * err,const char * filename,const char * mtl_basedir,bool trianglulate,bool default_vcols_fallback)
```

AST · строки 1765–1799

```
1769 Вызывает attrib->vertices.clear()
1770 Вызывает attrib->normals.clear()
1771 Вызывает attrib->texcoords.clear()
1772 Вызывает attrib->colors.clear()
1773 Вызывает shapes->clear()
1775 Объявляет — std::stringstream errss;
1777 Объявляет — std::ifstream ifs(filename);
1778 Если (!ifs)
1779   Операция — errss << "Cannot open file [" << filename << "]" << std::endl
1780   Если (err)
1781     Записывает в (*err) значение errss.str()
1783   Возвращает false
1786 Объявляет — std::string baseDir = mtl_basedir ? mtl_basedir : "";
1787 Если (!baseDir.empty())
1788   Ветка препроцессора — #ifndef _WIN32
1789     Объявляет — const char dirsep = '/';
1790     Ветка препроцессора — #else
1791       Объявляет — const char dirsep = '\\';
1793   Если (baseDir[baseDir.length() - 1] != dirsep)
1793     Обновляет baseDir операцией += с dirsep
1795 Объявляет — MaterialFileReader matFileReader(baseDir);
1797 Возвращает LoadObj(attrib, shapes, materials, warn, err, &ifs, &matFileReader, trianglulate, default_vcols_fallback)
```

<a id="sym-1838524"></a>

## tinyobj::LoadObj

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 1801 · function

```
bool tinyobj::LoadObj(attrib_t * attrib,std::vector<shape_t> * shapes,std::vector<material_t> * materials,std::string * warn,std::string * err,std::istream * inStream,MaterialReader * readMatFn,bool triangulate,bool default_vcols_fallback)
```

AST · строки 1801–2261

```
1806 Объявляет — std::stringstream errss;
1808 Объявляет — std::vector<real_t> v;
1809 Объявляет — std::vector<real_t> vn;
1810 Объявляет — std::vector<real_t> vt;
1811 Объявляет — std::vector<real_t> vc;
1812 Объявляет — std::vector<tag_t> tags;
1813 Объявляет — std::vector<face_t> faceGroup;
1814 Объявляет — std::vector<int> lineGroup;
1815 Объявляет — std::string name;
1818 Объявляет — std::map<std::string, int> material_map;
1819 Объявляет — int material = -1;
1822 Объявляет — unsigned int current_smoothing_id = 0;
1825 Объявляет — int greatest_v_idx = -1;
1826 Объявляет — int greatest_vn_idx = -1;
1827 Объявляет — int greatest_vt_idx = -1;
1829 Объявляет — shape_t shape;
1831 Объявляет — bool found_all_colors = true;
1833 Объявляет — size_t line_num = 0;
1834 Объявляет — std::string linebuf;
1835 Цикл с условием — while (inStream->peek() != -1)
1836   Вызывает safeGetline(*inStream, linebuf)
1838   Операция — line_num++
1841   Если (linebuf.size() > 0)
1842     Если (linebuf[linebuf.size() - 1] == '\n')
1843       Вызывает linebuf.erase(linebuf.size() - 1)
1845   Если (linebuf.size() > 0)
1846     Если (linebuf[linebuf.size() - 1] == '\r')
1847       Вызывает linebuf.erase(linebuf.size() - 1)
1851   Если (linebuf.empty())
1852     Переходит к следующей итерации — continue;
1856   Объявляет — const char *token = linebuf.c_str();
1857   Обновляет token операцией += с strspn(token, " \t")
1859   Вызывает assert(token)
1860   Если (token[0] == '\0')
1860     Переходит к следующей итерации — continue;
1862   Если (token[0] == '#')
1862     Переходит к следующей итерации — continue;
1865   Если (token[0] == 'v' && IS_SPACE((token[1])))
1866     Обновляет token операцией += с 2
1867     Объявляет — real_t x, y, z;
1868     Объявляет — real_t r, g, b;
1870     Обновляет found_all_colors операцией &= с parseVertexWithColor(&x, &y, &z, &r, &g, &b, &token)
1872     Вызывает v.push_back(x)
1873     Вызывает v.push_back(y)
1874     Вызывает v.push_back(z)
1876     Если (found_all_colors || default_vcols_fallback)
1877       Вызывает vc.push_back(r)
1878       Вызывает vc.push_back(g)
1879       Вызывает vc.push_back(b)
1882     Переходит к следующей итерации — continue;
1886   Если (token[0] == 'v' && token[1] == 'n' && IS_SPACE((token[2])))
1887     Обновляет token операцией += с 3
1888     Объявляет — real_t x, y, z;
1889     Вызывает parseReal3(&x, &y, &z, &token)
1890     Вызывает vn.push_back(x)
1891     Вызывает vn.push_back(y)
1892     Вызывает vn.push_back(z)
1893     Переходит к следующей итерации — continue;
1897   Если (token[0] == 'v' && token[1] == 't' && IS_SPACE((token[2])))
1898     Обновляет token операцией += с 3
1899     Объявляет — real_t x, y;
1900     Вызывает parseReal2(&x, &y, &token)
1901     Вызывает vt.push_back(x)
1902     Вызывает vt.push_back(y)
1903     Переходит к следующей итерации — continue;
1907   Если (token[0] == 'l' && IS_SPACE((token[1])))
1908     Обновляет token операцией += с 2
1910     Объявляет — line_t line_cache;
1911     Объявляет — bool end_line_bit = 0;
1912     Цикл с условием — while (!IS_NEW_LINE(token[0]))
1914       Объявляет — int idx;
1915       Вызывает fixIndex(parseInt(&token), 0, &idx)
1917       Объявляет — size_t n = strspn(token, " \t\r");
1918       Обновляет token операцией += с n
1920       Если (!end_line_bit)
1921         Записывает в line_cache.idx0 значение idx
1922       Иначе
1923         Записывает в line_cache.idx1 значение idx
1924         Вызывает lineGroup.push_back(line_cache.idx0)
1925         Вызывает lineGroup.push_back(line_cache.idx1)
1926         Записывает в line_cache значение line_t()
1928       Записывает в end_line_bit значение !end_line_bit
1931     Переходит к следующей итерации — continue;
1934   Если (token[0] == 'f' && IS_SPACE((token[1])))
1935     Обновляет token операцией += с 2
1936     Обновляет token операцией += с strspn(token, " \t")
1938     Объявляет — face_t face;
1940     Записывает в face.smoothing_group_id значение current_smoothing_id
1941     Вызывает face.vertex_indices.reserve(3)
1943     Цикл с условием — while (!IS_NEW_LINE(token[0]))
1944       Объявляет — vertex_index_t vi;
1945       Если (!parseTriple(&token, static_cast<int>(v.size() / 3), static_cast<int>(vn.size() / 3), static_cast<int>(vt.size() / 2), &vi))
1948         Если (err)
1949           Объявляет — std::stringstream ss;
1950           Операция — ss << "Failed parse `f' line(e.g. zero value for face index. line " << line_num << ".)\n"
1951           Обновляет (*err) операцией += с ss.str()
1953         Возвращает false
1956       Записывает в greatest_v_idx значение greatest_v_idx > vi.v_idx ? greatest_v_idx : vi.v_idx
1957       Записывает в greatest_vn_idx значение greatest_vn_idx > vi.vn_idx ? greatest_vn_idx : vi.vn_idx
1959       Записывает в greatest_vt_idx значение greatest_vt_idx > vi.vt_idx ? greatest_vt_idx : vi.vt_idx
1962       Вызывает face.vertex_indices.push_back(vi)
1963       Объявляет — size_t n = strspn(token, " \t\r");
1964       Обновляет token операцией += с n
1968     Вызывает faceGroup.push_back(face)
1970     Переходит к следующей итерации — continue;
1974   Если ((0 == strncmp(token, "usemtl", 6)) && IS_SPACE((token[6])))
1975     Обновляет token операцией += с 7
1976     Объявляет — std::stringstream ss;
1977     Операция — ss << token
1978     Объявляет — std::string namebuf = ss.str();
1980     Объявляет — int newMaterialId = -1;
1981     Если (material_map.find(namebuf) != material_map.end())
1982       Записывает в newMaterialId значение material_map[namebuf]
1983     Иначе
1987     Если (newMaterialId != material)
1991       Вызывает exportGroupsToShape(&shape, faceGroup, lineGroup, tags, material, name, triangulate, v)
1993       Вызывает faceGroup.clear()
1994       Записывает в material значение newMaterialId
1997     Переходит к следующей итерации — continue;
2001   Если ((0 == strncmp(token, "mtllib", 6)) && IS_SPACE((token[6])))
2002     Если (readMatFn)
2003       Обновляет token операцией += с 7
2005       Объявляет — std::vector<std::string> filenames;
2006       Вызывает SplitString(std::string(token), ' ', filenames)
2008       Если (filenames.empty())
2009         Если (warn)
2010           Объявляет — std::stringstream ss;
2011           Операция — ss << "Looks like empty filename for mtllib. Use default " "material (line " << line_num << ".)\n"
2014           Обновляет (*warn) операцией += с ss.str()
2016       Иначе
2017         Объявляет — bool found = false;
2018         Цикл — for (size_t s = 0; s < filenames.size(); s++)
2019           Объявляет — std::string warn_mtl;
2020           Объявляет — std::string err_mtl;
2021           Объявляет — bool ok = (*readMatFn)(filenames[s].c_str(), materials, &material_map, &warn_mtl, &err_mtl);
2023           Если (warn && (!warn_mtl.empty()))
2024             Обновляет (*warn) операцией += с warn_mtl
2027           Если (err && (!err_mtl.empty()))
2028             Обновляет (*err) операцией += с err_mtl
2031           Если (ok)
2032             Записывает в found значение true
2033             Выходит из ближайшего цикла или switch — break;
2037         Если (!found)
2038           Если (warn)
2039             Обновляет (*warn) операцией += с "Failed to load material file(s). Use default " "material.\n"
2047     Переходит к следующей итерации — continue;
2051   Если (token[0] == 'g' && IS_SPACE((token[1])))
2053     Объявляет — bool ret = exportGroupsToShape(&shape, faceGroup, lineGroup, tags, material, name, triangulate, v);
2055     Операция — (void)ret
2057     Если (shape.mesh.indices.size() > 0)
2058       Вызывает shapes->push_back(shape)
2061     Записывает в shape значение shape_t()
2064     Вызывает faceGroup.clear()
2066     Объявляет — std::vector<std::string> names;
2068     Цикл с условием — while (!IS_NEW_LINE(token[0]))
2069       Объявляет — std::string str = parseString(&token);
2070       Вызывает names.push_back(str)
2071       Обновляет token операцией += с strspn(token, " \t\r")
2076     Если (names.size() < 2)
2078       Если (warn)
2079         Объявляет — std::stringstream ss;
2080         Операция — ss << "Empty group name. line: " << line_num << "\n"
2081         Обновляет (*warn) операцией += с ss.str()
2082         Записывает в name значение ""
2084     Иначе
2085       Объявляет — std::stringstream ss;
2086       Операция — ss << names[1]
2092       Цикл — for (size_t i = 2; i < names.size(); i++)
2093         Операция — ss << " " << names[i]
2096       Записывает в name значение ss.str()
2099     Переходит к следующей итерации — continue;
2103   Если (token[0] == 'o' && IS_SPACE((token[1])))
2105     Объявляет — bool ret = exportGroupsToShape(&shape, faceGroup, lineGroup, tags, material, name, triangulate, v);
2107     Если (ret)
2108       Вызывает shapes->push_back(shape)
2112     Вызывает faceGroup.clear()
2113     Записывает в shape значение shape_t()
2116     Обновляет token операцией += с 2
2117     Объявляет — std::stringstream ss;
2118     Операция — ss << token
2119     Записывает в name значение ss.str()
2121     Переходит к следующей итерации — continue;
2124   Если (token[0] == 't' && IS_SPACE(token[1]))
2125     Объявляет — const int max_tag_nums = 8192;
2126     Объявляет — tag_t tag;
2128     Обновляет token операцией += с 2
2130     Записывает в tag.name значение parseString(&token)
2132     Объявляет — tag_sizes ts = parseTagTriple(&token);
2134     Если (ts.num_ints < 0)
2135       Записывает в ts.num_ints значение 0
2137     Если (ts.num_ints > max_tag_nums)
2138       Записывает в ts.num_ints значение max_tag_nums
2141     Если (ts.num_reals < 0)
2142       Записывает в ts.num_reals значение 0
2144     Если (ts.num_reals > max_tag_nums)
2145       Записывает в ts.num_reals значение max_tag_nums
2148     Если (ts.num_strings < 0)
2149       Записывает в ts.num_strings значение 0
2151     Если (ts.num_strings > max_tag_nums)
2152       Записывает в ts.num_strings значение max_tag_nums
2155     Вызывает tag.intValues.resize(static_cast<size_t>(ts.num_ints))
2157     Цикл — for (size_t i = 0; i < static_cast<size_t>(ts.num_ints); ++i)
2158       Записывает в tag.intValues[i] значение parseInt(&token)
2161     Вызывает tag.floatValues.resize(static_cast<size_t>(ts.num_reals))
2162     Цикл — for (size_t i = 0; i < static_cast<size_t>(ts.num_reals); ++i)
2163       Записывает в tag.floatValues[i] значение parseReal(&token)
2166     Вызывает tag.stringValues.resize(static_cast<size_t>(ts.num_strings))
2167     Цикл — for (size_t i = 0; i < static_cast<size_t>(ts.num_strings); ++i)
2168       Записывает в tag.stringValues[i] значение parseString(&token)
2171     Вызывает tags.push_back(tag)
2173     Переходит к следующей итерации — continue;
2176   Если (token[0] == 's' && IS_SPACE(token[1]))
2178     Обновляет token операцией += с 2
2181     Обновляет token операцией += с strspn(token, " \t")
2183     Если (token[0] == '\0')
2184       Переходит к следующей итерации — continue;
2187     Если (token[0] == '\r' || token[1] == '\n')
2188       Переходит к следующей итерации — continue;
2191     Если (strlen(token) >= 3)
2192       Если (token[0] == 'o' && token[1] == 'f' && token[2] == 'f')
2193         Записывает в current_smoothing_id значение 0
2195     Иначе
2197       Объявляет — int smGroupId = parseInt(&token);
2198       Если (smGroupId < 0)
2201         Записывает в current_smoothing_id значение 0
2202       Иначе
2203         Записывает в current_smoothing_id значение static_cast<unsigned int>(smGroupId)
2207     Переходит к следующей итерации — continue;
2214 Если (!found_all_colors && !default_vcols_fallback)
2215   Вызывает vc.clear()
2218 Если (greatest_v_idx >= static_cast<int>(v.size() / 3))
2219   Если (warn)
2220     Объявляет — std::stringstream ss;
2221     Операция — ss << "Vertex indices out of bounds (line " << line_num << ".)\n" << std::endl
2222     Обновляет (*warn) операцией += с ss.str()
2225 Если (greatest_vn_idx >= static_cast<int>(vn.size() / 3))
2226   Если (warn)
2227     Объявляет — std::stringstream ss;
2228     Операция — ss << "Vertex normal indices out of bounds (line " << line_num << ".)\n" << std::endl
2229     Обновляет (*warn) операцией += с ss.str()
2232 Если (greatest_vt_idx >= static_cast<int>(vt.size() / 2))
2233   Если (warn)
2234     Объявляет — std::stringstream ss;
2235     Операция — ss << "Vertex texcoord indices out of bounds (line " << line_num << ".)\n" << std::endl
2236     Обновляет (*warn) операцией += с ss.str()
2240 Объявляет — bool ret = exportGroupsToShape(&shape, faceGroup, lineGroup, tags, material, name, triangulate, v);
2246 Если (ret || shape.mesh.indices.size())
2247   Вызывает shapes->push_back(shape)
2249 Вызывает faceGroup.clear()
2251 Если (err)
2252   Обновляет (*err) операцией += с errss.str()
2255 Вызывает attrib->vertices.swap(v)
2256 Вызывает attrib->normals.swap(vn)
2257 Вызывает attrib->texcoords.swap(vt)
2258 Вызывает attrib->colors.swap(vc)
2260 Возвращает true
```

<a id="sym-1838525"></a>

## tinyobj::LoadObjWithCallback

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/TinyObjLoader/tiny_obj_loader.h, строка 2263 · function

```
bool tinyobj::LoadObjWithCallback(std::istream & inStream,const callback_t & callback,void * user_data,MaterialReader * readMatFn,std::string * warn,std::string * err)
```

AST · строки 2263–2540

```
2268 Объявляет — std::stringstream errss;
2271 Объявляет — std::map<std::string, int> material_map;
2272 Объявляет — int material_id = -1;
2274 Объявляет — std::vector<index_t> indices;
2275 Объявляет — std::vector<material_t> materials;
2276 Объявляет — std::vector<std::string> names;
2277 Вызывает names.reserve(2)
2278 Объявляет — std::vector<const char *> names_out;
2280 Объявляет — std::string linebuf;
2281 Цикл с условием — while (inStream.peek() != -1)
2282   Вызывает safeGetline(inStream, linebuf)
2285   Если (linebuf.size() > 0)
2286     Если (linebuf[linebuf.size() - 1] == '\n')
2287       Вызывает linebuf.erase(linebuf.size() - 1)
2289   Если (linebuf.size() > 0)
2290     Если (linebuf[linebuf.size() - 1] == '\r')
2291       Вызывает linebuf.erase(linebuf.size() - 1)
2295   Если (linebuf.empty())
2296     Переходит к следующей итерации — continue;
2300   Объявляет — const char *token = linebuf.c_str();
2301   Обновляет token операцией += с strspn(token, " \t")
2303   Вызывает assert(token)
2304   Если (token[0] == '\0')
2304     Переходит к следующей итерации — continue;
2306   Если (token[0] == '#')
2306     Переходит к следующей итерации — continue;
2309   Если (token[0] == 'v' && IS_SPACE((token[1])))
2310     Обновляет token операцией += с 2
2312     Объявляет — real_t x, y, z, w;
2313     Вызывает parseV(&x, &y, &z, &w, &token)
2314     Если (callback.vertex_cb)
2315       Вызывает callback.vertex_cb(user_data, x, y, z, w)
2317     Переходит к следующей итерации — continue;
2321   Если (token[0] == 'v' && token[1] == 'n' && IS_SPACE((token[2])))
2322     Обновляет token операцией += с 3
2323     Объявляет — real_t x, y, z;
2324     Вызывает parseReal3(&x, &y, &z, &token)
2325     Если (callback.normal_cb)
2326       Вызывает callback.normal_cb(user_data, x, y, z)
2328     Переходит к следующей итерации — continue;
2332   Если (token[0] == 'v' && token[1] == 't' && IS_SPACE((token[2])))
2333     Обновляет token операцией += с 3
2334     Объявляет — real_t x, y, z;
2335     Вызывает parseReal3(&x, &y, &z, &token)
2336     Если (callback.texcoord_cb)
2337       Вызывает callback.texcoord_cb(user_data, x, y, z)
2339     Переходит к следующей итерации — continue;
2343   Если (token[0] == 'f' && IS_SPACE((token[1])))
2344     Обновляет token операцией += с 2
2345     Обновляет token операцией += с strspn(token, " \t")
2347     Вызывает indices.clear()
2348     Цикл с условием — while (!IS_NEW_LINE(token[0]))
2349       Объявляет — vertex_index_t vi = parseRawTriple(&token);
2351       Объявляет — index_t idx;
2352       Записывает в idx.vertex_index значение vi.v_idx
2353       Записывает в idx.normal_index значение vi.vn_idx
2354       Записывает в idx.texcoord_index значение vi.vt_idx
2356       Вызывает indices.push_back(idx)
2357       Объявляет — size_t n = strspn(token, " \t\r");
2358       Обновляет token операцией += с n
2361     Если (callback.index_cb && indices.size() > 0)
2362       Вызывает callback.index_cb(user_data, &indices.at(0), static_cast<int>(indices.size()))
2366     Переходит к следующей итерации — continue;
2370   Если ((0 == strncmp(token, "usemtl", 6)) && IS_SPACE((token[6])))
2371     Обновляет token операцией += с 7
2372     Объявляет — std::stringstream ss;
2373     Операция — ss << token
2374     Объявляет — std::string namebuf = ss.str();
2376     Объявляет — int newMaterialId = -1;
2377     Если (material_map.find(namebuf) != material_map.end())
2378       Записывает в newMaterialId значение material_map[namebuf]
2379     Иначе
2383     Если (newMaterialId != material_id)
2384       Записывает в material_id значение newMaterialId
2387     Если (callback.usemtl_cb)
2388       Вызывает callback.usemtl_cb(user_data, namebuf.c_str(), material_id)
2391     Переходит к следующей итерации — continue;
2395   Если ((0 == strncmp(token, "mtllib", 6)) && IS_SPACE((token[6])))
2396     Если (readMatFn)
2397       Обновляет token операцией += с 7
2399       Объявляет — std::vector<std::string> filenames;
2400       Вызывает SplitString(std::string(token), ' ', filenames)
2402       Если (filenames.empty())
2403         Если (warn)
2404           Обновляет (*warn) операцией += с "Looks like empty filename for mtllib. Use default " "material. \n"
2408       Иначе
2409         Объявляет — bool found = false;
2410         Цикл — for (size_t s = 0; s < filenames.size(); s++)
2411           Объявляет — std::string warn_mtl;
2412           Объявляет — std::string err_mtl;
2413           Объявляет — bool ok = (*readMatFn)(filenames[s].c_str(), &materials, &material_map, &warn_mtl, &err_mtl);
2416           Если (warn && (!warn_mtl.empty()))
2417             Обновляет (*warn) операцией += с warn_mtl
2420           Если (err && (!err_mtl.empty()))
2421             Обновляет (*err) операцией += с err_mtl
2424           Если (ok)
2425             Записывает в found значение true
2426             Выходит из ближайшего цикла или switch — break;
2430         Если (!found)
2431           Если (warn)
2432             Обновляет (*warn) операцией += с "Failed to load material file(s). Use default " "material.\n"
2436         Иначе
2437           Если (callback.mtllib_cb)
2438             Вызывает callback.mtllib_cb(user_data, &materials.at(0), static_cast<int>(materials.size()))
2445     Переходит к следующей итерации — continue;
2449   Если (token[0] == 'g' && IS_SPACE((token[1])))
2450     Вызывает names.clear()
2452     Цикл с условием — while (!IS_NEW_LINE(token[0]))
2453       Объявляет — std::string str = parseString(&token);
2454       Вызывает names.push_back(str)
2455       Обновляет token операцией += с strspn(token, " \t\r")
2458     Вызывает assert(names.size() > 0)
2460     Если (callback.group_cb)
2461       Если (names.size() > 1)
2463         Вызывает names_out.resize(names.size() - 1)
2464         Цикл — for (size_t j = 0; j < names_out.size(); j++)
2465           Записывает в names_out[j] значение names[j + 1].c_str()
2467         Вызывает callback.group_cb(user_data, &names_out.at(0), static_cast<int>(names_out.size()))
2470       Иначе
2471         Вызывает callback.group_cb(user_data, NULL, 0)
2475     Переходит к следующей итерации — continue;
2479   Если (token[0] == 'o' && IS_SPACE((token[1])))
2481     Обновляет token операцией += с 2
2483     Объявляет — std::stringstream ss;
2484     Операция — ss << token
2485     Объявляет — std::string object_name = ss.str();
2487     Если (callback.object_cb)
2488       Вызывает callback.object_cb(user_data, object_name.c_str())
2491     Переходит к следующей итерации — continue;
2494   Ветка препроцессора — #if 0 // @todo
2495     Если (token[0] == 't' && IS_SPACE(token[1]))
2496       Объявляет — tag_t tag;
2498       Обновляет token операцией += с 2
2499       Объявляет — std::stringstream ss;
2500       Операция — ss << token
2501       Записывает в tag.name значение ss.str()
2503       Обновляет token операцией += с tag.name.size() + 1
2505       Объявляет — tag_sizes ts = parseTagTriple(&token);
2507       Вызывает tag.intValues.resize(static_cast<size_t>(ts.num_ints))
2509       Цикл — for (size_t i = 0; i < static_cast<size_t>(ts.num_ints); ++i)
2510         Записывает в tag.intValues[i] значение atoi(token)
2511         Обновляет token операцией += с strcspn(token, "/ \t\r") + 1
2514       Вызывает tag.floatValues.resize(static_cast<size_t>(ts.num_reals))
2515       Цикл — for (size_t i = 0; i < static_cast<size_t>(ts.num_reals); ++i)
2516         Записывает в tag.floatValues[i] значение parseReal(&token)
2517         Обновляет token операцией += с strcspn(token, "/ \t\r") + 1
2520       Вызывает tag.stringValues.resize(static_cast<size_t>(ts.num_strings))
2521       Цикл — for (size_t i = 0; i < static_cast<size_t>(ts.num_strings); ++i)
2522         Объявляет — std::stringstream ss;
2523         Операция — ss << token
2524         Записывает в tag.stringValues[i] значение ss.str()
2525         Обновляет token операцией += с tag.stringValues[i].size() + 1
2528       Вызывает tags.push_back(tag)
2535 Если (err)
2536   Обновляет (*err) операцией += с errss.str()
2539 Возвращает true
```

<a id="sym-1838526"></a>

## GeometryLoader::GeometryLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 30 · function

```
GeometryLoader::GeometryLoader()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1838527"></a>

## GeometryLoader::~GeometryLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 33 · function

```
GeometryLoader::~GeometryLoader()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1838528"></a>

## GeometryLoader::supportedExtensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 37 · function

```
const StringSet & GeometryLoader::supportedExtensions() const
```

Границы Ctags · строки 37–40

```
39 Возвращает _extensions
```

<a id="sym-1838529"></a>

## GeometryLoader::load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 47 · prototype

```
bool GeometryLoader::load(const FilePath & filePath,MeshList & meshList,bool texcoordVerticalFlip=false)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838530"></a>

## GeometryHandler::GeometryHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 66 · function

```
GeometryHandler::GeometryHandler()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1838531"></a>

## GeometryHandler::~GeometryHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 69 · function

```
GeometryHandler::~GeometryHandler()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1838532"></a>

## GeometryHandler::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 72 · function

```
GeometryHandlerPtr GeometryHandler::create()
```

AST · строки 72–75

```
74 Возвращает std::make_shared<GeometryHandler>()
```

<a id="sym-1838533"></a>

## GeometryHandler::addLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 79 · prototype

```
void GeometryHandler::addLoader(GeometryLoaderPtr loader)
```

Комментарий исходника

```
Add a geometry loader
@param loader Loader to add to list of available loaders.
```

<a id="sym-1838534"></a>

## GeometryHandler::supportedExtensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 82 · prototype

```
void GeometryHandler::supportedExtensions(StringSet & extensions)
```

Комментарий исходника

```
Get a list of extensions supported by the handler
```

<a id="sym-1838535"></a>

## GeometryHandler::clearGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 85 · prototype

```
void GeometryHandler::clearGeometry()
```

Комментарий исходника

```
Clear all loaded geometry
```

<a id="sym-1838536"></a>

## GeometryHandler::hasGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 88 · prototype

```
bool GeometryHandler::hasGeometry(const string & location)
```

Комментарий исходника

```
Determine if any meshes have been loaded from a given location
```

<a id="sym-1838537"></a>

## GeometryHandler::getGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 91 · prototype

```
void GeometryHandler::getGeometry(MeshList & meshes,const string & location)
```

Комментарий исходника

```
Find all meshes loaded from a given location
```

<a id="sym-1838538"></a>

## GeometryHandler::loadGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 96 · prototype

```
bool GeometryHandler::loadGeometry(const FilePath & filePath,bool texcoordVerticalFlip=false)
```

Комментарий исходника

```
Load geometry from a given location
@param filePath Path to geometry
@param texcoordVerticalFlip Flip texture coordinates in V. Default is to not flip.
```

<a id="sym-1838539"></a>

## GeometryHandler::getMeshes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 99 · function

```
const MeshList & GeometryHandler::getMeshes() const
```

Границы Ctags · строки 99–102

```
101 Возвращает _meshes
```

<a id="sym-1838540"></a>

## GeometryHandler::findParentMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 106 · prototype

```
MeshPtr GeometryHandler::findParentMesh(MeshPartitionPtr part)
```

Комментарий исходника

```
Return the first mesh in our list containing the given partition.
If no matching mesh is found, then nullptr is returned.
```

<a id="sym-1838541"></a>

## GeometryHandler::getMinimumBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 109 · function

```
const Vector3 & GeometryHandler::getMinimumBounds() const
```

Границы Ctags · строки 109–112

```
111 Возвращает _minimumBounds
```

<a id="sym-1838542"></a>

## GeometryHandler::getMaximumBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 115 · function

```
const Vector3 & GeometryHandler::getMaximumBounds() const
```

Границы Ctags · строки 115–118

```
117 Возвращает _maximumBounds
```

<a id="sym-1838543"></a>

## GeometryHandler::createQuadMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 121 · prototype

```
MeshPtr GeometryHandler::createQuadMesh(const Vector2 & uvMin=Vector2 (0.0f,0.0f),const Vector2 & uvMax=Vector2 (1.0f,1.0f),bool flipTexCoordsHorizontally=false)
```

Комментарий исходника

```
Utility to create a quad mesh
```

<a id="sym-1838544"></a>

## GeometryHandler::computeBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/GeometryHandler.h, строка 127 · prototype

```
void GeometryHandler::computeBounds()
```

Комментарий исходника

```
Recompute bounds for all stored geometry
```

<a id="sym-1838545"></a>

## ShCoeffs::ShCoeffs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 29 · prototype

```
ShCoeffs::ShCoeffs()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838546"></a>

## ShCoeffs::ShCoeffs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 30 · function

```
ShCoeffs::ShCoeffs(const std::array<C,NUM_COEFFS> & arr)
```

AST · строки 30–31

```
30 Инициализирует — : _arr(arr)
31 Пустое тело функции.
```

<a id="sym-1838547"></a>

## ShCoeffs::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 37 · function

```
bool ShCoeffs::operator ==(const ShCoeffs & rhs) const
```

Результат определяет оператор == для левого операнда _arr и правого операнда rhs._arr.

AST · строки 37–37

```
37 Возвращает _arr == rhs._arr
```

<a id="sym-1838548"></a>

## ShCoeffs::operator !=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 40 · function

```
bool ShCoeffs::operator !=(const ShCoeffs & rhs) const
```

Результат определяет оператор != для левого операнда _arr и правого операнда rhs._arr.

AST · строки 40–40

```
40 Возвращает _arr != rhs._arr
```

<a id="sym-1838549"></a>

## ShCoeffs::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 47 · function

```
C & ShCoeffs::operator [](size_t i)
```

Возвращает результат _arr.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает _arr.at(i)
```

<a id="sym-1838550"></a>

## ShCoeffs::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 50 · function

```
const C & ShCoeffs::operator [](size_t i) const
```

Возвращает результат _arr.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–50

```
50 Возвращает _arr.at(i)
```

<a id="sym-1838551"></a>

## projectEnvironment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 70 · prototype

```
MX_RENDER_API Sh3ColorCoeffs projectEnvironment(ConstImagePtr env,bool irradiance=false)
```

Комментарий исходника

```
Project an environment map to third-order SH, with an optional convolution
to convert radiance to irradiance.
@param env An environment map in lat-long format.
@param irradiance If true, then the returned signal will be convolved
by a clamped cosine kernel to generate irradiance.
@return The projection of the environment to third-order SH.
```

<a id="sym-1838552"></a>

## normalizeEnvironment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 77 · prototype

```
MX_RENDER_API ImagePtr normalizeEnvironment(ConstImagePtr env,float envRadiance,float maxTexelRadiance)
```

Комментарий исходника

```
Normalize an environment to the given radiance.
@param env An environment map in lat-long format.
@param envRadiance The radiance to which the environment map should be normalized.
@param maxTexelRadiance The maximum radiance allowed for any individual texel of the map.
@return A new normalized environment map, in the same format as the original.
```

<a id="sym-1838553"></a>

## computeDominantLight

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 83 · prototype

```
MX_RENDER_API void computeDominantLight(ConstImagePtr env,Vector3 & lightDir,Color3 & lightColor)
```

Комментарий исходника

```
Compute the dominant light direction and color of an environment map.
@param env An environment map in lat-long format.
@param lightDir Returns the dominant light direction of the environment.
@param lightColor Returns the color of the light from the dominant direction.
```

<a id="sym-1838554"></a>

## renderEnvironment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 90 · prototype

```
MX_RENDER_API ImagePtr renderEnvironment(const Sh3ColorCoeffs & shEnv,unsigned int width,unsigned int height)
```

Комментарий исходника

```
Render the given spherical harmonic signal to an environment map.
@param shEnv The color signal of the environment encoded as third-order SH.
@param width The width of the output environment map.
@param height The height of the output environment map.
@return An environment map in the lat-long format.
```

<a id="sym-1838555"></a>

## renderReferenceIrradiance

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Harmonics.h, строка 98 · prototype

```
MX_RENDER_API ImagePtr renderReferenceIrradiance(ConstImagePtr env,unsigned int width,unsigned int height)
```

Комментарий исходника

```
Render a reference irradiance map from the given environment map,
using brute-force computations for a slow but accurate result.
@param env An environment map in lat-long format.
@param width The width of the output irradiance map.
@param height The height of the output irradiance map.
@return An irradiance map in the lat-long format.
```

<a id="sym-1838556"></a>

## Image::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 60 · function

```
ImagePtr Image::create(unsigned int width,unsigned int height,unsigned int channelCount,BaseType baseType=BaseType::UINT8)
```

AST · строки 60–63

```
62 Возвращает ImagePtr(new Image(width, height, channelCount, baseType))
```

<a id="sym-1838557"></a>

## Image::~Image

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 65 · prototype

```
Image::~Image()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838558"></a>

## Image::getWidth

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 71 · function

```
unsigned int Image::getWidth() const
```

AST · строки 71–74

```
73 Возвращает _width
```

<a id="sym-1838559"></a>

## Image::getHeight

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 77 · function

```
unsigned int Image::getHeight() const
```

AST · строки 77–80

```
79 Возвращает _height
```

<a id="sym-1838560"></a>

## Image::getChannelCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 83 · function

```
unsigned int Image::getChannelCount() const
```

AST · строки 83–86

```
85 Возвращает _channelCount
```

<a id="sym-1838561"></a>

## Image::getBaseType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 89 · function

```
BaseType Image::getBaseType() const
```

AST · строки 89–92

```
91 Возвращает _baseType
```

<a id="sym-1838562"></a>

## Image::getBaseStride

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 95 · prototype

```
unsigned int Image::getBaseStride() const
```

Комментарий исходника

```
Return the stride of our base type in bytes.
```

<a id="sym-1838563"></a>

## Image::getRowStride

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 98 · function

```
unsigned int Image::getRowStride() const
```

AST · строки 98–101

```
100 Возвращает _width * _channelCount * getBaseStride()
```

<a id="sym-1838564"></a>

## Image::getMaxMipCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 104 · prototype

```
unsigned int Image::getMaxMipCount() const
```

Комментарий исходника

```
Return the maximum number of mipmaps for this image.
```

<a id="sym-1838565"></a>

## Image::setTexelColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 112 · prototype

```
void Image::setTexelColor(unsigned int x,unsigned int y,const Color4 & color)
```

Комментарий исходника

```
Set the texel color at the given coordinates.  If the coordinates
or image resource buffer are invalid, then an exception is thrown.
```

<a id="sym-1838566"></a>

## Image::getTexelColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 116 · prototype

```
Color4 Image::getTexelColor(unsigned int x,unsigned int y) const
```

Комментарий исходника

```
Return the texel color at the given coordinates.  If the coordinates
or image resource buffer are invalid, then an exception is thrown.
```

<a id="sym-1838567"></a>

## Image::getAverageColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 123 · prototype

```
Color4 Image::getAverageColor()
```

Комментарий исходника

```
Compute the average color of the image.
```

<a id="sym-1838568"></a>

## Image::isUniformColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 127 · prototype

```
bool Image::isUniformColor(Color4 * uniformColor=nullptr)
```

Комментарий исходника

```
Return true if all texels of this image are identical in color.
@param uniformColor Return the uniform color of the image, if any.
```

<a id="sym-1838569"></a>

## Image::setUniformColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 134 · prototype

```
void Image::setUniformColor(const Color4 & color)
```

Комментарий исходника

```
Set all texels of this image to a uniform color.
```

<a id="sym-1838570"></a>

## Image::applyMatrixTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 137 · prototype

```
void Image::applyMatrixTransform(const Matrix33 & mat)
```

Комментарий исходника

```
Apply the given matrix transform to all texels of this image.
```

<a id="sym-1838571"></a>

## Image::applyGammaTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 140 · prototype

```
void Image::applyGammaTransform(float gamma)
```

Комментарий исходника

```
Apply the given gamma transform to all texels of this image.
```

<a id="sym-1838572"></a>

## Image::copy

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 143 · prototype

```
ImagePtr Image::copy(unsigned int channelCount,BaseType baseType) const
```

Комментарий исходника

```
Create a copy of this image with the given channel count and base type.
```

<a id="sym-1838573"></a>

## Image::applyBoxBlur

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 146 · prototype

```
ImagePtr Image::applyBoxBlur()
```

Комментарий исходника

```
Apply a 3x3 box blur to this image, returning a new blurred image.
```

<a id="sym-1838574"></a>

## Image::applyGaussianBlur

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 149 · prototype

```
ImagePtr Image::applyGaussianBlur()
```

Комментарий исходника

```
Apply a 7x7 Gaussian blur to this image, returning a new blurred image.
```

<a id="sym-1838575"></a>

## Image::applyBoxDownsample

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 153 · prototype

```
ImagePtr Image::applyBoxDownsample(unsigned int factor)
```

Комментарий исходника

```
Downsample this image by an integer factor using a box filter,
returning the new reduced image.
```

<a id="sym-1838576"></a>

## Image::splitByLuminance

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 157 · prototype

```
ImagePair Image::splitByLuminance(float luminance)
```

Комментарий исходника

```
Split this image by the given luminance threshold, returning the
resulting underflow and overflow images.
```

<a id="sym-1838577"></a>

## Image::writeTable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 161 · prototype

```
void Image::writeTable(const FilePath & filePath,unsigned int channel)
```

Комментарий исходника

```
Save a channel of this image to disk as a text table, in a format
that can be used for curve and surface fitting.
```

<a id="sym-1838578"></a>

## Image::setResourceBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 168 · function

```
void Image::setResourceBuffer(void * buffer)
```

Выполняет присваивание _resourceBuffer из buffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в _resourceBuffer значение buffer
```

<a id="sym-1838579"></a>

## Image::getResourceBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 174 · function

```
void * Image::getResourceBuffer() const
```

AST · строки 174–177

```
176 Возвращает _resourceBuffer
```

<a id="sym-1838580"></a>

## Image::createResourceBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 180 · prototype

```
void Image::createResourceBuffer()
```

Комментарий исходника

```
Allocate a resource buffer for this image that matches its properties.
```

<a id="sym-1838581"></a>

## Image::releaseResourceBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 183 · prototype

```
void Image::releaseResourceBuffer()
```

Комментарий исходника

```
Release the resource buffer for this image.
```

<a id="sym-1838582"></a>

## Image::setResourceBufferDeallocator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 186 · function

```
void Image::setResourceBufferDeallocator(ImageBufferDeallocator deallocator)
```

Выполняет присваивание _resourceBufferDeallocator из deallocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в _resourceBufferDeallocator значение deallocator
```

<a id="sym-1838583"></a>

## Image::getResourceBufferDeallocator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 192 · function

```
ImageBufferDeallocator Image::getResourceBufferDeallocator() const
```

AST · строки 192–195

```
194 Возвращает _resourceBufferDeallocator
```

<a id="sym-1838584"></a>

## Image::setResourceId

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 202 · function

```
void Image::setResourceId(unsigned int id)
```

Выполняет присваивание _resourceId из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в _resourceId значение id
```

<a id="sym-1838585"></a>

## Image::getResourceId

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 208 · function

```
unsigned int Image::getResourceId() const
```

AST · строки 208–211

```
210 Возвращает _resourceId
```

<a id="sym-1838586"></a>

## Image::Image

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 216 · prototype

```
Image::Image(unsigned int width,unsigned int height,unsigned int channelCount,BaseType baseType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838587"></a>

## createUniformImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 230 · prototype

```
MX_RENDER_API ImagePtr createUniformImage(unsigned int width,unsigned int height,unsigned int channelCount,Image::BaseType baseType,const Color4 & color)
```

Комментарий исходника

```
Create a uniform-color image with the given properties.
```

<a id="sym-1838588"></a>

## createImageStrip

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 233 · prototype

```
MX_RENDER_API ImagePtr createImageStrip(const vector<ImagePtr> & imageVec)
```

Комментарий исходника

```
Create a horizontal image strip from a vector of images with identical resolutions and formats.
```

<a id="sym-1838589"></a>

## getMaxDimensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Image.h, строка 236 · prototype

```
MX_RENDER_API UnsignedIntPair getMaxDimensions(const vector<ImagePtr> & imageVec)
```

Комментарий исходника

```
Compute the maximum width and height of all images in the given vector.
```

<a id="sym-1838590"></a>

## ImageSamplingProperties::setProperties

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 49 · prototype

```
void ImageSamplingProperties::setProperties(const string & fileNameUniform,const VariableBlock & uniformBlock)
```

Комментарий исходника

```
Set the properties based on data in a uniform block.
@param fileNameUniform Name of the file name uniform. Used to find
corresponding sampler data in the uniform block
@param uniformBlock Block containing sampler uniforms
```

<a id="sym-1838591"></a>

## ImageSamplingProperties::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 52 · prototype

```
bool ImageSamplingProperties::operator ==(const ImageSamplingProperties & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1838592"></a>

## ImageSamplingKeyHasher::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 95 · function

```
size_t ImageSamplingKeyHasher::operator ()(const ImageSamplingProperties & k) const
```

AST · строки 95–102

```
97 Возвращает (size_t) k.enableMipmaps + // 1 bit (((size_t) k.filterType & 3) << 1) + // 2 bit ((((size_t) k.uaddressMode + 1) & 7) << 3) + // 3 bit ((((size_t) k.vaddressMode + 1) & 7) << 6) + // 3 bit ((((size_t) k.defaultColor[0] + 1)) << 9)
```

<a id="sym-1838593"></a>

## ImageLoader::ImageLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 110 · function

```
ImageLoader::ImageLoader()
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-1838594"></a>

## ImageLoader::~ImageLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 113 · function

```
ImageLoader::~ImageLoader()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1838595"></a>

## ImageLoader::supportedExtensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 134 · function

```
const StringSet & ImageLoader::supportedExtensions() const
```

Границы Ctags · строки 134–137

```
136 Возвращает _extensions
```

<a id="sym-1838596"></a>

## ImageLoader::saveImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 144 · prototype

```
bool ImageLoader::saveImage(const FilePath & filePath,ConstImagePtr image,bool verticalFlip=false)
```

Комментарий исходника

```
Save an image to the file system. This method must be implemented by derived classes.
@param filePath File path to be written
@param image The image to be saved
@param verticalFlip Whether the image should be flipped in Y during save
@return if save succeeded
```

<a id="sym-1838597"></a>

## ImageLoader::loadImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 151 · prototype

```
ImagePtr ImageLoader::loadImage(const FilePath & filePath)
```

Комментарий исходника

```
Load an image from the file system. This method must be implemented by derived classes.
@param filePath The requested image file path.
@return On success, a shared pointer to the loaded image; otherwise an empty shared pointer.
```

<a id="sym-1838598"></a>

## ImageHandler::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 166 · function

```
ImageHandlerPtr ImageHandler::create(ImageLoaderPtr imageLoader)
```

AST · строки 166–169

```
168 Возвращает ImageHandlerPtr(new ImageHandler(imageLoader))
```

<a id="sym-1838599"></a>

## ImageHandler::~ImageHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 170 · function

```
ImageHandler::~ImageHandler()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1838600"></a>

## ImageHandler::addLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 174 · prototype

```
void ImageHandler::addLoader(ImageLoaderPtr loader)
```

Комментарий исходника

```
Add another image loader to the handler, which will be invoked if
existing loaders cannot load a given image.
```

<a id="sym-1838601"></a>

## ImageHandler::supportedExtensions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 177 · prototype

```
StringSet ImageHandler::supportedExtensions()
```

Комментарий исходника

```
Get a list of extensions supported by the handler.
```

<a id="sym-1838602"></a>

## ImageHandler::saveImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 185 · prototype

```
bool ImageHandler::saveImage(const FilePath & filePath,ConstImagePtr image,bool verticalFlip=false)
```

Комментарий исходника

```
Save image to disk. This method must be implemented by derived classes.
The first image loader which supports the file name extension will be used.
@param filePath File path to be written
@param image The image to be saved
@param verticalFlip Whether the image should be flipped in Y during save
@return if save succeeded
```

<a id="sym-1838603"></a>

## ImageHandler::acquireImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 194 · prototype

```
ImagePtr ImageHandler::acquireImage(const FilePath & filePath,const Color4 & defaultColor=Color4 (0.0f))
```

Комментарий исходника

```
Acquire an image from the cache or file system.  If the image is not
found in the cache, then each image loader will be applied in turn.
If the image cannot be found by any loader, then a uniform image of the
given default color will be returned.
@param filePath File path of the image.
@param defaultColor Default color to use as a fallback for missing images.
@return On success, a shared pointer to the acquired image.
```

<a id="sym-1838604"></a>

## ImageHandler::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 199 · prototype

```
bool ImageHandler::bindImage(ImagePtr image,const ImageSamplingProperties & samplingProperties)
```

Комментарий исходника

```
Bind an image for rendering.
@param image The image to bind.
@param samplingProperties Sampling properties for the image.
```

<a id="sym-1838605"></a>

## ImageHandler::unbindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 203 · prototype

```
bool ImageHandler::unbindImage(ImagePtr image)
```

Комментарий исходника

```
Unbind an image, making it no longer active for rendering.
@param image The image to unbind.
```

<a id="sym-1838606"></a>

## ImageHandler::unbindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 206 · prototype

```
void ImageHandler::unbindImages()
```

Комментарий исходника

```
Unbind all images that are currently stored in the cache.
```

<a id="sym-1838607"></a>

## ImageHandler::setSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 209 · function

```
void ImageHandler::setSearchPath(const FileSearchPath & path)
```

Выполняет присваивание _searchPath из path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в _searchPath значение path
```

<a id="sym-1838608"></a>

## ImageHandler::getSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 215 · function

```
const FileSearchPath & ImageHandler::getSearchPath() const
```

Границы Ctags · строки 215–218

```
217 Возвращает _searchPath
```

<a id="sym-1838609"></a>

## ImageHandler::setFilenameResolver

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 221 · function

```
void ImageHandler::setFilenameResolver(StringResolverPtr resolver)
```

Выполняет присваивание _resolver из resolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в _resolver значение resolver
```

<a id="sym-1838610"></a>

## ImageHandler::getFilenameResolver

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 227 · function

```
StringResolverPtr ImageHandler::getFilenameResolver() const
```

AST · строки 227–230

```
229 Возвращает _resolver
```

<a id="sym-1838611"></a>

## ImageHandler::createRenderResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 233 · prototype

```
bool ImageHandler::createRenderResources(ImagePtr image,bool generateMipMaps,bool useAsRenderTarget=false)
```

Комментарий исходника

```
Create rendering resources for the given image.
```

<a id="sym-1838612"></a>

## ImageHandler::releaseRenderResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 237 · prototype

```
void ImageHandler::releaseRenderResources(ImagePtr image=nullptr)
```

Комментарий исходника

```
Release rendering resources for the given image, or for all cached images
if no image pointer is specified.
```

<a id="sym-1838613"></a>

## ImageHandler::clearImageCache

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 241 · function

```
void ImageHandler::clearImageCache()
```

AST · строки 241–245

```
243 Вызывает releaseRenderResources()
244 Вызывает _imageCache.clear()
```

<a id="sym-1838614"></a>

## ImageHandler::getZeroImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 248 · function

```
ImagePtr ImageHandler::getZeroImage() const
```

AST · строки 248–251

```
250 Возвращает _zeroImage
```

<a id="sym-1838615"></a>

## ImageHandler::getReferencedImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 255 · prototype

```
ImageVec ImageHandler::getReferencedImages(ConstDocumentPtr doc)
```

Комментарий исходника

```
Acquire all images referenced by the given document, and return the
images in a vector.
```

<a id="sym-1838616"></a>

## ImageHandler::ImageHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 259 · prototype

```
ImageHandler::ImageHandler(ImageLoaderPtr imageLoader)
```

Комментарий исходника

```
Protected constructor.
```

<a id="sym-1838617"></a>

## ImageHandler::loadImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 262 · prototype

```
ImagePtr ImageHandler::loadImage(const FilePath & filePath)
```

Комментарий исходника

```
Load an image from the file system.
```

<a id="sym-1838618"></a>

## ImageHandler::cacheImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 265 · prototype

```
void ImageHandler::cacheImage(const string & filePath,ImagePtr image)
```

Комментарий исходника

```
Add an image to the cache.
```

<a id="sym-1838619"></a>

## ImageHandler::getCachedImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ImageHandler.h, строка 269 · prototype

```
ImagePtr ImageHandler::getCachedImage(const FilePath & filePath)
```

Комментарий исходника

```
Return the cached image, if found; otherwise return an empty
shared pointer.
```

<a id="sym-1838620"></a>

## LightHandler::LightHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 36 · function

```
LightHandler::LightHandler()
```

AST · строки 36–45

```
36 Инициализирует — : _lightTransform(Matrix44::IDENTITY), _directLighting(true), _indirectLighting(true), _usePrefilteredMap(false), _envLightIntensity(1.0f), _envSampleCount(DEFAULT_ENV_SAMPLE_COUNT), _refractionTwoSided(false)
44 Пустое тело функции.
```

<a id="sym-1838621"></a>

## LightHandler::~LightHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 46 · function

```
LightHandler::~LightHandler()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1838622"></a>

## LightHandler::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 49 · function

```
LightHandlerPtr LightHandler::create()
```

AST · строки 49–49

```
49 Возвращает std::make_shared<LightHandler>()
```

<a id="sym-1838623"></a>

## LightHandler::setLightTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 55 · function

```
void LightHandler::setLightTransform(const Matrix44 & mat)
```

Выполняет присваивание _lightTransform из mat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в _lightTransform значение mat
```

<a id="sym-1838624"></a>

## LightHandler::getLightTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 61 · function

```
Matrix44 LightHandler::getLightTransform() const
```

AST · строки 61–64

```
63 Возвращает _lightTransform
```

<a id="sym-1838625"></a>

## LightHandler::setDirectLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 67 · function

```
void LightHandler::setDirectLighting(bool enable)
```

Выполняет присваивание _directLighting из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в _directLighting значение enable
```

<a id="sym-1838626"></a>

## LightHandler::getDirectLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 73 · function

```
bool LightHandler::getDirectLighting() const
```

AST · строки 73–76

```
75 Возвращает _directLighting
```

<a id="sym-1838627"></a>

## LightHandler::setIndirectLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 79 · function

```
void LightHandler::setIndirectLighting(bool enable)
```

Выполняет присваивание _indirectLighting из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в _indirectLighting значение enable
```

<a id="sym-1838628"></a>

## LightHandler::getIndirectLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 85 · function

```
bool LightHandler::getIndirectLighting() const
```

AST · строки 85–88

```
87 Возвращает _indirectLighting
```

<a id="sym-1838629"></a>

## LightHandler::setEnvRadianceMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 95 · function

```
void LightHandler::setEnvRadianceMap(ImagePtr map)
```

Выполняет присваивание _envRadianceMap из map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в _envRadianceMap значение map
```

<a id="sym-1838630"></a>

## LightHandler::getEnvRadianceMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 101 · function

```
ImagePtr LightHandler::getEnvRadianceMap() const
```

AST · строки 101–104

```
103 Возвращает _envRadianceMap
```

<a id="sym-1838631"></a>

## LightHandler::setEnvPrefilteredMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 107 · function

```
void LightHandler::setEnvPrefilteredMap(ImagePtr map)
```

Выполняет присваивание _envPrefilteredMap из map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в _envPrefilteredMap значение map
```

<a id="sym-1838632"></a>

## LightHandler::getEnvPrefilteredMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 113 · function

```
ImagePtr LightHandler::getEnvPrefilteredMap() const
```

AST · строки 113–116

```
115 Возвращает _envPrefilteredMap
```

<a id="sym-1838633"></a>

## LightHandler::setUsePrefilteredMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 119 · function

```
void LightHandler::setUsePrefilteredMap(bool val)
```

Выполняет присваивание _usePrefilteredMap из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в _usePrefilteredMap значение val
```

<a id="sym-1838634"></a>

## LightHandler::getUsePrefilteredMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 125 · function

```
bool LightHandler::getUsePrefilteredMap()
```

AST · строки 125–128

```
127 Возвращает _usePrefilteredMap
```

<a id="sym-1838635"></a>

## LightHandler::setEnvIrradianceMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 131 · function

```
void LightHandler::setEnvIrradianceMap(ImagePtr map)
```

Выполняет присваивание _envIrradianceMap из map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в _envIrradianceMap значение map
```

<a id="sym-1838636"></a>

## LightHandler::getEnvIrradianceMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 137 · function

```
ImagePtr LightHandler::getEnvIrradianceMap() const
```

AST · строки 137–140

```
139 Возвращает _envIrradianceMap
```

<a id="sym-1838637"></a>

## LightHandler::setEnvSampleCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 143 · function

```
void LightHandler::setEnvSampleCount(int count)
```

Выполняет присваивание _envSampleCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в _envSampleCount значение count
```

<a id="sym-1838638"></a>

## LightHandler::getEnvSampleCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 149 · function

```
int LightHandler::getEnvSampleCount() const
```

AST · строки 149–152

```
151 Возвращает _envSampleCount
```

<a id="sym-1838639"></a>

## LightHandler::setEnvLightIntensity

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 155 · function

```
void LightHandler::setEnvLightIntensity(const float intensity)
```

Выполняет присваивание _envLightIntensity из intensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в _envLightIntensity значение intensity
```

<a id="sym-1838640"></a>

## LightHandler::getEnvLightIntensity

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 161 · function

```
float LightHandler::getEnvLightIntensity()
```

AST · строки 161–164

```
163 Возвращает _envLightIntensity
```

<a id="sym-1838641"></a>

## LightHandler::setRefractionTwoSided

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 167 · function

```
void LightHandler::setRefractionTwoSided(bool enable)
```

Выполняет присваивание _refractionTwoSided из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в _refractionTwoSided значение enable
```

<a id="sym-1838642"></a>

## LightHandler::getRefractionTwoSided

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 173 · function

```
int LightHandler::getRefractionTwoSided() const
```

AST · строки 173–176

```
175 Возвращает _refractionTwoSided
```

<a id="sym-1838643"></a>

## LightHandler::setAlbedoTable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 183 · function

```
void LightHandler::setAlbedoTable(ImagePtr table)
```

Выполняет присваивание _albedoTable из table. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в _albedoTable значение table
```

<a id="sym-1838644"></a>

## LightHandler::getAlbedoTable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 189 · function

```
ImagePtr LightHandler::getAlbedoTable() const
```

AST · строки 189–192

```
191 Возвращает _albedoTable
```

<a id="sym-1838645"></a>

## LightHandler::addLightSource

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 199 · prototype

```
void LightHandler::addLightSource(NodePtr node)
```

Комментарий исходника

```
Add a light source.
```

<a id="sym-1838646"></a>

## LightHandler::setLightSources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 202 · function

```
void LightHandler::setLightSources(const vector<NodePtr> & lights)
```

Выполняет присваивание _lightSources из lights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в _lightSources значение lights
```

<a id="sym-1838647"></a>

## LightHandler::getLightSources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 208 · function

```
const vector<NodePtr> & LightHandler::getLightSources() const
```

Границы Ctags · строки 208–211

```
210 Возвращает _lightSources
```

<a id="sym-1838648"></a>

## LightHandler::getFirstLightOfCategory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 214 · function

```
NodePtr LightHandler::getFirstLightOfCategory(const string & category)
```

AST · строки 214–224

```
216 Перебор — for (NodePtr light : _lightSources)
218   Если (light->getCategory() == category)
220     Возвращает light
223 Возвращает nullptr
```

<a id="sym-1838649"></a>

## LightHandler::getLightIdMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 231 · function

```
const std::unordered_map<string,unsigned int> & LightHandler::getLightIdMap() const
```

Границы Ctags · строки 231–234

```
233 Возвращает _lightIdMap
```

<a id="sym-1838650"></a>

## LightHandler::computeLightIdMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 238 · prototype

```
LightIdMap LightHandler::computeLightIdMap(const vector<NodePtr> & nodes)
```

Комментарий исходника

```
From a set of nodes, create a mapping of corresponding
nodedef identifiers to numbers
```

<a id="sym-1838651"></a>

## LightHandler::findLights

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 243 · prototype

```
void LightHandler::findLights(DocumentPtr doc,vector<NodePtr> & lights)
```

Комментарий исходника

```
Find lights to use based on an input document
@param doc Document to scan for lights
@param lights List of lights found in document
```

<a id="sym-1838652"></a>

## LightHandler::registerLights

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/LightHandler.h, строка 249 · prototype

```
void LightHandler::registerLights(DocumentPtr doc,const vector<NodePtr> & lights,GenContext & context)
```

Комментарий исходника

```
Register light node definitions and light count with a given generation context
@param doc Document containing light nodes and definitions
@param lights Lights to register
@param context Context to update
```

<a id="sym-1838653"></a>

## MeshStream::MeshStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 47 · function

```
MeshStream::MeshStream(const string & name,const string & type,unsigned int index)
```

AST · строки 47–53

```
47 Инициализирует — : _name(name), _type(type), _index(index), _stride(DEFAULT_STRIDE)
52 Пустое тело функции.
```

<a id="sym-1838654"></a>

## MeshStream::~MeshStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 54 · prototype

```
MeshStream::~MeshStream()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838655"></a>

## MeshStream::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 57 · function

```
MeshStreamPtr MeshStream::create(const string & name,const string & type,unsigned int index=0)
```

AST · строки 57–60

```
59 Возвращает std::make_shared<MeshStream>(name, type, index)
```

<a id="sym-1838656"></a>

## MeshStream::reserve

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 63 · function

```
void MeshStream::reserve(size_t elementCount)
```

AST · строки 63–66

```
65 Вызывает _data.reserve(elementCount * (size_t) _stride)
```

<a id="sym-1838657"></a>

## MeshStream::resize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 69 · function

```
void MeshStream::resize(size_t elementCount)
```

AST · строки 69–72

```
71 Вызывает _data.resize(elementCount * (size_t) _stride)
```

<a id="sym-1838658"></a>

## MeshStream::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 75 · function

```
const string & MeshStream::getName() const
```

Границы Ctags · строки 75–78

```
77 Возвращает _name
```

<a id="sym-1838659"></a>

## MeshStream::getType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 81 · function

```
const string & MeshStream::getType() const
```

Границы Ctags · строки 81–84

```
83 Возвращает _type
```

<a id="sym-1838660"></a>

## MeshStream::getIndex

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 87 · function

```
unsigned int MeshStream::getIndex() const
```

AST · строки 87–90

```
89 Возвращает _index
```

<a id="sym-1838661"></a>

## MeshStream::getData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 93 · function

```
MeshFloatBuffer & MeshStream::getData()
```

Границы Ctags · строки 93–96

```
95 Возвращает _data
```

<a id="sym-1838662"></a>

## MeshStream::getData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 99 · function

```
const MeshFloatBuffer & MeshStream::getData() const
```

Границы Ctags · строки 99–102

```
101 Возвращает _data
```

<a id="sym-1838663"></a>

## MeshStream::getElement

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 105 · function

```
T & MeshStream::getElement(size_t index)
```

Границы Ctags · строки 105–108

```
107 Возвращает reinterpret_cast<T*>(getData().data())[index]
```

<a id="sym-1838664"></a>

## MeshStream::getElement

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 111 · function

```
const T & MeshStream::getElement(size_t index) const
```

Границы Ctags · строки 111–114

```
113 Возвращает reinterpret_cast<const T*>(getData().data())[index]
```

<a id="sym-1838665"></a>

## MeshStream::getStride

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 117 · function

```
unsigned int MeshStream::getStride() const
```

AST · строки 117–120

```
119 Возвращает _stride
```

<a id="sym-1838666"></a>

## MeshStream::setStride

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 123 · function

```
void MeshStream::setStride(unsigned int stride)
```

Выполняет присваивание _stride из stride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в _stride значение stride
```

<a id="sym-1838667"></a>

## MeshStream::getSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 129 · function

```
size_t MeshStream::getSize() const
```

AST · строки 129–132

```
131 Возвращает _data.size() / _stride
```

<a id="sym-1838668"></a>

## MeshStream::transform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 135 · prototype

```
void MeshStream::transform(const Matrix44 & matrix)
```

Комментарий исходника

```
Transform elements by a matrix
```

<a id="sym-1838669"></a>

## MeshPartition::MeshPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 154 · function

```
MeshPartition::MeshPartition()
```

AST · строки 154–157

```
154 Инициализирует — : _faceCount(0)
156 Пустое тело функции.
```

<a id="sym-1838670"></a>

## MeshPartition::~MeshPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 158 · prototype

```
MeshPartition::~MeshPartition()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838671"></a>

## MeshPartition::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 161 · function

```
MeshPartitionPtr MeshPartition::create()
```

AST · строки 161–164

```
163 Возвращает std::make_shared<MeshPartition>()
```

<a id="sym-1838672"></a>

## MeshPartition::resize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 167 · function

```
void MeshPartition::resize(size_t indexCount)
```

Передаёт управление _indices.resize с аргументами indexCount. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает _indices.resize(indexCount)
```

<a id="sym-1838673"></a>

## MeshPartition::setName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 173 · function

```
void MeshPartition::setName(const string & val)
```

Выполняет присваивание _name из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в _name значение val
```

<a id="sym-1838674"></a>

## MeshPartition::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 179 · function

```
const string & MeshPartition::getName() const
```

Границы Ctags · строки 179–182

```
181 Возвращает _name
```

<a id="sym-1838675"></a>

## MeshPartition::addSourceName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 186 · function

```
void MeshPartition::addSourceName(const string & val)
```

Передаёт управление _sourceNames.insert с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает _sourceNames.insert(val)
```

<a id="sym-1838676"></a>

## MeshPartition::getSourceNames

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 193 · function

```
const StringSet & MeshPartition::getSourceNames() const
```

Границы Ctags · строки 193–196

```
195 Возвращает _sourceNames
```

<a id="sym-1838677"></a>

## MeshPartition::getIndices

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 199 · function

```
MeshIndexBuffer & MeshPartition::getIndices()
```

Границы Ctags · строки 199–202

```
201 Возвращает _indices
```

<a id="sym-1838678"></a>

## MeshPartition::getIndices

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 205 · function

```
const MeshIndexBuffer & MeshPartition::getIndices() const
```

Границы Ctags · строки 205–208

```
207 Возвращает _indices
```

<a id="sym-1838679"></a>

## MeshPartition::getFaceCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 211 · function

```
size_t MeshPartition::getFaceCount() const
```

AST · строки 211–214

```
213 Возвращает _faceCount
```

<a id="sym-1838680"></a>

## MeshPartition::setFaceCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 217 · function

```
void MeshPartition::setFaceCount(size_t val)
```

Выполняет присваивание _faceCount из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в _faceCount значение val
```

<a id="sym-1838681"></a>

## Mesh::Mesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 243 · prototype

```
Mesh::Mesh(const string & name)
```

Вхождение вызова · строки 243–243

```
243 В теле другой функции вызывается Mesh(const string& name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1838682"></a>

## Mesh::~Mesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 244 · prototype

```
Mesh::~Mesh()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838683"></a>

## Mesh::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 247 · function

```
MeshPtr Mesh::create(const string & name)
```

AST · строки 247–250

```
249 Возвращает std::make_shared<Mesh>(name)
```

<a id="sym-1838684"></a>

## Mesh::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 253 · function

```
const string & Mesh::getName() const
```

Границы Ctags · строки 253–256

```
255 Возвращает _name
```

<a id="sym-1838685"></a>

## Mesh::setSourceUri

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 259 · function

```
void Mesh::setSourceUri(const string & sourceUri)
```

Выполняет присваивание _sourceUri из sourceUri. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в _sourceUri значение sourceUri
```

<a id="sym-1838686"></a>

## Mesh::hasSourceUri

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 265 · function

```
bool Mesh::hasSourceUri() const
```

AST · строки 265–268

```
267 Возвращает !_sourceUri.empty()
```

<a id="sym-1838687"></a>

## Mesh::getSourceUri

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 271 · function

```
const string & Mesh::getSourceUri() const
```

Границы Ctags · строки 271–274

```
273 Возвращает _sourceUri
```

<a id="sym-1838688"></a>

## Mesh::getStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 279 · function

```
MeshStreamPtr Mesh::getStream(const string & name) const
```

AST · строки 279–289

```
281 Перебор — for (const auto& stream : _streams)
283   Если (stream->getName() == name)
285     Возвращает stream
288 Возвращает MeshStreamPtr()
```

<a id="sym-1838689"></a>

## Mesh::getStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 295 · function

```
MeshStreamPtr Mesh::getStream(const string & type,unsigned int index) const
```

AST · строки 295–306

```
297 Перебор — for (const auto& stream : _streams)
299   Если (stream->getType() == type && stream->getIndex() == index)
302     Возвращает stream
305 Возвращает MeshStreamPtr()
```

<a id="sym-1838690"></a>

## Mesh::addStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 309 · function

```
void Mesh::addStream(MeshStreamPtr stream)
```

Передаёт управление _streams.push_back с аргументами stream. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает _streams.push_back(stream)
```

<a id="sym-1838691"></a>

## Mesh::removeStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 315 · function

```
void Mesh::removeStream(MeshStreamPtr stream)
```

AST · строки 315–322

```
317 Объявляет — auto it = std::find(_streams.begin(), _streams.end(), stream);
318 Если (it != _streams.end())
320   Вызывает _streams.erase(it)
```

<a id="sym-1838692"></a>

## Mesh::setVertexCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 325 · function

```
void Mesh::setVertexCount(size_t val)
```

Выполняет присваивание _vertexCount из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–328

```
327 Записывает в _vertexCount значение val
```

<a id="sym-1838693"></a>

## Mesh::getVertexCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 331 · function

```
size_t Mesh::getVertexCount() const
```

AST · строки 331–334

```
333 Возвращает _vertexCount
```

<a id="sym-1838694"></a>

## Mesh::setMinimumBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 337 · function

```
void Mesh::setMinimumBounds(const Vector3 & val)
```

Выполняет присваивание _minimumBounds из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в _minimumBounds значение val
```

<a id="sym-1838695"></a>

## Mesh::getMinimumBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 343 · function

```
const Vector3 & Mesh::getMinimumBounds() const
```

Границы Ctags · строки 343–346

```
345 Возвращает _minimumBounds
```

<a id="sym-1838696"></a>

## Mesh::setMaximumBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 349 · function

```
void Mesh::setMaximumBounds(const Vector3 & v)
```

Выполняет присваивание _maximumBounds из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–352

```
351 Записывает в _maximumBounds значение v
```

<a id="sym-1838697"></a>

## Mesh::getMaximumBounds

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 355 · function

```
const Vector3 & Mesh::getMaximumBounds() const
```

Границы Ctags · строки 355–358

```
357 Возвращает _maximumBounds
```

<a id="sym-1838698"></a>

## Mesh::setSphereCenter

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 361 · function

```
void Mesh::setSphereCenter(const Vector3 & val)
```

Выполняет присваивание _sphereCenter из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–364

```
363 Записывает в _sphereCenter значение val
```

<a id="sym-1838699"></a>

## Mesh::getSphereCenter

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 367 · function

```
const Vector3 & Mesh::getSphereCenter() const
```

Границы Ctags · строки 367–370

```
369 Возвращает _sphereCenter
```

<a id="sym-1838700"></a>

## Mesh::setSphereRadius

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 373 · function

```
void Mesh::setSphereRadius(float val)
```

Выполняет присваивание _sphereRadius из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 373–376

```
375 Записывает в _sphereRadius значение val
```

<a id="sym-1838701"></a>

## Mesh::getSphereRadius

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 379 · function

```
float Mesh::getSphereRadius() const
```

AST · строки 379–382

```
381 Возвращает _sphereRadius
```

<a id="sym-1838702"></a>

## Mesh::getPartitionCount

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 385 · function

```
size_t Mesh::getPartitionCount() const
```

Возвращает результат _partitions.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает _partitions.size()
```

<a id="sym-1838703"></a>

## Mesh::addPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 391 · function

```
void Mesh::addPartition(MeshPartitionPtr partition)
```

Передаёт управление _partitions.push_back с аргументами partition. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает _partitions.push_back(partition)
```

<a id="sym-1838704"></a>

## Mesh::getPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 397 · function

```
MeshPartitionPtr Mesh::getPartition(size_t partIndex) const
```

Возвращает результат индексирования _partitions значением partIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _partitions.

AST · строки 397–400

```
399 Возвращает _partitions[partIndex]
```

<a id="sym-1838705"></a>

## Mesh::generateTextureCoordinates

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 406 · prototype

```
MeshStreamPtr Mesh::generateTextureCoordinates(MeshStreamPtr positionStream)
```

Комментарий исходника

```
Create texture coordinates from the given positions.
The texture coordinates are all initialize to a zero value.
@param positionStream Input position stream
@return The generated texture coordinate stream
```

<a id="sym-1838706"></a>

## Mesh::generateNormals

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 411 · prototype

```
MeshStreamPtr Mesh::generateNormals(MeshStreamPtr positionStream)
```

Комментарий исходника

```
Generate face normals from the given positions.
@param positionStream Input position stream
@return The generated normal stream
```

<a id="sym-1838707"></a>

## Mesh::generateTangents

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 418 · prototype

```
MeshStreamPtr Mesh::generateTangents(MeshStreamPtr positionStream,MeshStreamPtr normalStream,MeshStreamPtr texcoordStream)
```

Комментарий исходника

```
Generate tangents from the given positions, normals, and texture coordinates.
@param positionStream Input position stream
@param normalStream Input normal stream
@param texcoordStream Input texcoord stream
@return The generated tangent stream, on success; otherwise, a null pointer.
```

<a id="sym-1838708"></a>

## Mesh::generateBitangents

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 424 · prototype

```
MeshStreamPtr Mesh::generateBitangents(MeshStreamPtr normalStream,MeshStreamPtr tangentStream)
```

Комментарий исходника

```
Generate bitangents from the given normals and tangents.
@param normalStream Input normal stream
@param tangentStream Input tangent stream
@return The generated bitangent stream, on success; otherwise, a null pointer.
```

<a id="sym-1838709"></a>

## Mesh::mergePartitions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 427 · prototype

```
void Mesh::mergePartitions()
```

Комментарий исходника

```
Merge all mesh partitions into one.
```

<a id="sym-1838710"></a>

## Mesh::splitByUdims

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Mesh.h, строка 430 · prototype

```
void Mesh::splitByUdims()
```

Комментарий исходника

```
Split the mesh into a single partition per UDIM.
```

<a id="sym-1838711"></a>

## OiioImageLoader::OiioImageLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/OiioImageLoader.h, строка 26 · function

```
OiioImageLoader::OiioImageLoader()
```

AST · строки 26–44

```
29 Вызывает _extensions.insert(BMP_EXTENSION)
30 Вызывает _extensions.insert(GIF_EXTENSION)
31 Вызывает _extensions.insert(HDR_EXTENSION)
32 Вызывает _extensions.insert(JPG_EXTENSION)
33 Вызывает _extensions.insert(JPEG_EXTENSION)
34 Вызывает _extensions.insert(PIC_EXTENSION)
35 Вызывает _extensions.insert(PNG_EXTENSION)
36 Вызывает _extensions.insert(PSD_EXTENSION)
37 Вызывает _extensions.insert(TGA_EXTENSION)
38 Вызывает _extensions.insert(EXR_EXTENSION)
39 Вызывает _extensions.insert(TIF_EXTENSION)
40 Вызывает _extensions.insert(TIFF_EXTENSION)
41 Вызывает _extensions.insert(TX_EXTENSION)
42 Вызывает _extensions.insert(TXT_EXTENSION)
43 Вызывает _extensions.insert(TXR_EXTENSION)
```

<a id="sym-1838712"></a>

## OiioImageLoader::~OiioImageLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/OiioImageLoader.h, строка 45 · function

```
OiioImageLoader::~OiioImageLoader()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1838713"></a>

## OiioImageLoader::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/OiioImageLoader.h, строка 48 · function

```
OiioImageLoaderPtr OiioImageLoader::create()
```

AST · строки 48–48

```
48 Возвращает std::make_shared<OiioImageLoader>()
```

<a id="sym-1838714"></a>

## OiioImageLoader::saveImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/OiioImageLoader.h, строка 51 · prototype

```
bool OiioImageLoader::saveImage(const FilePath & filePath,ConstImagePtr image,bool verticalFlip=false)
```

Комментарий исходника

```
Save an image to the file system.
```

<a id="sym-1838715"></a>

## OiioImageLoader::loadImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/OiioImageLoader.h, строка 56 · prototype

```
ImagePtr OiioImageLoader::loadImage(const FilePath & filePath)
```

Комментарий исходника

```
Load an image from the file system.
```

<a id="sym-1838716"></a>

## ShaderMaterial::ShaderMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 42 · prototype

```
ShaderMaterial::ShaderMaterial()
```

Вхождение вызова · строки 42–42

```
42 В теле другой функции вызывается ShaderMaterial(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1838717"></a>

## ShaderMaterial::~ShaderMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 43 · prototype

```
ShaderMaterial::~ShaderMaterial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838718"></a>

## ShaderMaterial::setDocument

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 46 · prototype

```
void ShaderMaterial::setDocument(DocumentPtr doc)
```

Комментарий исходника

```
Set the renderable element associated with this ShaderMaterial
```

<a id="sym-1838719"></a>

## ShaderMaterial::getDocument

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 49 · prototype

```
DocumentPtr ShaderMaterial::getDocument() const
```

Комментарий исходника

```
Return the document associated with this ShaderMaterial
```

<a id="sym-1838720"></a>

## ShaderMaterial::setElement

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 52 · prototype

```
void ShaderMaterial::setElement(TypedElementPtr val)
```

Комментарий исходника

```
Set the renderable element associated with this ShaderMaterial
```

<a id="sym-1838721"></a>

## ShaderMaterial::getElement

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 55 · prototype

```
TypedElementPtr ShaderMaterial::getElement() const
```

Комментарий исходника

```
Return the renderable element associated with this ShaderMaterial
```

<a id="sym-1838722"></a>

## ShaderMaterial::setMaterialNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 58 · prototype

```
void ShaderMaterial::setMaterialNode(NodePtr node)
```

Комментарий исходника

```
Set the ShaderMaterial node associated with this ShaderMaterial
```

<a id="sym-1838723"></a>

## ShaderMaterial::getMaterialNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 61 · prototype

```
NodePtr ShaderMaterial::getMaterialNode() const
```

Комментарий исходника

```
Return the ShaderMaterial node associated with this ShaderMaterial
```

<a id="sym-1838724"></a>

## ShaderMaterial::setUdim

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 64 · prototype

```
void ShaderMaterial::setUdim(const std::string & val)
```

Комментарий исходника

```
Set udim identifier
```

<a id="sym-1838725"></a>

## ShaderMaterial::getUdim

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 67 · prototype

```
const std::string & ShaderMaterial::getUdim()
```

Комментарий исходника

```
Get any associated udim identifier
```

<a id="sym-1838726"></a>

## ShaderMaterial::loadSource

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 70 · prototype

```
bool ShaderMaterial::loadSource(const FilePath & vertexShaderFile,const FilePath & pixelShaderFile,bool hasTransparency)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838727"></a>

## ShaderMaterial::generateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 76 · prototype

```
bool ShaderMaterial::generateShader(GenContext & context)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838728"></a>

## ShaderMaterial::copyShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 79 · prototype

```
void ShaderMaterial::copyShader(MaterialPtr ShaderMaterial)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838729"></a>

## ShaderMaterial::generateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 82 · prototype

```
bool ShaderMaterial::generateShader(ShaderPtr hwShader)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838730"></a>

## ShaderMaterial::generateEnvironmentShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 85 · prototype

```
bool ShaderMaterial::generateEnvironmentShader(GenContext & context,const FilePath & filename,DocumentPtr stdLib,const FilePath & imagePath)
```

Комментарий исходника

```
Generate an environment background shader
```

<a id="sym-1838731"></a>

## ShaderMaterial::getShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 91 · prototype

```
ShaderPtr ShaderMaterial::getShader() const
```

Комментарий исходника

```
Return the underlying hardware shader.
```

<a id="sym-1838732"></a>

## ShaderMaterial::hasTransparency

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 94 · prototype

```
bool ShaderMaterial::hasTransparency() const
```

Комментарий исходника

```
Return true if this ShaderMaterial has transparency.
```

<a id="sym-1838733"></a>

## ShaderMaterial::bindShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 97 · prototype

```
bool ShaderMaterial::bindShader() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838734"></a>

## ShaderMaterial::bindViewInformation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 100 · prototype

```
void ShaderMaterial::bindViewInformation(CameraPtr camera)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838735"></a>

## ShaderMaterial::bindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 103 · prototype

```
void ShaderMaterial::bindImages(ImageHandlerPtr imageHandler,const FileSearchPath & searchPath,bool enableMipmaps=true)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838736"></a>

## ShaderMaterial::unbindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 108 · prototype

```
void ShaderMaterial::unbindImages(ImageHandlerPtr imageHandler)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838737"></a>

## ShaderMaterial::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 111 · prototype

```
ImagePtr ShaderMaterial::bindImage(const FilePath & filePath,const std::string & uniformName,ImageHandlerPtr imageHandler,const ImageSamplingProperties & samplingProperties)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838738"></a>

## ShaderMaterial::bindLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 117 · prototype

```
void ShaderMaterial::bindLighting(LightHandlerPtr lightHandler,ImageHandlerPtr imageHandler,const ShadowState & shadowState)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838739"></a>

## ShaderMaterial::bindMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 122 · prototype

```
void ShaderMaterial::bindMesh(MeshPtr mesh)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838740"></a>

## ShaderMaterial::bindPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 125 · prototype

```
bool ShaderMaterial::bindPartition(MeshPartitionPtr part) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838741"></a>

## ShaderMaterial::drawPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 128 · prototype

```
void ShaderMaterial::drawPartition(MeshPartitionPtr part) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838742"></a>

## ShaderMaterial::unbindGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 131 · prototype

```
void ShaderMaterial::unbindGeometry()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838743"></a>

## ShaderMaterial::getPublicUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 134 · prototype

```
VariableBlock * ShaderMaterial::getPublicUniforms() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838744"></a>

## ShaderMaterial::findUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 137 · prototype

```
ShaderPort * ShaderMaterial::findUniform(const std::string & path) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838745"></a>

## ShaderMaterial::modifyUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 140 · prototype

```
void ShaderMaterial::modifyUniform(const std::string & path,ConstValuePtr value,std::string valueString=EMPTY_STRING)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838746"></a>

## ShaderMaterial::clearShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderMaterial.h, строка 145 · prototype

```
void ShaderMaterial::clearShader()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1838747"></a>

## ShaderRenderer::~ShaderRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 43 · function

```
ShaderRenderer::~ShaderRenderer()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1838748"></a>

## ShaderRenderer::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 49 · function

```
void ShaderRenderer::initialize(RenderContextHandle=nullptr)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1838749"></a>

## ShaderRenderer::setCamera

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 52 · function

```
void ShaderRenderer::setCamera(CameraPtr camera)
```

Выполняет присваивание _camera из camera. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в _camera значение camera
```

<a id="sym-1838750"></a>

## ShaderRenderer::getCamera

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 58 · function

```
CameraPtr ShaderRenderer::getCamera() const
```

AST · строки 58–61

```
60 Возвращает _camera
```

<a id="sym-1838751"></a>

## ShaderRenderer::setImageHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 64 · function

```
void ShaderRenderer::setImageHandler(ImageHandlerPtr imageHandler)
```

Выполняет присваивание _imageHandler из imageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в _imageHandler значение imageHandler
```

<a id="sym-1838752"></a>

## ShaderRenderer::getImageHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 70 · function

```
ImageHandlerPtr ShaderRenderer::getImageHandler() const
```

AST · строки 70–73

```
72 Возвращает _imageHandler
```

<a id="sym-1838753"></a>

## ShaderRenderer::setLightHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 76 · function

```
void ShaderRenderer::setLightHandler(LightHandlerPtr lightHandler)
```

Выполняет присваивание _lightHandler из lightHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в _lightHandler значение lightHandler
```

<a id="sym-1838754"></a>

## ShaderRenderer::getLightHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 82 · function

```
LightHandlerPtr ShaderRenderer::getLightHandler() const
```

AST · строки 82–85

```
84 Возвращает _lightHandler
```

<a id="sym-1838755"></a>

## ShaderRenderer::setGeometryHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 88 · function

```
void ShaderRenderer::setGeometryHandler(GeometryHandlerPtr geometryHandler)
```

Выполняет присваивание _geometryHandler из geometryHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в _geometryHandler значение geometryHandler
```

<a id="sym-1838756"></a>

## ShaderRenderer::getGeometryHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 94 · function

```
GeometryHandlerPtr ShaderRenderer::getGeometryHandler() const
```

AST · строки 94–97

```
96 Возвращает _geometryHandler
```

<a id="sym-1838757"></a>

## ShaderRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 104 · prototype

```
void ShaderRenderer::createProgram(ShaderPtr shader)
```

Комментарий исходника

```
Create program based on an input shader.
```

<a id="sym-1838758"></a>

## ShaderRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 108 · prototype

```
void ShaderRenderer::createProgram(const StageMap & stages)
```

Комментарий исходника

```
Create program based on shader stage source code.
@param stages Map of name and source code for the shader stages.
```

<a id="sym-1838759"></a>

## ShaderRenderer::validateInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 111 · function

```
void ShaderRenderer::validateInputs()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1838760"></a>

## ShaderRenderer::updateUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 114 · prototype

```
void ShaderRenderer::updateUniform(const string & name,ConstValuePtr value)
```

Комментарий исходника

```
Update the program with value of the uniform.
```

<a id="sym-1838761"></a>

## ShaderRenderer::setSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 117 · prototype

```
void ShaderRenderer::setSize(unsigned int width,unsigned int height)
```

Комментарий исходника

```
Set the size of the rendered image.
```

<a id="sym-1838762"></a>

## ShaderRenderer::render

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 120 · function

```
void ShaderRenderer::render()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1838763"></a>

## ShaderRenderer::captureImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 127 · function

```
ImagePtr ShaderRenderer::captureImage(ImagePtr=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 127–130

```
129 Возвращает nullptr
```

<a id="sym-1838764"></a>

## ShaderRenderer::ShaderRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 135 · prototype

```
ShaderRenderer::ShaderRenderer(unsigned int width,unsigned int height,Image::BaseType baseType,MatrixConvention matrixConvention=MatrixConvention::OpenGL)
```

Вхождение вызова · строки 135–136

```
135 В теле другой функции вызывается ShaderRenderer(unsigned int width, unsigned int height, Image::BaseType baseType, MatrixConvention matrixConvention = MatrixConvention::OpenGL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1838765"></a>

## ExceptionRenderError::ExceptionRenderError

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 158 · function

```
ExceptionRenderError::ExceptionRenderError(const string & msg,const StringVec & errorLog=StringVec ())
```

AST · строки 158–162

```
158 Инициализирует — : Exception(msg), _errorLog(errorLog)
161 Пустое тело функции.
```

<a id="sym-1838766"></a>

## ExceptionRenderError::ExceptionRenderError

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 164 · function

```
ExceptionRenderError::ExceptionRenderError(const ExceptionRenderError & e)
```

AST · строки 164–168

```
164 Инициализирует — : Exception(e), _errorLog(e._errorLog)
167 Пустое тело функции.
```

<a id="sym-1838767"></a>

## ExceptionRenderError::operator =

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 170 · function

```
ExceptionRenderError & ExceptionRenderError::operator =(const ExceptionRenderError & e)
```

Границы Ctags · строки 170–175

```
172 Вызывает Exception::operator=(e)
173 Записывает в _errorLog значение e._errorLog
174 Возвращает *this
```

<a id="sym-1838768"></a>

## ExceptionRenderError::errorLog

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/ShaderRenderer.h, строка 177 · function

```
const StringVec & ExceptionRenderError::errorLog() const
```

Границы Ctags · строки 177–180

```
179 Возвращает _errorLog
```

<a id="sym-1838769"></a>

## StbImageLoader::StbImageLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/StbImageLoader.h, строка 24 · function

```
StbImageLoader::StbImageLoader()
```

AST · строки 24–36

```
27 Вызывает _extensions.insert(BMP_EXTENSION)
28 Вызывает _extensions.insert(GIF_EXTENSION)
29 Вызывает _extensions.insert(HDR_EXTENSION)
30 Вызывает _extensions.insert(JPG_EXTENSION)
31 Вызывает _extensions.insert(JPEG_EXTENSION)
32 Вызывает _extensions.insert(PIC_EXTENSION)
33 Вызывает _extensions.insert(PNG_EXTENSION)
34 Вызывает _extensions.insert(PSD_EXTENSION)
35 Вызывает _extensions.insert(TGA_EXTENSION)
```

<a id="sym-1838770"></a>

## StbImageLoader::~StbImageLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/StbImageLoader.h, строка 37 · function

```
StbImageLoader::~StbImageLoader()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1838771"></a>

## StbImageLoader::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/StbImageLoader.h, строка 40 · function

```
StbImageLoaderPtr StbImageLoader::create()
```

AST · строки 40–40

```
40 Возвращает std::make_shared<StbImageLoader>()
```

<a id="sym-1838772"></a>

## StbImageLoader::saveImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/StbImageLoader.h, строка 43 · prototype

```
bool StbImageLoader::saveImage(const FilePath & filePath,ConstImagePtr image,bool verticalFlip=false)
```

Комментарий исходника

```
Save an image to the file system.
```

<a id="sym-1838773"></a>

## StbImageLoader::loadImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/StbImageLoader.h, строка 48 · prototype

```
ImagePtr StbImageLoader::loadImage(const FilePath & filePath)
```

Комментарий исходника

```
Load an image from the file system.
```

<a id="sym-1838774"></a>

## TextureBaker::setExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 35 · function

```
void TextureBaker::setExtension(const string & extension)
```

Выполняет присваивание _extension из extension. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в _extension значение extension
```

<a id="sym-1838775"></a>

## TextureBaker::getExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 41 · function

```
const string & TextureBaker::getExtension() const
```

Границы Ctags · строки 41–44

```
43 Возвращает _extension
```

<a id="sym-1838776"></a>

## TextureBaker::setColorSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 52 · function

```
void TextureBaker::setColorSpace(const string & colorSpace)
```

Выполняет присваивание _colorSpace из colorSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в _colorSpace значение colorSpace
```

<a id="sym-1838777"></a>

## TextureBaker::getColorSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 58 · function

```
const string & TextureBaker::getColorSpace() const
```

Границы Ctags · строки 58–61

```
60 Возвращает _colorSpace
```

<a id="sym-1838778"></a>

## TextureBaker::setDistanceUnit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 64 · function

```
void TextureBaker::setDistanceUnit(const string & unitSpace)
```

Выполняет присваивание _distanceUnit из unitSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в _distanceUnit значение unitSpace
```

<a id="sym-1838779"></a>

## TextureBaker::getDistanceUnit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 70 · function

```
const string & TextureBaker::getDistanceUnit() const
```

Границы Ctags · строки 70–73

```
72 Возвращает _distanceUnit
```

<a id="sym-1838780"></a>

## TextureBaker::setAverageImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 76 · function

```
void TextureBaker::setAverageImages(bool enable)
```

Выполняет присваивание _averageImages из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в _averageImages значение enable
```

<a id="sym-1838781"></a>

## TextureBaker::getAverageImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 82 · function

```
bool TextureBaker::getAverageImages() const
```

AST · строки 82–85

```
84 Возвращает _averageImages
```

<a id="sym-1838782"></a>

## TextureBaker::setOptimizeConstants

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 88 · function

```
void TextureBaker::setOptimizeConstants(bool enable)
```

Выполняет присваивание _optimizeConstants из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в _optimizeConstants значение enable
```

<a id="sym-1838783"></a>

## TextureBaker::getOptimizeConstants

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 94 · function

```
bool TextureBaker::getOptimizeConstants() const
```

AST · строки 94–97

```
96 Возвращает _optimizeConstants
```

<a id="sym-1838784"></a>

## TextureBaker::setOutputImagePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 101 · function

```
void TextureBaker::setOutputImagePath(const FilePath & outputImagePath)
```

Выполняет присваивание _outputImagePath из outputImagePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в _outputImagePath значение outputImagePath
```

<a id="sym-1838785"></a>

## TextureBaker::getOutputImagePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 107 · function

```
const FilePath & TextureBaker::getOutputImagePath()
```

Границы Ctags · строки 107–110

```
109 Возвращает _outputImagePath
```

<a id="sym-1838786"></a>

## TextureBaker::setBakedGraphName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 113 · function

```
void TextureBaker::setBakedGraphName(const string & name)
```

Выполняет присваивание _bakedGraphName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в _bakedGraphName значение name
```

<a id="sym-1838787"></a>

## TextureBaker::getBakedGraphName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 119 · function

```
const string & TextureBaker::getBakedGraphName() const
```

Границы Ctags · строки 119–122

```
121 Возвращает _bakedGraphName
```

<a id="sym-1838788"></a>

## TextureBaker::setBakedGeomInfoName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 125 · function

```
void TextureBaker::setBakedGeomInfoName(const string & name)
```

Выполняет присваивание _bakedGeomInfoName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в _bakedGeomInfoName значение name
```

<a id="sym-1838789"></a>

## TextureBaker::getBakedGeomInfoName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 131 · function

```
const string & TextureBaker::getBakedGeomInfoName() const
```

Границы Ctags · строки 131–134

```
133 Возвращает _bakedGeomInfoName
```

<a id="sym-1838790"></a>

## TextureBaker::getTextureFilenameTemplate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 137 · function

```
const string & TextureBaker::getTextureFilenameTemplate() const
```

Границы Ctags · строки 137–140

```
139 Возвращает _textureFilenameTemplate
```

<a id="sym-1838791"></a>

## TextureBaker::setTextureFilenameTemplate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 143 · function

```
void TextureBaker::setTextureFilenameTemplate(const string & filenameTemplate)
```

AST · строки 143–147

```
145 Записывает в _textureFilenameTemplate значение (filenameTemplate.find("$EXTENSION") == string::npos) ? filenameTemplate + ".$EXTENSION" : filenameTemplate
```

<a id="sym-1838792"></a>

## TextureBaker::setFilenameTemplateVarOverride

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 150 · function

```
void TextureBaker::setFilenameTemplateVarOverride(const string & key,const string & value)
```

AST · строки 150–156

```
152 Если (_permittedOverrides.count(key))
154   Записывает в _texTemplateOverrides[key] значение value
```

<a id="sym-1838793"></a>

## TextureBaker::setOutputStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 159 · function

```
void TextureBaker::setOutputStream(std::ostream * outputStream)
```

Выполняет присваивание _outputStream из outputStream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в _outputStream значение outputStream
```

<a id="sym-1838794"></a>

## TextureBaker::getOutputStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 165 · function

```
std::ostream * TextureBaker::getOutputStream() const
```

AST · строки 165–168

```
167 Возвращает _outputStream
```

<a id="sym-1838795"></a>

## TextureBaker::setHashImageNames

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 173 · function

```
void TextureBaker::setHashImageNames(bool enable)
```

Выполняет присваивание _hashImageNames из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в _hashImageNames значение enable
```

<a id="sym-1838796"></a>

## TextureBaker::getHashImageNames

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 179 · function

```
bool TextureBaker::getHashImageNames() const
```

AST · строки 179–182

```
181 Возвращает _hashImageNames
```

<a id="sym-1838797"></a>

## TextureBaker::setTextureSpaceMin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 185 · function

```
void TextureBaker::setTextureSpaceMin(const Vector2 & min)
```

Выполняет присваивание _textureSpaceMin из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в _textureSpaceMin значение min
```

<a id="sym-1838798"></a>

## TextureBaker::getTextureSpaceMin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 191 · function

```
Vector2 TextureBaker::getTextureSpaceMin() const
```

AST · строки 191–194

```
193 Возвращает _textureSpaceMin
```

<a id="sym-1838799"></a>

## TextureBaker::setTextureSpaceMax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 197 · function

```
void TextureBaker::setTextureSpaceMax(const Vector2 & max)
```

Выполняет присваивание _textureSpaceMax из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в _textureSpaceMax значение max
```

<a id="sym-1838800"></a>

## TextureBaker::getTextureSpaceMax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 203 · function

```
Vector2 TextureBaker::getTextureSpaceMax() const
```

AST · строки 203–206

```
205 Возвращает _textureSpaceMax
```

<a id="sym-1838801"></a>

## TextureBaker::setupUnitSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 209 · prototype

```
void TextureBaker::setupUnitSystem(DocumentPtr unitDefinitions)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838827)

Комментарий исходника

```
Set up the unit definitions to be used in baking.
```

<a id="sym-1838802"></a>

## TextureBaker::bakeShaderInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 212 · prototype

```
void TextureBaker::bakeShaderInputs(NodePtr material,NodePtr shader,GenContext & context,const string & udim=EMPTY_STRING)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838821)

Комментарий исходника

```
Bake textures for all graph inputs of the given shader.
```

<a id="sym-1838803"></a>

## TextureBaker::bakeGraphOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 215 · prototype

```
void TextureBaker::bakeGraphOutput(OutputPtr output,GenContext & context,const StringMap & filenameTemplateMap)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838822)

Комментарий исходника

```
Bake a texture for the given graph output.
```

<a id="sym-1838804"></a>

## TextureBaker::optimizeBakedTextures

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 218 · prototype

```
void TextureBaker::optimizeBakedTextures(NodePtr shader)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838823)

Комментарий исходника

```
Optimize baked textures before writing.
```

<a id="sym-1838805"></a>

## TextureBaker::bakeMaterialToDoc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 221 · prototype

```
DocumentPtr TextureBaker::bakeMaterialToDoc(DocumentPtr doc,const FileSearchPath & searchPath,const string & materialPath,const StringVec & udimSet,std::string & documentName)
```

Комментарий исходника

```
Bake material to document in memory and write baked textures to disk.
```

<a id="sym-1838806"></a>

## TextureBaker::bakeAllMaterials

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 226 · prototype

```
void TextureBaker::bakeAllMaterials(DocumentPtr doc,const FileSearchPath & searchPath,const FilePath & outputFileName)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838826)

Комментарий исходника

```
Bake materials in the given document and write them to disk.  If multiple documents are written,
then the given output filename will be used as a template.
```

<a id="sym-1838807"></a>

## TextureBaker::writeDocumentPerMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 230 · function

```
void TextureBaker::writeDocumentPerMaterial(bool value)
```

Выполняет присваивание _writeDocumentPerMaterial из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в _writeDocumentPerMaterial значение value
```

<a id="sym-1838808"></a>

## TextureBaker::getValueStringFromColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 235 · prototype

```
string TextureBaker::getValueStringFromColor(const Color4 & color,const string & type)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838815)

<a id="sym-1838809"></a>

## TextureBaker::TextureBaker

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 256 · prototype

```
TextureBaker::TextureBaker(unsigned int width,unsigned int height,Image::BaseType baseType,bool flipSavedImage)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838816)

<a id="sym-1838810"></a>

## TextureBaker::initializeFileTemplateMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 259 · prototype

```
StringMap TextureBaker::initializeFileTemplateMap(InputPtr input,NodePtr shader,const string & udim=EMPTY_STRING)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838819)

Комментарий исходника

```
Populate file template variable naming map
```

<a id="sym-1838811"></a>

## TextureBaker::findVarInTemplate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 262 · prototype

```
size_t TextureBaker::findVarInTemplate(const string & filename,const string & var,size_t start=0)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838817)

Комментарий исходника

```
Find first occurrence of variable in filename from start index onwards
```

<a id="sym-1838812"></a>

## TextureBaker::generateTextureFilename

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 265 · prototype

```
FilePath TextureBaker::generateTextureFilename(const StringMap & fileTemplateMap)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838818)

Комментарий исходника

```
Generate a texture filename for the given graph output.
```

<a id="sym-1838813"></a>

## TextureBaker::generateNewDocumentFromShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 268 · prototype

```
DocumentPtr TextureBaker::generateNewDocumentFromShader(NodePtr shader,const StringVec & udimSet)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838824)

Комментарий исходника

```
Create document that links shader outputs to a material.
```

<a id="sym-1838814"></a>

## TextureBaker::writeBakedImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.h, строка 271 · prototype

```
bool TextureBaker::writeBakedImage(const BakedImage & baked,ImagePtr image)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838820)

Комментарий исходника

```
Write a baked image to disk, returning true if the write was successful.
```

<a id="sym-1838815"></a>

## TextureBaker::getValueStringFromColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 30 · function

```
string TextureBaker::getValueStringFromColor(const Color4 & color,const string & type)
```

AST · строки 30–49

```
32 Если (type == "color4" || type == "vector4")
34   Возвращает toValueString(color)
36 Если (type == "color3" || type == "vector3")
38   Возвращает toValueString(Vector3(color[0], color[1], color[2]))
40 Если (type == "vector2")
42   Возвращает toValueString(Vector2(color[0], color[1]))
44 Если (type == "float")
46   Возвращает toValueString(color[0])
48 Возвращает EMPTY_STRING
```

<a id="sym-1838816"></a>

## TextureBaker::TextureBaker

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 52 · function

```
TextureBaker::TextureBaker(unsigned int width,unsigned int height,Image::BaseType baseType,bool flipSavedImage)
```

AST · строки 52–101

```
52 Инициализирует — : Renderer(width, height, baseType), _distanceUnit("meter"), _averageImages(false), _optimizeConstants(true), _bakedGraphName("NG_baked"), _bakedGeomInfoName("GI_baked"), _textureFilenameTemplate("$MATERIAL_$SHADINGMODEL_$INPUT$UDIMPREFIX$UDIM.$EXTENSION"), _outputStream(&std::cout), _hashImageNames(false), _textureSpaceMin(0.0f), _textureSpaceMax(1.0f), _generator(ShaderGen::create()), _permittedOverrides({ "$ASSET", "$MATERIAL", "$UDIMPREFIX" }), _flipSavedImage(flipSavedImage), _writeDocumentPerMaterial(true), _bakedTextureDoc(nullptr)
70 Если (baseType == Image::BaseType::UINT8)
72   Ветка препроцессора — #if MATERIALX_BUILD_OIIO
73     Записывает в _extension значение ImageLoader::TIFF_EXTENSION
74     Ветка препроцессора — #else
75       Записывает в _extension значение ImageLoader::PNG_EXTENSION
77   Записывает в _colorSpace значение SRGB_TEXTURE
79 Иначе
81   Ветка препроцессора — #if MATERIALX_BUILD_OIIO
82     Записывает в _extension значение ImageLoader::EXR_EXTENSION
83     Ветка препроцессора — #else
84       Записывает в _extension значение ImageLoader::HDR_EXTENSION
86   Записывает в _colorSpace значение LIN_REC709
90 Вызывает Renderer::initialize()
93 Записывает в Renderer::_imageHandler значение Renderer::createImageHandler(StbImageLoader::create())
94 Ветка препроцессора — #if MATERIALX_BUILD_OIIO
95   Вызывает Renderer::_imageHandler->addLoader(OiioImageLoader::create())
99 Записывает в _frameCaptureImage значение Image::create(width, height, 4, baseType)
100 Вызывает _frameCaptureImage->createResourceBuffer()
```

<a id="sym-1838817"></a>

## TextureBaker::findVarInTemplate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 104 · function

```
size_t TextureBaker::findVarInTemplate(const string & filename,const string & var,size_t start)
```

AST · строки 104–116

```
106 Объявляет — size_t i = filename.find(var, start);
107 Если (var == "$UDIM" && i != string::npos)
109   Объявляет — size_t udimPrefix = filename.find("$UDIMPREFIX", start);
110   Если (i == udimPrefix)
112     Записывает в i значение filename.find(var, i + 1)
115 Возвращает i
```

<a id="sym-1838818"></a>

## TextureBaker::generateTextureFilename

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 119 · function

```
FilePath TextureBaker::generateTextureFilename(const StringMap & filenameTemplateMap)
```

AST · строки 119–142

```
121 Объявляет — string bakedImageName = _textureFilenameTemplate;
123 Перебор — for (auto& pair : filenameTemplateMap)
125   Объявляет — string replacement = (_texTemplateOverrides.count(pair.first)) ? _texTemplateOverrides[pair.first] : pair.second;
126   Записывает в replacement значение (filenameTemplateMap.at("$UDIM").empty() && pair.first == "$UDIMPREFIX") ? EMPTY_STRING : replacement
128   Цикл — for (size_t i = 0; (i = findVarInTemplate(bakedImageName, pair.first, i)) != string::npos; i++)
130     Вызывает bakedImageName.replace(i, pair.first.length(), replacement)
134 Если (_hashImageNames)
136   Объявляет — std::stringstream hashStream;
137   Операция — hashStream << std::hash<std::string>{}(bakedImageName)
138   Операция — hashStream << "." + getExtension()
139   Записывает в bakedImageName значение hashStream.str()
141 Возвращает _outputImagePath / bakedImageName
```

<a id="sym-1838819"></a>

## TextureBaker::initializeFileTemplateMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 145 · function

```
StringMap TextureBaker::initializeFileTemplateMap(InputPtr input,NodePtr shader,const string & udim)
```

AST · строки 145–158

```
147 Объявляет — FilePath assetPath = FilePath(shader->getActiveSourceUri());
148 Вызывает assetPath.removeExtension()
149 Объявляет — StringMap filenameTemplateMap;
150 Записывает в filenameTemplateMap["$ASSET"] значение assetPath.getBaseName()
151 Записывает в filenameTemplateMap["$INPUT"] значение _bakedInputMap[input->getName()]
152 Записывает в filenameTemplateMap["$EXTENSION"] значение _extension
153 Записывает в filenameTemplateMap["$MATERIAL"] значение _material->getName()
154 Записывает в filenameTemplateMap["$SHADINGMODEL"] значение shader->getCategory()
155 Записывает в filenameTemplateMap["$UDIM"] значение udim
156 Записывает в filenameTemplateMap["$UDIMPREFIX"] значение DEFAULT_UDIM_PREFIX
157 Возвращает filenameTemplateMap
```

<a id="sym-1838820"></a>

## TextureBaker::writeBakedImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 161 · function

```
bool TextureBaker::writeBakedImage(const BakedImage & baked,ImagePtr image)
```

AST · строки 161–178

```
163 Если (!Renderer::_imageHandler->saveImage(baked.filename, image, _flipSavedImage))
165   Если (_outputStream)
167     Операция — *_outputStream << "Failed to write baked image: " << baked.filename.asString() << std::endl
169   Возвращает false
172 Если (_outputStream)
174   Операция — *_outputStream << "Wrote baked image: " << baked.filename.asString() << std::endl
177 Возвращает true
```

<a id="sym-1838821"></a>

## TextureBaker::bakeShaderInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 181 · function

```
void TextureBaker::bakeShaderInputs(NodePtr material,NodePtr shader,GenContext & context,const string & udim)
```

AST · строки 181–218

```
183 Записывает в _material значение material
185 Если (!shader)
187   Завершает вызов без значения
190 Объявляет — std::unordered_map<OutputPtr, InputPtr> bakedOutputMap;
191 Перебор — for (InputPtr input : shader->getInputs())
193   Объявляет — OutputPtr output = input->getConnectedOutput();
194   Если (output && !bakedOutputMap.count(output))
196     Записывает в bakedOutputMap[output] значение input
197     Записывает в _bakedInputMap[input->getName()] значение input->getName()
200     Объявляет — NodePtr worldSpaceNode = connectsToWorldSpaceNode(output);
201     Если (worldSpaceNode)
203       Вызывает output->setConnectedNode(worldSpaceNode->getConnectedNode("in"))
204       Записывает в _worldSpaceNodes[input->getName()] значение worldSpaceNode
206     Объявляет — StringMap filenameTemplateMap = initializeFileTemplateMap(input, shader, udim);
207     Вызывает bakeGraphOutput(output, context, filenameTemplateMap)
209   Иначе
209     Если (bakedOutputMap.count(output))
212       Записывает в _bakedInputMap[input->getName()] значение bakedOutputMap[output]->getName()
217 Вызывает Renderer::_imageHandler->clearImageCache()
```

<a id="sym-1838822"></a>

## TextureBaker::bakeGraphOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 221 · function

```
void TextureBaker::bakeGraphOutput(OutputPtr output,GenContext & context,const StringMap & filenameTemplateMap)
```

AST · строки 221–259

```
223 Если (!output)
225   Завершает вызов без значения
228 Объявляет — bool encodeSrgb = _colorSpace == SRGB_TEXTURE && output->isColorType();
229 Вызывает Renderer::getFramebuffer()->setEncodeSrgb(encodeSrgb)
231 Объявляет — ShaderPtr shader = _generator->generate("BakingShader", output, context);
232 Вызывает Renderer::createProgram(shader)
235 Вызывает Renderer::renderTextureSpace(getTextureSpaceMin(), getTextureSpaceMax())
236 Объявляет — string texturefilepath = generateTextureFilename(filenameTemplateMap);
237 Вызывает Renderer::captureImage(_frameCaptureImage)
240 Объявляет — BakedImage baked;
241 Записывает в baked.filename значение texturefilepath
242 Если (_averageImages)
244   Записывает в baked.uniformColor значение _frameCaptureImage->getAverageColor()
245   Записывает в baked.isUniform значение true
247 Иначе
247   Если (_frameCaptureImage->isUniformColor(&baked.uniformColor))
249     Записывает в baked.isUniform значение true
251 Вызывает _bakedImageMap[output].push_back(baked)
255 Если (!baked.isUniform)
257   Вызывает writeBakedImage(baked, _frameCaptureImage)
```

<a id="sym-1838823"></a>

## TextureBaker::optimizeBakedTextures

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 262 · function

```
void TextureBaker::optimizeBakedTextures(NodePtr shader)
```

AST · строки 262–321

```
264 Если (!shader)
266   Завершает вызов без значения
270 Перебор — for (auto& pair : _bakedImageMap)
272   Объявляет — bool outputIsUniform = true;
273   Перебор — for (BakedImage& baked : pair.second)
275     Если (!baked.isUniform || baked.uniformColor != pair.second[0].uniformColor)
277       Записывает в outputIsUniform значение false
278       Переходит к следующей итерации — continue;
281   Если (outputIsUniform)
283     Объявляет — BakedConstant bakedConstant;
284     Записывает в bakedConstant.color значение pair.second[0].uniformColor
285     Записывает в _bakedConstantMap[pair.first] значение bakedConstant
290 Объявляет — NodeDefPtr shaderNodeDef = shader->getNodeDef();
291 Если (shaderNodeDef)
293   Перебор — for (InputPtr shaderInput : shader->getInputs())
295     Объявляет — OutputPtr output = shaderInput->getConnectedOutput();
296     Если (output && _bakedConstantMap.count(output))
298       Объявляет — InputPtr input = shaderNodeDef->getInput(shaderInput->getName());
299       Если (input)
301         Объявляет — Color4 uniformColor = _bakedConstantMap[output].color;
302         Объявляет — string uniformColorString = getValueStringFromColor(uniformColor, input->getType());
303         Объявляет — string defaultValueString = input->hasValue() ? input->getValue()->getValueString() : EMPTY_STRING;
304         Если (uniformColorString == defaultValueString)
306           Записывает в _bakedConstantMap[output].isDefault значение true
314 Перебор — for (auto& pair : _bakedConstantMap)
316   Если (pair.second.isDefault || _optimizeConstants || _averageImages)
318     Вызывает _bakedImageMap.erase(pair.first)
```

<a id="sym-1838824"></a>

## TextureBaker::generateNewDocumentFromShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 324 · function

```
DocumentPtr TextureBaker::generateNewDocumentFromShader(NodePtr shader,const StringVec & udimSet)
```

AST · строки 324–484

```
326 Если (!shader)
328   Возвращает nullptr
332 Если (!_bakedTextureDoc || _writeDocumentPerMaterial)
334   Записывает в _bakedTextureDoc значение createDocument()
336 Если (shader->getDocument()->hasColorSpace())
338   Вызывает _bakedTextureDoc->setColorSpace(shader->getDocument()->getColorSpace())
342 Объявляет — NodeGraphPtr bakedNodeGraph;
343 Если (!_bakedImageMap.empty())
345   Записывает в _bakedGraphName значение _bakedTextureDoc->createValidChildName(_bakedGraphName)
346   Записывает в bakedNodeGraph значение _bakedTextureDoc->addNodeGraph(_bakedGraphName)
347   Вызывает bakedNodeGraph->setColorSpace(_colorSpace)
349 Записывает в _bakedGeomInfoName значение _bakedTextureDoc->createValidChildName(_bakedGeomInfoName)
350 Объявляет — GeomInfoPtr bakedGeom = !udimSet.empty() ? _bakedTextureDoc->addGeomInfo(_bakedGeomInfoName) : nullptr;
351 Если (bakedGeom)
353   Вызывает bakedGeom->setGeomPropValue(UDIM_SET_PROPERTY, udimSet, "stringarray")
357 Объявляет — NodePtr bakedShader = _bakedTextureDoc->addNode(shader->getCategory(), shader->getName(), shader->getType());
360 Если (_material)
362   Объявляет — string materialName = (_texTemplateOverrides.count("$MATERIAL")) ? _texTemplateOverrides["$MATERIAL"] : _material->getName();
363   Объявляет — NodePtr bakedMaterial = _bakedTextureDoc->addNode(_material->getCategory(), materialName, _material->getType());
364   Перебор — for (auto sourceMaterialInput : _material->getInputs())
366     Объявляет — const string& sourceMaterialInputName = sourceMaterialInput->getName();
367     Объявляет — NodePtr upstreamShader = sourceMaterialInput->getConnectedNode();
368     Если (upstreamShader && (upstreamShader->getNamePath() == shader->getNamePath()))
370       Объявляет — InputPtr bakedMaterialInput = bakedMaterial->getInput(sourceMaterialInputName);
371       Если (!bakedMaterialInput)
373         Записывает в bakedMaterialInput значение bakedMaterial->addInput(sourceMaterialInputName, sourceMaterialInput->getType())
375       Вызывает bakedMaterialInput->setNodeName(bakedShader->getName())
381 Перебор — for (ValueElementPtr valueElem : shader->getChildrenOfType<ValueElement>())
384   Объявляет — InputPtr sourceInput = valueElem->asA<Input>();
385   Если (!sourceInput)
387     Переходит к следующей итерации — continue;
390   Объявляет — OutputPtr output = sourceInput->getConnectedOutput();
393   Если (output && _bakedConstantMap.count(output) && _bakedConstantMap[output].isDefault)
395     Переходит к следующей итерации — continue;
399   Объявляет — const string& sourceName = sourceInput->getName();
400   Объявляет — const string& sourceType = sourceInput->getType();
401   Объявляет — InputPtr bakedInput = bakedShader->getInput(sourceName);
402   Если (!bakedInput)
404     Записывает в bakedInput значение bakedShader->addInput(sourceName, sourceType)
408   Если (output)
411     Если (_optimizeConstants && _bakedConstantMap.count(output))
413       Объявляет — Color4 uniformColor = _bakedConstantMap[output].color;
414       Объявляет — string uniformColorString = getValueStringFromColor(uniformColor, bakedInput->getType());
415       Вызывает bakedInput->setValueString(uniformColorString)
416       Если (bakedInput->isColorType())
418         Вызывает bakedInput->setColorSpace(_colorSpace)
420       Переходит к следующей итерации — continue;
423     Если (!_bakedImageMap.empty())
426       Объявляет — NodePtr bakedImage = bakedNodeGraph->addNode("image", sourceName, sourceType);
427       Объявляет — InputPtr input = bakedImage->addInput("file", "filename");
428       Объявляет — StringMap filenameTemplateMap = initializeFileTemplateMap(bakedInput, shader, udimSet.empty() ? EMPTY_STRING : UDIM_TOKEN);
429       Вызывает input->setValueString(generateTextureFilename(filenameTemplateMap))
432       Объявляет — auto worldSpacePair = _worldSpaceNodes.find(sourceInput->getName());
433       Если (worldSpacePair != _worldSpaceNodes.end())
435         Объявляет — NodePtr origWorldSpaceNode = worldSpacePair->second;
436         Если (origWorldSpaceNode)
438           Объявляет — NodePtr newWorldSpaceNode = bakedNodeGraph->addNode(origWorldSpaceNode->getCategory(), sourceName + "_map", sourceType);
439           Вызывает newWorldSpaceNode->copyContentFrom(origWorldSpaceNode)
440           Объявляет — InputPtr mapInput = newWorldSpaceNode->getInput("in");
441           Если (mapInput)
443             Вызывает mapInput->setNodeName(bakedImage->getName())
445           Записывает в bakedImage значение newWorldSpaceNode
450       Объявляет — OutputPtr bakedOutput = bakedNodeGraph->addOutput(sourceName + "_output", sourceType);
451       Вызывает bakedOutput->setConnectedNode(bakedImage)
452       Вызывает bakedInput->setConnectedOutput(bakedOutput)
455   Иначе
457     Вызывает bakedInput->copyContentFrom(sourceInput)
462 Объявляет — ImagePtr uniformImage = createUniformImage(4, 4, 4, Renderer::_baseType, Color4());
463 Перебор — for (const auto& pair : _bakedImageMap)
465   Перебор — for (const BakedImage& baked : pair.second)
467     Если (baked.isUniform)
469       Вызывает uniformImage->setUniformColor(baked.uniformColor)
470       Вызывает writeBakedImage(baked, uniformImage)
476 Вызывает _bakedImageMap.clear()
477 Вызывает _bakedConstantMap.clear()
478 Вызывает _worldSpaceNodes.clear()
479 Вызывает _bakedInputMap.clear()
480 Записывает в _material значение nullptr
483 Возвращает _bakedTextureDoc
```

<a id="sym-1838825"></a>

## TextureBaker::bakeMaterialToDoc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 487 · function

```
DocumentPtr TextureBaker::bakeMaterialToDoc(DocumentPtr doc,const FileSearchPath & searchPath,const string & materialPath,const StringVec & udimSet,string & documentName)
```

AST · строки 487–567

```
490 Если (_outputStream)
492   Операция — *_outputStream << "Processing material: " << materialPath << std::endl
496 Объявляет — GenContext genContext(_generator);
497 Записывает в genContext.getOptions().targetColorSpaceOverride значение LIN_REC709
498 Записывает в genContext.getOptions().fileTextureVerticalFlip значение true
499 Записывает в genContext.getOptions().targetDistanceUnit значение _distanceUnit
501 Объявляет — DefaultColorManagementSystemPtr cms;
502 Ветка препроцессора — #ifdef MATERIALX_BUILD_OCIO
503   Защищённый блок — try
505     Записывает в cms значение OcioColorManagementSystem::createFromBuiltinConfig( "ocio://studio-config-latest", genContext.getShaderGenerator().getTarget())
509     Обработчик исключения — catch (const std::exception& /*e*/)
511       Записывает в cms значение DefaultColorManagementSystem::create(genContext.getShaderGenerator().getTarget())
513   Ветка препроцессора — #else
514     Записывает в cms значение DefaultColorManagementSystem::create(genContext.getShaderGenerator().getTarget())
516 Вызывает cms->loadLibrary(doc)
517 Вызывает genContext.registerSourceCodeSearchPath(searchPath)
518 Вызывает _generator->setColorManagementSystem(cms)
519 Вызывает _generator->registerTypeDefs(doc)
522 Объявляет — StringVec materialTags = udimSet;
523 Если (materialTags.empty())
525   Вызывает materialTags.push_back(EMPTY_STRING)
528 Объявляет — ElementPtr elem = doc->getDescendant(materialPath);
529 Если (!elem || !elem->isA<Node>())
531   Возвращает nullptr
533 Объявляет — NodePtr materialNode = elem->asA<Node>();
535 Объявляет — vector<NodePtr> shaderNodes = getShaderNodes(materialNode);
536 Объявляет — NodePtr shaderNode = shaderNodes.empty() ? nullptr : shaderNodes[0];
537 Если (!shaderNode)
539   Возвращает nullptr
542 Объявляет — StringResolverPtr resolver = StringResolver::create();
545 Перебор — for (const string& tag : materialTags)
548   Вызывает genContext.clearNodeImplementations()
550   Объявляет — ShaderPtr hwShader = createShader("Shader", genContext, shaderNode);
551   Если (!hwShader)
553     Переходит к следующей итерации — continue;
555   Вызывает Renderer::_imageHandler->setSearchPath(searchPath)
556   Вызывает resolver->setUdimString(tag)
557   Вызывает Renderer::_imageHandler->setFilenameResolver(resolver)
558   Вызывает bakeShaderInputs(materialNode, shaderNode, genContext, tag)
561   Вызывает optimizeBakedTextures(shaderNode)
565 Записывает в documentName значение shaderNode->getName()
566 Возвращает generateNewDocumentFromShader(shaderNode, udimSet)
```

<a id="sym-1838826"></a>

## TextureBaker::bakeAllMaterials

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 570 · function

```
void TextureBaker::bakeAllMaterials(DocumentPtr doc,const FileSearchPath & searchPath,const FilePath & outputFilename)
```

AST · строки 570–644

```
572 Если (_outputImagePath.isEmpty())
574   Записывает в _outputImagePath значение outputFilename.getParentPath()
575   Если (!_outputImagePath.exists())
577     Вызывает _outputImagePath.createDirectory()
581 Объявляет — std::vector<TypedElementPtr> renderableMaterials = findRenderableElements(doc);
584 Объявляет — ValuePtr udimSetValue = doc->getGeomPropValue(UDIM_SET_PROPERTY);
585 Объявляет — StringVec udimSet;
586 Если (udimSetValue && udimSetValue->isA<StringVec>())
588   Записывает в udimSet значение udimSetValue->asA<StringVec>()
592 Объявляет — BakedDocumentVec bakedDocuments;
593 Цикл — for (size_t i = 0; i < renderableMaterials.size(); i++)
595   Если (_outputStream && i > 0)
597     Операция — *_outputStream << std::endl
600   Объявляет — const TypedElementPtr& element = renderableMaterials[i];
601   Объявляет — string documentName;
602   Объявляет — DocumentPtr bakedMaterialDoc = bakeMaterialToDoc(doc, searchPath, element->getNamePath(), udimSet, documentName);
603   Если (_writeDocumentPerMaterial && bakedMaterialDoc)
605     Вызывает bakedDocuments.push_back(make_pair(documentName, bakedMaterialDoc))
609 Если (_writeDocumentPerMaterial)
612   Объявляет — size_t bakeCount = bakedDocuments.size();
613   Цикл — for (size_t i = 0; i < bakeCount; i++)
615     Если (bakedDocuments[i].second)
617       Объявляет — FilePath writeFilename = outputFilename;
620       Если (bakedDocuments.size() > 1)
622         Объявляет — const string extension = writeFilename.getExtension();
623         Вызывает writeFilename.removeExtension()
624         Объявляет — string filenameSeparator = writeFilename.isDirectory() ? EMPTY_STRING : "_";
625         Записывает в writeFilename значение FilePath(writeFilename.asString() + filenameSeparator + bakedDocuments[i].first + "." + extension)
628       Вызывает writeToXmlFile(bakedDocuments[i].second, writeFilename)
629       Если (_outputStream)
631         Операция — *_outputStream << "Wrote baked document: " << writeFilename.asString() << std::endl
636 Иначе
636   Если (_bakedTextureDoc)
638     Вызывает writeToXmlFile(_bakedTextureDoc, outputFilename)
639     Если (_outputStream)
641       Операция — *_outputStream << "Wrote baked document: " << outputFilename.asString() << std::endl
```

<a id="sym-1838827"></a>

## TextureBaker::setupUnitSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TextureBaker.inl, строка 647 · function

```
void TextureBaker::setupUnitSystem(DocumentPtr unitDefinitions)
```

AST · строки 647–667

```
649 Объявляет — UnitTypeDefPtr distanceTypeDef = unitDefinitions ? unitDefinitions->getUnitTypeDef("distance") : nullptr;
650 Объявляет — UnitTypeDefPtr angleTypeDef = unitDefinitions ? unitDefinitions->getUnitTypeDef("angle") : nullptr;
651 Если (!distanceTypeDef && !angleTypeDef)
653   Завершает вызов без значения
656 Объявляет — UnitSystemPtr unitSystem = UnitSystem::create(_generator->getTarget());
657 Если (!unitSystem)
659   Завершает вызов без значения
661 Вызывает _generator->setUnitSystem(unitSystem)
662 Объявляет — UnitConverterRegistryPtr registry = UnitConverterRegistry::create();
663 Вызывает registry->addUnitConverter(distanceTypeDef, LinearUnitConverter::create(distanceTypeDef))
664 Вызывает registry->addUnitConverter(angleTypeDef, LinearUnitConverter::create(angleTypeDef))
665 Вызывает _generator->getUnitSystem()->loadLibrary(unitDefinitions)
666 Вызывает _generator->getUnitSystem()->setUnitConverterRegistry(registry)
```

<a id="sym-1838828"></a>

## ScopedTimer::ScopedTimer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Timer.h, строка 25 · prototype

```
ScopedTimer::ScopedTimer(double * externalCounter=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838829"></a>

## ScopedTimer::~ScopedTimer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Timer.h, строка 26 · prototype

```
ScopedTimer::~ScopedTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838830"></a>

## ScopedTimer::elapsedTime

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Timer.h, строка 29 · prototype

```
double ScopedTimer::elapsedTime()
```

Комментарий исходника

```
Return the elapsed time in seconds since our start time.
```

<a id="sym-1838831"></a>

## ScopedTimer::startTimer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Timer.h, строка 32 · prototype

```
void ScopedTimer::startTimer()
```

Комментарий исходника

```
Activate the timer, and set our start time to the current moment.
```

<a id="sym-1838832"></a>

## ScopedTimer::endTimer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Timer.h, строка 35 · prototype

```
void ScopedTimer::endTimer()
```

Комментарий исходника

```
Deactivate the timer, and add the elapsed time to our external counter.
```

<a id="sym-1838833"></a>

## TinyObjLoader::TinyObjLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TinyObjLoader.h, строка 24 · function

```
TinyObjLoader::TinyObjLoader()
```

AST · строки 24–27

```
26 Записывает в _extensions значение { "obj", "OBJ" }
```

<a id="sym-1838834"></a>

## TinyObjLoader::~TinyObjLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TinyObjLoader.h, строка 28 · function

```
TinyObjLoader::~TinyObjLoader()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1838835"></a>

## TinyObjLoader::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TinyObjLoader.h, строка 31 · function

```
TinyObjLoaderPtr TinyObjLoader::create()
```

AST · строки 31–31

```
31 Возвращает std::make_shared<TinyObjLoader>()
```

<a id="sym-1838836"></a>

## TinyObjLoader::load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/TinyObjLoader.h, строка 34 · prototype

```
bool TinyObjLoader::load(const FilePath & filePath,MeshList & meshList,bool texcoordVerticalFlip=false)
```

Комментарий исходника

```
Load geometry from disk
```

<a id="sym-1838837"></a>

## Quaternion::Quaternion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 24 · prototype

```
Quaternion::Quaternion()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838838"></a>

## Quaternion::Quaternion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 25 · function

```
Quaternion::Quaternion(float x,float y,float z,float w)
```

AST · строки 25–29

```
25 Инициализирует — : VectorN(Uninit{})
28 Записывает в _arr значение { x, y, z, w }
```

<a id="sym-1838839"></a>

## Quaternion::operator *

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 31 · function

```
Quaternion Quaternion::operator *(const Quaternion & q) const
```

AST · строки 31–39

```
33 Возвращает { _arr[0] * q._arr[3] + _arr[3] * q._arr[0] + _arr[1] * q._arr[2] - _arr[2] * q._arr[1], _arr[1] * q._arr[3] + _arr[3] * q._arr[1] + _arr[2] * q._arr[0] - _arr[0] * q._arr[2], _arr[2] * q._arr[3] + _arr[3] * q._arr[2] + _arr[0] * q._arr[1] - _arr[1] * q._arr[0], _arr[3] * q._arr[3] - _arr[0] * q._arr[0] - _arr[1] * q._arr[1] - _arr[2] * q._arr[2] }
```

<a id="sym-1838840"></a>

## Quaternion::getNormalized

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 41 · function

```
Quaternion Quaternion::getNormalized() const
```

AST · строки 41–45

```
43 Объявляет — float l = 1.f / getMagnitude() * (_arr[3] < 0 ? -1.f : 1.f);
44 Возвращает { _arr[0] * l, _arr[1] * l, _arr[2] * l, _arr[3] * l }
```

<a id="sym-1838841"></a>

## Quaternion::createFromAxisAngle

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 47 · function

```
Quaternion Quaternion::createFromAxisAngle(const Vector3 & v,float a)
```

AST · строки 47–51

```
49 Объявляет — float s = std::sin(a * 0.5f);
50 Возвращает Quaternion(v[0] * s, v[1] * s, v[2] * s, std::cos(a * 0.5f))
```

<a id="sym-1838842"></a>

## Quaternion::toMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 53 · prototype

```
Matrix44 Quaternion::toMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1838843"></a>

## Vector3d::Vector3d

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 65 · prototype

```
Vector3d::Vector3d()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838844"></a>

## Vector3d::Vector3d

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 66 · function

```
Vector3d::Vector3d(double x,double y,double z)
```

AST · строки 66–69

```
66 Инициализирует — : VectorN(Uninit{})
68 Записывает в _arr значение { x, y, z }
```

<a id="sym-1838845"></a>

## Vector4d::Vector4d

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 78 · prototype

```
Vector4d::Vector4d()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838846"></a>

## Vector4d::Vector4d

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 79 · function

```
Vector4d::Vector4d(double x,double y,double z,double w)
```

AST · строки 79–82

```
79 Инициализирует — : VectorN(Uninit{})
81 Записывает в _arr значение { x, y, z, w }
```

<a id="sym-1838847"></a>

## Color3d::Color3d

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 91 · prototype

```
Color3d::Color3d()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1838848"></a>

## Color3d::Color3d

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 92 · function

```
Color3d::Color3d(double r,double g,double b)
```

AST · строки 92–95

```
92 Инициализирует — : VectorN(Uninit{})
94 Записывает в _arr значение { r, g, b }
```

<a id="sym-1838849"></a>

## Half::Half

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 104 · function

```
Half::Half(float value)
```

AST · строки 104–104

```
104 Инициализирует — : _data(toFloat16(value))
104 Пустое тело функции.
```

<a id="sym-1838850"></a>

## Half::operator float

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 105 · function

```
Half::operator float() const
```

Возвращает результат toFloat32 с аргументами _data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–105

```
105 Возвращает toFloat32(_data)
```

<a id="sym-1838851"></a>

## Half::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 107 · function

```
bool Half::operator ==(Half rhs) const
```

AST · строки 107–107

```
107 Возвращает float(*this) == float(rhs)
```

<a id="sym-1838852"></a>

## Half::operator !=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 108 · function

```
bool Half::operator !=(Half rhs) const
```

AST · строки 108–108

```
108 Возвращает float(*this) != float(rhs)
```

<a id="sym-1838853"></a>

## Half::operator <

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 109 · function

```
bool Half::operator <(Half rhs) const
```

AST · строки 109–109

```
109 Возвращает float(*this) < float(rhs)
```

<a id="sym-1838854"></a>

## Half::operator >

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 110 · function

```
bool Half::operator >(Half rhs) const
```

AST · строки 110–110

```
110 Возвращает float(*this) > float(rhs)
```

<a id="sym-1838855"></a>

## Half::operator <=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 111 · function

```
bool Half::operator <=(Half rhs) const
```

AST · строки 111–111

```
111 Возвращает float(*this) <= float(rhs)
```

<a id="sym-1838856"></a>

## Half::operator >=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 112 · function

```
bool Half::operator >=(Half rhs) const
```

AST · строки 112–112

```
112 Возвращает float(*this) >= float(rhs)
```

<a id="sym-1838857"></a>

## Half::operator +

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 114 · function

```
Half Half::operator +(Half rhs) const
```

AST · строки 114–114

```
114 Возвращает Half(float(*this) + float(rhs))
```

<a id="sym-1838858"></a>

## Half::operator -

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 115 · function

```
Half Half::operator -(Half rhs) const
```

AST · строки 115–115

```
115 Возвращает Half(float(*this) - float(rhs))
```

<a id="sym-1838859"></a>

## Half::operator *

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 116 · function

```
Half Half::operator *(Half rhs) const
```

AST · строки 116–116

```
116 Возвращает Half(float(*this) * float(rhs))
```

<a id="sym-1838860"></a>

## Half::operator /

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 117 · function

```
Half Half::operator /(Half rhs) const
```

AST · строки 117–117

```
117 Возвращает Half(float(*this) / float(rhs))
```

<a id="sym-1838861"></a>

## Half::operator +=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 119 · function

```
Half & Half::operator +=(Half rhs)
```

Границы Ctags · строки 119–119

```
119 Возвращает operator=(*this + rhs)
```

<a id="sym-1838862"></a>

## Half::operator -=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 120 · function

```
Half & Half::operator -=(Half rhs)
```

Границы Ctags · строки 120–120

```
120 Возвращает operator=(*this - rhs)
```

<a id="sym-1838863"></a>

## Half::operator *=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 121 · function

```
Half & Half::operator *=(Half rhs)
```

Границы Ctags · строки 121–121

```
121 Возвращает operator=(*this * rhs)
```

<a id="sym-1838864"></a>

## Half::operator /=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 122 · function

```
Half & Half::operator /=(Half rhs)
```

Границы Ctags · строки 122–122

```
122 Возвращает operator=(*this / rhs)
```

<a id="sym-1838865"></a>

## Half::operator -

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 124 · function

```
Half Half::operator -() const
```

AST · строки 124–124

```
124 Возвращает Half(-float(*this))
```

<a id="sym-1838866"></a>

## Half::toFloat16

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 159 · function

```
uint16_t Half::toFloat16(float value)
```

AST · строки 159–175

```
161 Объявляет — Bits v, s;
162 Записывает в v.f значение value
163 Объявляет — uint32_t sign = (uint32_t) (v.si & signN);
164 Обновляет v.si операцией ^= с sign
165 Обновляет sign операцией >>= с shiftSign
166 Записывает в s.si значение mulN
167 Объявляет — int32_t subN = (int32_t) std::min(s.f * v.f, (float) maxF);
168 Обновляет v.si операцией ^= с (subN ^ v.si) & -(minN > v.si)
169 Обновляет v.si операцией ^= с (infN ^ v.si) & -((infN > v.si) & (v.si > maxN))
170 Обновляет v.si операцией ^= с (nanN ^ v.si) & -((nanN > v.si) & (v.si > infN))
171 Обновляет v.ui операцией >>= с shift
172 Обновляет v.si операцией ^= с ((v.si - maxD) ^ v.si) & -(v.si > maxC)
173 Обновляет v.si операцией ^= с ((v.si - minD) ^ v.si) & -(v.si > subC)
174 Возвращает (uint16_t) (v.ui | sign)
```

<a id="sym-1838867"></a>

## Half::toFloat32

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Types.h, строка 177 · function

```
float Half::toFloat32(uint16_t value)
```

AST · строки 177–194

```
179 Объявляет — Bits v;
180 Записывает в v.ui значение value
181 Объявляет — int32_t sign = v.si & signC;
182 Обновляет v.si операцией ^= с sign
183 Обновляет sign операцией <<= с shiftSign
184 Обновляет v.si операцией ^= с ((v.si + minD) ^ v.si) & -(v.si > subC)
185 Обновляет v.si операцией ^= с ((v.si + maxD) ^ v.si) & -(v.si > maxC)
186 Объявляет — Bits s;
187 Записывает в s.si значение mulC
188 Обновляет s.f операцией *= с float(v.si)
189 Объявляет — int32_t mask = (norC > v.si) ? -1 : 1;
190 Обновляет v.si операцией <<= с shift
191 Обновляет v.si операцией ^= с (s.si ^ v.si) & mask
192 Обновляет v.si операцией |= с sign
193 Возвращает v.f
```

<a id="sym-1838868"></a>

## createShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 29 · prototype

```
MX_RENDER_API ShaderPtr createShader(const string & shaderName,GenContext & context,ElementPtr elem)
```

Комментарий исходника

```
Create a shader for a given element.
```

<a id="sym-1838869"></a>

## createConstantShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 33 · prototype

```
MX_RENDER_API ShaderPtr createConstantShader(GenContext & context,DocumentPtr stdLib,const string & shaderName,const Color3 & color)
```

Комментарий исходника

```
Create a shader with a constant color output, using the given standard libraries
for code generation.
```

<a id="sym-1838870"></a>

## createDepthShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 40 · prototype

```
MX_RENDER_API ShaderPtr createDepthShader(GenContext & context,DocumentPtr stdLib,const string & shaderName)
```

Комментарий исходника

```
Create a shader with depth value output, using the given standard libraries
for code generation.
```

<a id="sym-1838871"></a>

## createAlbedoTableShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 46 · prototype

```
MX_RENDER_API ShaderPtr createAlbedoTableShader(GenContext & context,DocumentPtr stdLib,const string & shaderName)
```

Комментарий исходника

```
Create a shader that generates a look-up table for directional albedo, using
the given standard libraries for code generation.
```

<a id="sym-1838872"></a>

## createEnvPrefilterShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 51 · prototype

```
MX_RENDER_API ShaderPtr createEnvPrefilterShader(GenContext & context,DocumentPtr stdLib,const string & shaderName)
```

Комментарий исходника

```
Create a shader that generates a prefiltered environment map.
```

<a id="sym-1838873"></a>

## createBlurShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 56 · prototype

```
MX_RENDER_API ShaderPtr createBlurShader(GenContext & context,DocumentPtr stdLib,const string & shaderName,const string & filterType,float filterSize)
```

Комментарий исходника

```
Create a blur shader, using the given standard libraries for code generation.
```

<a id="sym-1838874"></a>

## getUIProperties

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 102 · prototype

```
MX_RENDER_API unsigned int getUIProperties(InputPtr input,const string & target,UIProperties & uiProperties)
```

Комментарий исходника

```
Get the UI properties for a given input element and target.
Returns the number of properties found.
```

<a id="sym-1838875"></a>

## createUIPropertyGroups

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Util.h, строка 117 · prototype

```
MX_RENDER_API void createUIPropertyGroups(DocumentPtr doc,const VariableBlock & block,UIPropertyGroup & groups,UIPropertyGroup & unnamedGroups,const string & pathSeparator)
```

Комментарий исходника

```
Utility to group UI properties items based on Element group name from a VariableBlock.
Returns a list of named and unnamed groups.
```

<a id="sym-1838876"></a>

## gladLoadGL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/External/Glad/glad.h, строка 85 · prototype

```
GLAPI int gladLoadGL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838877"></a>

## gladLoadGLLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/External/Glad/glad.h, строка 87 · prototype

```
GLAPI int gladLoadGLLoader(GLADloadproc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838878"></a>

## NSOpenGLChoosePixelFormatWrapper

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 17 · prototype

```
void * NSOpenGLChoosePixelFormatWrapper(bool allRenders,int bufferType,int colorSize,int depthFormat,int stencilFormat,int auxBuffers,int accumSize,bool minimumPolicy,bool accelerated,bool mp_safe,bool stereo,bool supportMultiSample)
```

Комментарий исходника

```
OpenGL specific routines
```

<a id="sym-1838879"></a>

## NSOpenGLReleasePixelFormat

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 20 · prototype

```
void NSOpenGLReleasePixelFormat(void * pPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838880"></a>

## NSOpenGLReleaseContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 21 · prototype

```
void NSOpenGLReleaseContext(void * pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838881"></a>

## NSOpenGLCreateContextWrapper

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 22 · prototype

```
void * NSOpenGLCreateContextWrapper(void * pPixelFormat,void * pDummyContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838882"></a>

## NSOpenGLSetDrawable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 23 · prototype

```
void NSOpenGLSetDrawable(void * pContext,void * pView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838883"></a>

## NSOpenGLMakeCurrent

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 24 · prototype

```
void NSOpenGLMakeCurrent(void * pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838884"></a>

## NSOpenGLGetCurrentContextWrapper

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 25 · prototype

```
void * NSOpenGLGetCurrentContextWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838885"></a>

## NSOpenGLSwapBuffers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 26 · prototype

```
void NSOpenGLSwapBuffers(void * pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838886"></a>

## NSOpenGLClearCurrentContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 27 · prototype

```
void NSOpenGLClearCurrentContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838887"></a>

## NSOpenGLDestroyContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 28 · prototype

```
void NSOpenGLDestroyContext(void ** pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838888"></a>

## NSOpenGLDestroyCurrentContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 29 · prototype

```
void NSOpenGLDestroyCurrentContext(void ** pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838889"></a>

## NSOpenGLClearDrawable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 30 · prototype

```
void NSOpenGLClearDrawable(void * pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838890"></a>

## NSOpenGLDescribePixelFormat

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 31 · prototype

```
void NSOpenGLDescribePixelFormat(void * pPixelFormat,int attrib,int * vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838891"></a>

## NSOpenGLGetInteger

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 32 · prototype

```
void NSOpenGLGetInteger(void * pContext,int param,int * vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838892"></a>

## NSOpenGLUpdate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 33 · prototype

```
void NSOpenGLUpdate(void * pContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838893"></a>

## NSOpenGLGetWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 34 · prototype

```
void * NSOpenGLGetWindow(void * pView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838894"></a>

## NSOpenGLInitializeGLLibrary

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLCocoaWrappers.h, строка 35 · prototype

```
void NSOpenGLInitializeGLLibrary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838895"></a>

## GLContext::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLContext.h, строка 45 · function

```
GLContextPtr GLContext::create(SimpleWindowPtr window,HardwareContextHandle context={})
```

AST · строки 45–48

```
47 Возвращает GLContextPtr(new GLContext(window, context))
```

<a id="sym-1838896"></a>

## GLContext::~GLContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLContext.h, строка 51 · prototype

```
GLContext::~GLContext()
```

Комментарий исходника

```
Default destructor
```

<a id="sym-1838897"></a>

## GLContext::contextHandle

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLContext.h, строка 54 · function

```
HardwareContextHandle GLContext::contextHandle() const
```

AST · строки 54–57

```
56 Возвращает _contextHandle
```

<a id="sym-1838898"></a>

## GLContext::isValid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLContext.h, строка 60 · function

```
bool GLContext::isValid() const
```

AST · строки 60–63

```
62 Возвращает _isValid
```

<a id="sym-1838899"></a>

## GLContext::makeCurrent

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLContext.h, строка 66 · prototype

```
int GLContext::makeCurrent()
```

Комментарий исходника

```
Make the context "current" before execution of OpenGL operations
```

<a id="sym-1838900"></a>

## GLContext::GLContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLContext.h, строка 70 · prototype

```
GLContext::GLContext(SimpleWindowPtr window,HardwareContextHandle context=0)
```

Комментарий исходника

```
Create the base context. A OpenGL context to share with can be passed in.
```

<a id="sym-1838901"></a>

## GLFramebuffer::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 29 · prototype

```
GLFramebufferPtr GLFramebuffer::create(unsigned int width,unsigned int height,unsigned int channelCount,Image::BaseType baseType)
```

Комментарий исходника

```
Create a new framebuffer
```

<a id="sym-1838902"></a>

## GLFramebuffer::~GLFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 32 · prototype

```
GLFramebuffer::~GLFramebuffer()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1838903"></a>

## GLFramebuffer::getWidth

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 35 · function

```
unsigned int GLFramebuffer::getWidth() const
```

AST · строки 35–38

```
37 Возвращает _width
```

<a id="sym-1838904"></a>

## GLFramebuffer::getHeight

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 41 · function

```
unsigned int GLFramebuffer::getHeight() const
```

AST · строки 41–44

```
43 Возвращает _height
```

<a id="sym-1838905"></a>

## GLFramebuffer::setEncodeSrgb

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 48 · function

```
void GLFramebuffer::setEncodeSrgb(bool encode)
```

Выполняет присваивание _encodeSrgb из encode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в _encodeSrgb значение encode
```

<a id="sym-1838906"></a>

## GLFramebuffer::getEncodeSrgb

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 54 · function

```
bool GLFramebuffer::getEncodeSrgb()
```

AST · строки 54–57

```
56 Возвращает _encodeSrgb
```

<a id="sym-1838907"></a>

## GLFramebuffer::bind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 60 · prototype

```
void GLFramebuffer::bind()
```

Комментарий исходника

```
Bind the framebuffer for rendering.
```

<a id="sym-1838908"></a>

## GLFramebuffer::unbind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 63 · prototype

```
void GLFramebuffer::unbind()
```

Комментарий исходника

```
Unbind the frame buffer after rendering.
```

<a id="sym-1838909"></a>

## GLFramebuffer::getColorTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 66 · function

```
unsigned int GLFramebuffer::getColorTexture() const
```

AST · строки 66–69

```
68 Возвращает _colorTexture
```

<a id="sym-1838910"></a>

## GLFramebuffer::getDepthTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 72 · function

```
unsigned int GLFramebuffer::getDepthTexture() const
```

AST · строки 72–75

```
74 Возвращает _depthTexture
```

<a id="sym-1838911"></a>

## GLFramebuffer::getColorImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 80 · prototype

```
ImagePtr GLFramebuffer::getColorImage(ImagePtr image=nullptr)
```

Комментарий исходника

```
Return the color data of this framebuffer as an image.
If an input image is provided, it will be used to store the color data;
otherwise a new image of the required format will be created.
```

<a id="sym-1838912"></a>

## GLFramebuffer::blit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 83 · prototype

```
void GLFramebuffer::blit()
```

Комментарий исходника

```
Blit our color texture to the back buffer.
```

<a id="sym-1838913"></a>

## GLFramebuffer::GLFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLFramebuffer.h, строка 86 · prototype

```
GLFramebuffer::GLFramebuffer(unsigned int width,unsigned int height,unsigned int channelCount,Image::BaseType baseType)
```

Вхождение вызова · строки 86–86

```
86 В теле другой функции вызывается GLFramebuffer(unsigned int width, unsigned int height, unsigned int channelCount, Image::BaseType baseType). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1838914"></a>

## GLTextureHandler::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 26 · function

```
ImageHandlerPtr GLTextureHandler::create(ImageLoaderPtr imageLoader)
```

AST · строки 26–29

```
28 Возвращает ImageHandlerPtr(new GLTextureHandler(imageLoader))
```

<a id="sym-1838915"></a>

## GLTextureHandler::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 34 · prototype

```
bool GLTextureHandler::bindImage(ImagePtr image,const ImageSamplingProperties & samplingProperties)
```

Комментарий исходника

```
Bind an image. This method will bind the texture to an active texture
unit as defined by the corresponding image description. The method
will fail if there are not enough available image units to bind to.
```

<a id="sym-1838916"></a>

## GLTextureHandler::unbindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 37 · prototype

```
bool GLTextureHandler::unbindImage(ImagePtr image)
```

Комментарий исходника

```
Unbind an image.
```

<a id="sym-1838917"></a>

## GLTextureHandler::createRenderResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 40 · prototype

```
bool GLTextureHandler::createRenderResources(ImagePtr image,bool generateMipMaps,bool useAsRenderTarget=false)
```

Комментарий исходника

```
Create rendering resources for the given image.
```

<a id="sym-1838918"></a>

## GLTextureHandler::releaseRenderResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 44 · prototype

```
void GLTextureHandler::releaseRenderResources(ImagePtr image=nullptr)
```

Комментарий исходника

```
Release rendering resources for the given image, or for all cached images
if no image pointer is specified.
```

<a id="sym-1838919"></a>

## GLTextureHandler::getBoundTextureLocation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 47 · prototype

```
int GLTextureHandler::getBoundTextureLocation(unsigned int resourceId)
```

Комментарий исходника

```
Return the bound texture location for a given resource
```

<a id="sym-1838920"></a>

## GLTextureHandler::mapAddressModeToGL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 50 · prototype

```
int GLTextureHandler::mapAddressModeToGL(ImageSamplingProperties::AddressMode addressModeEnum)
```

Комментарий исходника

```
Utility to map an address mode enumeration to an OpenGL address mode
```

<a id="sym-1838921"></a>

## GLTextureHandler::mapFilterTypeToGL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 53 · prototype

```
int GLTextureHandler::mapFilterTypeToGL(ImageSamplingProperties::FilterType filterTypeEnum,bool enableMipmaps=false)
```

Комментарий исходника

```
Utility to map a filter type enumeration to an OpenGL filter type
```

<a id="sym-1838922"></a>

## GLTextureHandler::mapTextureFormatToGL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 56 · prototype

```
void GLTextureHandler::mapTextureFormatToGL(Image::BaseType baseType,unsigned int channelCount,bool srgb,int & glType,int & glFormat,int & glInternalFormat)
```

Комментарий исходника

```
Utility to map generic texture properties to OpenGL texture formats.
```

<a id="sym-1838923"></a>

## GLTextureHandler::GLTextureHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 61 · prototype

```
GLTextureHandler::GLTextureHandler(ImageLoaderPtr imageLoader)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1838924"></a>

## GLTextureHandler::getNextAvailableTextureLocation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLTextureHandler.h, строка 64 · prototype

```
int GLTextureHandler::getNextAvailableTextureLocation()
```

Комментарий исходника

```
Return the first free texture location that can be bound to.
```

<a id="sym-1838925"></a>

## checkGlErrors

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GLUtil.h, строка 18 · prototype

```
MATERIALX_NAMESPACE_BEGIN MX_RENDERGLSL_API void checkGlErrors(const string & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1838926"></a>

## GlslMaterial::GlslMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 27 · function

```
GlslMaterial::GlslMaterial()
```

AST · строки 27–30

```
27 Инициализирует — : ShaderMaterial()
29 Пустое тело функции.
```

<a id="sym-1838927"></a>

## GlslMaterial::~GlslMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 31 · function

```
GlslMaterial::~GlslMaterial()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1838928"></a>

## GlslMaterial::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 33 · function

```
GlslMaterialPtr GlslMaterial::create()
```

AST · строки 33–36

```
35 Возвращает std::make_shared<GlslMaterial>()
```

<a id="sym-1838929"></a>

## GlslMaterial::loadSource

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 39 · prototype

```
bool GlslMaterial::loadSource(const FilePath & vertexShaderFile,const FilePath & pixelShaderFile,bool hasTransparency)
```

Комментарий исходника

```
Load shader source from file.
```

<a id="sym-1838930"></a>

## GlslMaterial::generateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 45 · prototype

```
bool GlslMaterial::generateShader(GenContext & context)
```

Комментарий исходника

```
Generate a shader from our currently stored element and
the given generator context.
```

<a id="sym-1838931"></a>

## GlslMaterial::generateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 48 · prototype

```
bool GlslMaterial::generateShader(ShaderPtr hwShader)
```

Комментарий исходника

```
Generate a shader from the given hardware shader.
```

<a id="sym-1838932"></a>

## GlslMaterial::copyShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 51 · function

```
void GlslMaterial::copyShader(MaterialPtr material)
```

AST · строки 51–55

```
53 Записывает в _hwShader значение std::static_pointer_cast<GlslMaterial>(material)->_hwShader
54 Записывает в _glProgram значение std::static_pointer_cast<GlslMaterial>(material)->_glProgram
```

<a id="sym-1838933"></a>

## GlslMaterial::getProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 58 · function

```
GlslProgramPtr GlslMaterial::getProgram() const
```

AST · строки 58–61

```
60 Возвращает _glProgram
```

<a id="sym-1838934"></a>

## GlslMaterial::bindShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 64 · prototype

```
bool GlslMaterial::bindShader() const
```

Комментарий исходника

```
Bind shader
```

<a id="sym-1838935"></a>

## GlslMaterial::bindViewInformation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 67 · prototype

```
void GlslMaterial::bindViewInformation(CameraPtr camera)
```

Комментарий исходника

```
Bind viewing information for this material.
```

<a id="sym-1838936"></a>

## GlslMaterial::bindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 70 · prototype

```
void GlslMaterial::bindImages(ImageHandlerPtr imageHandler,const FileSearchPath & searchPath,bool enableMipmaps=true)
```

Комментарий исходника

```
Bind all images for this material.
```

<a id="sym-1838937"></a>

## GlslMaterial::unbindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 75 · prototype

```
void GlslMaterial::unbindImages(ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Unbbind all images for this material.
```

<a id="sym-1838938"></a>

## GlslMaterial::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 78 · prototype

```
ImagePtr GlslMaterial::bindImage(const FilePath & filePath,const std::string & uniformName,ImageHandlerPtr imageHandler,const ImageSamplingProperties & samplingProperties)
```

Комментарий исходника

```
Bind a single image.
```

<a id="sym-1838939"></a>

## GlslMaterial::bindLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 84 · prototype

```
void GlslMaterial::bindLighting(LightHandlerPtr lightHandler,ImageHandlerPtr imageHandler,const ShadowState & shadowState)
```

Комментарий исходника

```
Bind lights to shader.
```

<a id="sym-1838940"></a>

## GlslMaterial::bindMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 89 · prototype

```
void GlslMaterial::bindMesh(MeshPtr mesh)
```

Комментарий исходника

```
Bind the given mesh to this material.
```

<a id="sym-1838941"></a>

## GlslMaterial::bindPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 92 · prototype

```
bool GlslMaterial::bindPartition(MeshPartitionPtr part) const
```

Комментарий исходника

```
Bind a mesh partition to this material.
```

<a id="sym-1838942"></a>

## GlslMaterial::drawPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 95 · prototype

```
void GlslMaterial::drawPartition(MeshPartitionPtr part) const
```

Комментарий исходника

```
Draw the given mesh partition.
```

<a id="sym-1838943"></a>

## GlslMaterial::unbindGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 98 · prototype

```
void GlslMaterial::unbindGeometry()
```

Комментарий исходника

```
Unbind all geometry from this material.
```

<a id="sym-1838944"></a>

## GlslMaterial::getPublicUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 101 · prototype

```
VariableBlock * GlslMaterial::getPublicUniforms() const
```

Комментарий исходника

```
Return the block of public uniforms for this material.
```

<a id="sym-1838945"></a>

## GlslMaterial::findUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 104 · prototype

```
ShaderPort * GlslMaterial::findUniform(const std::string & path) const
```

Комментарий исходника

```
Find a public uniform from its MaterialX path.
```

<a id="sym-1838946"></a>

## GlslMaterial::modifyUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 107 · prototype

```
void GlslMaterial::modifyUniform(const std::string & path,ConstValuePtr value,std::string valueString=EMPTY_STRING)
```

Комментарий исходника

```
Modify the value of the uniform with the given path.
```

<a id="sym-1838947"></a>

## GlslMaterial::clearShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslMaterial.h, строка 112 · prototype

```
void GlslMaterial::clearShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838948"></a>

## GlslProgram::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 35 · function

```
GlslProgramPtr GlslProgram::create()
```

AST · строки 35–38

```
37 Возвращает GlslProgramPtr(new GlslProgram())
```

<a id="sym-1838949"></a>

## GlslProgram::~GlslProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 41 · prototype

```
GlslProgram::~GlslProgram()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1838950"></a>

## GlslProgram::setStages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 48 · prototype

```
void GlslProgram::setStages(ShaderPtr shader)
```

Комментарий исходника

```
Set up code stages to validate based on an input hardware shader.
@param shader Hardware shader to use
```

<a id="sym-1838951"></a>

## GlslProgram::addStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 54 · prototype

```
void GlslProgram::addStage(const string & stage,const string & sourceCode)
```

Комментарий исходника

```
Set the code stages based on a list of stage strings.
Refer to the ordering of stages as defined by a HwShader.
@param stage Name of the shader stage.
@param sourceCode Source code of the shader stage.
```

<a id="sym-1838952"></a>

## GlslProgram::getStageSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 58 · prototype

```
const string & GlslProgram::getStageSourceCode(const string & stage) const
```

Комментарий исходника

```
Get source code string for a given stage.
@return Shader stage string. String is empty if not found.
```

<a id="sym-1838953"></a>

## GlslProgram::getShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 61 · function

```
ShaderPtr GlslProgram::getShader() const
```

AST · строки 61–64

```
63 Возвращает _shader
```

<a id="sym-1838954"></a>

## GlslProgram::build

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 75 · prototype

```
void GlslProgram::build()
```

Комментарий исходника

```
Build shader program data from the source code set for
each shader stage.

An exception is thrown if the program cannot be built.
The exception will contain a list of compilation errors.
```

<a id="sym-1838955"></a>

## GlslProgram::hasBuiltData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 78 · prototype

```
bool GlslProgram::hasBuiltData()
```

Комментарий исходника

```
Return true if built shader program data is present.
```

<a id="sym-1838956"></a>

## GlslProgram::clearBuiltData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 81 · prototype

```
void GlslProgram::clearBuiltData()
```

Комментарий исходника

```
Clear built shader program data, if any.
```

<a id="sym-1838957"></a>

## GlslProgram::Input::Input

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 116 · function

```
GlslProgram::Input::Input(int inputLocation,int inputType,int inputSize,const string & inputPath)
```

AST · строки 116–122

```
116 Инициализирует — : location(inputLocation), gltype(inputType), size(inputSize), isConstant(false), path(inputPath)
122 Пустое тело функции.
```

<a id="sym-1838958"></a>

## GlslProgram::getUniformsList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 133 · prototype

```
const InputMap & GlslProgram::getUniformsList()
```

Комментарий исходника

```
Get list of program input uniforms.
The program must have been created successfully first.
An exception is thrown if the parsing of the program for uniforms cannot be performed.
@return Program uniforms list.
```

<a id="sym-1838959"></a>

## GlslProgram::getAttributesList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 139 · prototype

```
const InputMap & GlslProgram::getAttributesList()
```

Комментарий исходника

```
Get list of program input attributes.
The program must have been created successfully first.
An exception is thrown if the parsing of the program for attribute cannot be performed.
@return Program attributes list.
```

<a id="sym-1838960"></a>

## GlslProgram::findInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 146 · prototype

```
void GlslProgram::findInputs(const string & variable,const InputMap & variableList,InputMap & foundList,bool exactMatch)
```

Комментарий исходника

```
Find the locations in the program which starts with a given variable name
@param variable Variable to search for
@param variableList List of program inputs to search
@param foundList Returned list of found program inputs. Empty if none found.
@param exactMatch Search for exact variable name match.
```

<a id="sym-1838961"></a>

## GlslProgram::bind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 157 · prototype

```
bool GlslProgram::bind()
```

Комментарий исходника

```
Bind the program.
@return False if failed
```

<a id="sym-1838962"></a>

## GlslProgram::hasActiveAttributes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 160 · prototype

```
bool GlslProgram::hasActiveAttributes() const
```

Комментарий исходника

```
Return true if the program has active attributes.
```

<a id="sym-1838963"></a>

## GlslProgram::hasUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 163 · prototype

```
bool GlslProgram::hasUniform(const string & name)
```

Комментарий исходника

```
Return true if a uniform with the given name is present.
```

<a id="sym-1838964"></a>

## GlslProgram::bindUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 166 · prototype

```
void GlslProgram::bindUniform(const string & name,ConstValuePtr value,bool errorIfMissing=true)
```

Комментарий исходника

```
Bind a value to the uniform with the given name.
```

<a id="sym-1838965"></a>

## GlslProgram::bindAttribute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 173 · prototype

```
void GlslProgram::bindAttribute(const GlslProgram::InputMap & inputs,MeshPtr mesh)
```

Комментарий исходника

```
Bind attribute buffers to attribute inputs.
A hardware buffer of the given attribute type is created and bound to the program locations
for the input attribute.
@param inputs Attribute inputs to bind to
@param mesh Mesh containing streams to bind
```

<a id="sym-1838966"></a>

## GlslProgram::bindPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 176 · prototype

```
void GlslProgram::bindPartition(MeshPartitionPtr partition)
```

Комментарий исходника

```
Bind input geometry partition (indexing)
```

<a id="sym-1838967"></a>

## GlslProgram::bindMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 179 · prototype

```
void GlslProgram::bindMesh(MeshPtr mesh)
```

Комментарий исходника

```
Bind input geometry streams
```

<a id="sym-1838968"></a>

## GlslProgram::unbindGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 182 · prototype

```
void GlslProgram::unbindGeometry()
```

Комментарий исходника

```
Unbind any bound geometry
```

<a id="sym-1838969"></a>

## GlslProgram::bindTextures

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 185 · prototype

```
void GlslProgram::bindTextures(ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Bind any input textures
```

<a id="sym-1838970"></a>

## GlslProgram::bindLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 188 · prototype

```
void GlslProgram::bindLighting(LightHandlerPtr lightHandler,ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Bind lighting
```

<a id="sym-1838971"></a>

## GlslProgram::bindViewInformation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 191 · prototype

```
void GlslProgram::bindViewInformation(CameraPtr camera)
```

Комментарий исходника

```
Bind view information
```

<a id="sym-1838972"></a>

## GlslProgram::bindTimeAndFrame

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 194 · prototype

```
void GlslProgram::bindTimeAndFrame(float time=0.0f,float frame=1.0f)
```

Комментарий исходника

```
Bind time and frame
```

<a id="sym-1838973"></a>

## GlslProgram::unbind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 197 · prototype

```
void GlslProgram::unbind() const
```

Комментарий исходника

```
Unbind the program.  Equivalent to binding no program
```

<a id="sym-1838974"></a>

## GlslProgram::printUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 204 · prototype

```
void GlslProgram::printUniforms(std::ostream & outputStream)
```

Комментарий исходника

```
Print all uniforms to the given stream.
```

<a id="sym-1838975"></a>

## GlslProgram::printAttributes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 207 · prototype

```
void GlslProgram::printAttributes(std::ostream & outputStream)
```

Комментарий исходника

```
Print all attributes to the given stream.
```

<a id="sym-1838976"></a>

## GlslProgram::GlslProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 216 · prototype

```
GlslProgram::GlslProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-1838977"></a>

## GlslProgram::updateUniformsList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 219 · prototype

```
const InputMap & GlslProgram::updateUniformsList()
```

Комментарий исходника

```
Update a list of program input uniforms
```

<a id="sym-1838978"></a>

## GlslProgram::updateAttributesList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 222 · prototype

```
const InputMap & GlslProgram::updateAttributesList()
```

Комментарий исходника

```
Update a list of program input attributes
```

<a id="sym-1838979"></a>

## GlslProgram::findUniformValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 226 · prototype

```
ConstValuePtr GlslProgram::findUniformValue(const string & uniformName,const InputMap & uniformList)
```

Комментарий исходника

```
Utility to find a uniform value in an uniform list.
If uniform cannot be found a null pointer will be return.
```

<a id="sym-1838980"></a>

## GlslProgram::bindTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 229 · prototype

```
ImagePtr GlslProgram::bindTexture(unsigned int uniformType,int uniformLocation,const FilePath & filePath,ImageHandlerPtr imageHandler,const ImageSamplingProperties & imageProperties)
```

Комментарий исходника

```
Bind an individual texture to a program uniform location
```

<a id="sym-1838981"></a>

## GlslProgram::mapTypeToOpenGLType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 233 · prototype

```
int GlslProgram::mapTypeToOpenGLType(TypeDesc type)
```

Комментарий исходника

```
Utility to map a MaterialX type to an OpenGL type
```

<a id="sym-1838982"></a>

## GlslProgram::bindUniformLocation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslProgram.h, строка 236 · prototype

```
void GlslProgram::bindUniformLocation(int location,ConstValuePtr value)
```

Комментарий исходника

```
Bind a value to the uniform at the given location.
```

<a id="sym-1838983"></a>

## GlslRenderer::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 46 · prototype

```
GlslRendererPtr GlslRenderer::create(unsigned int width=512,unsigned int height=512,Image::BaseType baseType=Image::BaseType::UINT8)
```

Комментарий исходника

```
Create a GLSL renderer instance
```

<a id="sym-1838984"></a>

## GlslRenderer::createImageHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 49 · function

```
ImageHandlerPtr GlslRenderer::createImageHandler(ImageLoaderPtr imageLoader)
```

Возвращает результат GLTextureHandler::create с аргументами imageLoader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GLTextureHandler::create(imageLoader)
```

<a id="sym-1838985"></a>

## GlslRenderer::~GlslRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 55 · function

```
GlslRenderer::~GlslRenderer()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1838986"></a>

## GlslRenderer::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 65 · prototype

```
void GlslRenderer::initialize(RenderContextHandle renderContextHandle=nullptr)
```

Комментарий исходника

```
Internal initialization of stages and OpenGL constructs
required for program validation and rendering.
An exception is thrown on failure.
The exception will contain a list of initialization errors.
@param renderContextHandle allows initializing the GlslRenderer with a Shared OpenGL Context
```

<a id="sym-1838987"></a>

## GlslRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 73 · prototype

```
void GlslRenderer::createProgram(ShaderPtr shader)
```

Комментарий исходника

```
Create GLSL program based on an input shader
@param shader Input HwShader
```

<a id="sym-1838988"></a>

## GlslRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 77 · prototype

```
void GlslRenderer::createProgram(const StageMap & stages)
```

Комментарий исходника

```
Create GLSL program based on shader stage source code.
@param stages Map of name and source code for the shader stages.
```

<a id="sym-1838989"></a>

## GlslRenderer::validateInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 80 · prototype

```
void GlslRenderer::validateInputs()
```

Комментарий исходника

```
Validate inputs for the program
```

<a id="sym-1838990"></a>

## GlslRenderer::updateUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 83 · prototype

```
void GlslRenderer::updateUniform(const string & name,ConstValuePtr value)
```

Комментарий исходника

```
Update the program with value of the uniform.
```

<a id="sym-1838991"></a>

## GlslRenderer::setSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 86 · prototype

```
void GlslRenderer::setSize(unsigned int width,unsigned int height)
```

Комментарий исходника

```
Set the size of the rendered image
```

<a id="sym-1838992"></a>

## GlslRenderer::render

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 89 · prototype

```
void GlslRenderer::render()
```

Комментарий исходника

```
Render the current program to an offscreen buffer.
```

<a id="sym-1838993"></a>

## GlslRenderer::renderTextureSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 92 · prototype

```
void GlslRenderer::renderTextureSpace(const Vector2 & uvMin,const Vector2 & uvMax)
```

Комментарий исходника

```
Render the current program in texture space to an off-screen buffer.
```

<a id="sym-1838994"></a>

## GlslRenderer::captureImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 99 · prototype

```
ImagePtr GlslRenderer::captureImage(ImagePtr image=nullptr)
```

Комментарий исходника

```
Capture the current contents of the off-screen hardware buffer as an image.
```

<a id="sym-1838995"></a>

## GlslRenderer::getFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 102 · function

```
GLFramebufferPtr GlslRenderer::getFramebuffer() const
```

AST · строки 102–105

```
104 Возвращает _framebuffer
```

<a id="sym-1838996"></a>

## GlslRenderer::getProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 108 · function

```
GlslProgramPtr GlslRenderer::getProgram()
```

AST · строки 108–111

```
110 Возвращает _program
```

<a id="sym-1838997"></a>

## GlslRenderer::drawScreenSpaceQuad

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 114 · prototype

```
void GlslRenderer::drawScreenSpaceQuad(const Vector2 & uvMin=Vector2 (0.0f),const Vector2 & uvMax=Vector2 (1.0f))
```

Комментарий исходника

```
Submit geometry for a screen-space quad.
```

<a id="sym-1838998"></a>

## GlslRenderer::setScreenColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 117 · function

```
void GlslRenderer::setScreenColor(const Color3 & screenColor)
```

Выполняет присваивание _screenColor из screenColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в _screenColor значение screenColor
```

<a id="sym-1838999"></a>

## GlslRenderer::getScreenColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 123 · function

```
Color3 GlslRenderer::getScreenColor() const
```

AST · строки 123–126

```
125 Возвращает _screenColor
```

<a id="sym-1839000"></a>

## GlslRenderer::GlslRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/GlslRenderer.h, строка 131 · prototype

```
GlslRenderer::GlslRenderer(unsigned int width,unsigned int height,Image::BaseType baseType)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается GlslRenderer(unsigned int width, unsigned int height, Image::BaseType baseType). Эта запись индексатора указывает на место использования имени.
```

