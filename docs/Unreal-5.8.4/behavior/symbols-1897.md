# Записи 1896001–1897000

[По модулям](README.md) · [Предыдущий том](symbols-1896.md) · [Следующий том](symbols-1898.md)

<a id="sym-1896001"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 234 · prototype

```
void UPB_PRIVATE(_upb_TextEncode_ParseUnknown)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1896002"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 239 · prototype

```
void UPB_PRIVATE(_upb_TextEncode_Scalar)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Must not be called for ctype = kUpb_CType_Enum, as they require different
handling depending on whether or not we're doing reflection-based encoding.
```

<a id="sym-1896003"></a>

## upb_MessageDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 21 · prototype

```
google_protobuf_DescriptorProto * upb_MessageDef_ToProto(const upb_MessageDef * m,upb_Arena * a)
```

Комментарий исходника

```
Functions for converting defs back to the equivalent descriptor proto.
Ultimately the goal is that a round-trip proto->def->proto is lossless.  Each
function returns a new proto created in arena `a`, or NULL if memory
allocation failed.
```

<a id="sym-1896004"></a>

## upb_EnumDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 23 · prototype

```
google_protobuf_EnumDescriptorProto * upb_EnumDef_ToProto(const upb_EnumDef * e,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896005"></a>

## upb_EnumValueDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 25 · prototype

```
google_protobuf_EnumValueDescriptorProto * upb_EnumValueDef_ToProto(const upb_EnumValueDef * e,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896006"></a>

## upb_FieldDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 27 · prototype

```
google_protobuf_FieldDescriptorProto * upb_FieldDef_ToProto(const upb_FieldDef * f,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896007"></a>

## upb_OneofDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 29 · prototype

```
google_protobuf_OneofDescriptorProto * upb_OneofDef_ToProto(const upb_OneofDef * o,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896008"></a>

## upb_FileDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 31 · prototype

```
google_protobuf_FileDescriptorProto * upb_FileDef_ToProto(const upb_FileDef * f,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896009"></a>

## upb_MethodDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 33 · prototype

```
google_protobuf_MethodDescriptorProto * upb_MethodDef_ToProto(const upb_MethodDef * m,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896010"></a>

## upb_ServiceDef_ToProto

Source/ThirdParty/Protobuf/30.0/include/upb/util/def_to_proto.h, строка 35 · prototype

```
google_protobuf_ServiceDescriptorProto * upb_ServiceDef_ToProto(const upb_ServiceDef * s,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896011"></a>

## upb_FieldPath_ToText

Source/ThirdParty/Protobuf/30.0/include/upb/util/required_fields.h, строка 55 · prototype

```
size_t upb_FieldPath_ToText(upb_FieldPathEntry ** path,char * buf,size_t size)
```

Комментарий исходника

```
Writes a string representing `*path` to `buf` in the following textual
format:
foo.bar                    # Regular fields
repeated_baz[2].bar        # Repeated field
int32_msg_map[5].bar       # Integer-keyed map
string_msg_map["abc"]      # String-keyed map
bool_msg_map[true]         # Bool-keyed map

The input array `*path` must be NULL-terminated.  The pointer `*path` will be
updated to point to one past the terminating NULL pointer of the input array.

The output buffer `buf` will always be NULL-terminated. If the output data
(including NULL terminator) exceeds `size`, the result will be truncated.
Returns the string length of the data we attempted to write, excluding the
terminating NULL.
```

<a id="sym-1896012"></a>

## upb_util_HasUnsetRequired

Source/ThirdParty/Protobuf/30.0/include/upb/util/required_fields.h, строка 66 · prototype

```
bool upb_util_HasUnsetRequired(const upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * ext_pool,upb_FieldPathEntry ** fields)
```

Комментарий исходника

```
Checks whether `msg` or any of its children has unset required fields,
returning `true` if any are found.  `msg` may be NULL, in which case the
message will be treated as empty.

When this function returns true, `fields` is updated (if non-NULL) to point
to a heap-allocated array encoding the field paths of the required fields
that are missing.  Each path is terminated with {.field = NULL}, and a final
{.field = NULL} terminates the list of paths.  The caller is responsible for
freeing this array.
```

<a id="sym-1896013"></a>

## upb_ByteSize

Source/ThirdParty/Protobuf/30.0/include/upb/wire/byte_size.h, строка 23 · prototype

```
UPB_API size_t upb_ByteSize(const upb_Message * msg,const upb_MiniTable * mt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896014"></a>

## upb_DecodeOptions_MaxDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 98 · function

```
UPB_INLINE uint32_t upb_DecodeOptions_MaxDepth(uint16_t depth)
```

AST · строки 98–100

```
99 Возвращает (uint32_t)depth << 16
```

<a id="sym-1896015"></a>

## upb_DecodeOptions_GetMaxDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 102 · function

```
UPB_INLINE uint16_t upb_DecodeOptions_GetMaxDepth(uint32_t options)
```

AST · строки 102–104

```
103 Возвращает options >> 16
```

<a id="sym-1896016"></a>

## upb_DecodeOptions_GetEffectiveMaxDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 106 · prototype

```
uint16_t upb_DecodeOptions_GetEffectiveMaxDepth(uint32_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896017"></a>

## upb_Decode_LimitDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 109 · function

```
UPB_INLINE int upb_Decode_LimitDepth(uint32_t decode_options,uint32_t limit)
```

AST · строки 109–113

```
110 Объявляет — uint32_t max_depth = upb_DecodeOptions_GetMaxDepth(decode_options);
111 Если (max_depth > limit)
111   Записывает в max_depth значение limit
112 Возвращает upb_DecodeOptions_MaxDepth(max_depth) | (decode_options & 0xffff)
```

<a id="sym-1896018"></a>

## upb_Decode

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 135 · prototype

```
UPB_API upb_DecodeStatus upb_Decode(const char * buf,size_t size,upb_Message * msg,const upb_MiniTable * mt,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896019"></a>

## upb_DecodeLengthPrefixed

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 143 · prototype

```
UPB_API upb_DecodeStatus upb_DecodeLengthPrefixed(const char * buf,size_t size,upb_Message * msg,size_t * num_bytes_read,const upb_MiniTable * mt,const upb_ExtensionRegistry * extreg,int options,upb_Arena * arena)
```

Комментарий исходника

```
Same as upb_Decode but with a varint-encoded length prepended.
On success 'num_bytes_read' will be set to the how many bytes were read,
on failure the contents of num_bytes_read is undefined.
```

<a id="sym-1896020"></a>

## upb_DecodeStatus_String

Source/ThirdParty/Protobuf/30.0/include/upb/wire/decode.h, строка 150 · prototype

```
UPB_API const char * upb_DecodeStatus_String(upb_DecodeStatus status)
```

Комментарий исходника

```
Utility function for wrapper languages to get an error string from a
upb_DecodeStatus.
```

<a id="sym-1896021"></a>

## upb_EncodeOptions_MaxDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 54 · function

```
UPB_INLINE uint32_t upb_EncodeOptions_MaxDepth(uint16_t depth)
```

AST · строки 54–56

```
55 Возвращает (uint32_t)depth << 16
```

<a id="sym-1896022"></a>

## upb_EncodeOptions_GetMaxDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 58 · function

```
UPB_INLINE uint16_t upb_EncodeOptions_GetMaxDepth(uint32_t options)
```

AST · строки 58–60

```
59 Возвращает options >> 16
```

<a id="sym-1896023"></a>

## upb_EncodeOptions_GetEffectiveMaxDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 62 · prototype

```
uint16_t upb_EncodeOptions_GetEffectiveMaxDepth(uint32_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896024"></a>

## upb_Encode_LimitDepth

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 65 · function

```
UPB_INLINE int upb_Encode_LimitDepth(uint32_t encode_options,uint32_t limit)
```

AST · строки 65–69

```
66 Объявляет — uint32_t max_depth = upb_EncodeOptions_GetMaxDepth(encode_options);
67 Если (max_depth > limit)
67   Записывает в max_depth значение limit
68 Возвращает upb_EncodeOptions_MaxDepth(max_depth) | (encode_options & 0xffff)
```

<a id="sym-1896025"></a>

## upb_Encode

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 71 · prototype

```
UPB_API upb_EncodeStatus upb_Encode(const upb_Message * msg,const upb_MiniTable * l,int options,upb_Arena * arena,char ** buf,size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896026"></a>

## upb_EncodeLengthPrefixed

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 76 · prototype

```
UPB_API upb_EncodeStatus upb_EncodeLengthPrefixed(const upb_Message * msg,const upb_MiniTable * l,int options,upb_Arena * arena,char ** buf,size_t * size)
```

Комментарий исходника

```
Encodes the message prepended by a varint of the serialized length.
```

<a id="sym-1896027"></a>

## upb_EncodeStatus_String

Source/ThirdParty/Protobuf/30.0/include/upb/wire/encode.h, строка 82 · prototype

```
UPB_API const char * upb_EncodeStatus_String(upb_EncodeStatus status)
```

Комментарий исходника

```
Utility function for wrapper languages to get an error string from a
upb_EncodeStatus.
```

<a id="sym-1896028"></a>

## upb_EpsCopyInputStream_IsError

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 43 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_IsError(upb_EpsCopyInputStream * e)
```

AST · строки 43–45

```
44 Возвращает e->error
```

<a id="sym-1896029"></a>

## upb_EpsCopyInputStream_Init

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 56 · function

```
UPB_INLINE void upb_EpsCopyInputStream_Init(upb_EpsCopyInputStream * e,const char ** ptr,size_t size,bool enable_aliasing)
```

AST · строки 56–74

```
59 Если (size <= kUpb_EpsCopyInputStream_SlopBytes)
60   Вызывает memset(&e->patch, 0, 32)
61   Если (size)
61     Вызывает memcpy(&e->patch, *ptr, size)
62   Записывает в e->input_delta значение (uintptr_t)*ptr - (uintptr_t)e->patch
63   Записывает в *ptr значение e->patch
64   Записывает в e->end значение *ptr + size
65   Записывает в e->limit значение 0
66 Иначе
67   Записывает в e->end значение *ptr + size - kUpb_EpsCopyInputStream_SlopBytes
68   Записывает в e->limit значение kUpb_EpsCopyInputStream_SlopBytes
69   Записывает в e->input_delta значение 0
71 Записывает в e->aliasing значение enable_aliasing
72 Записывает в e->limit_ptr значение e->end
73 Записывает в e->error значение false
```

<a id="sym-1896030"></a>

## upb_EpsCopyInputStream_IsDoneStatus

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 90 · function

```
UPB_INLINE upb_IsDoneStatus upb_EpsCopyInputStream_IsDoneStatus(upb_EpsCopyInputStream * e,const char * ptr,int * overrun)
```

AST · строки 90–100

```
92 Записывает в *overrun значение ptr - e->end
93 Если (UPB_LIKELY(ptr < e->limit_ptr))
94   Возвращает kUpb_IsDoneStatus_NotDone
95 Иначе
95   Если (UPB_LIKELY(*overrun == e->limit))
96     Возвращает kUpb_IsDoneStatus_Done
97   Иначе
98     Возвращает kUpb_IsDoneStatus_NeedFallback
```

<a id="sym-1896031"></a>

## upb_EpsCopyInputStream_IsDoneWithCallback

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 109 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_IsDoneWithCallback(upb_EpsCopyInputStream * e,const char ** ptr,upb_EpsCopyInputStream_IsDoneFallbackFunc * func)
```

AST · строки 109–123

```
112 Объявляет — int overrun;
113 Выбор ветви — switch (upb_EpsCopyInputStream_IsDoneStatus(e, *ptr, &overrun))
114   Ветка kUpb_IsDoneStatus_Done
115     Возвращает true
116   Ветка kUpb_IsDoneStatus_NotDone
117     Возвращает false
118   Ветка kUpb_IsDoneStatus_NeedFallback
119     Записывает в *ptr значение func(e, *ptr, overrun)
120     Возвращает *ptr == NULL
122 Вызывает UPB_UNREACHABLE()
```

<a id="sym-1896032"></a>

## _upb_EpsCopyInputStream_IsDoneFallbackNoCallback

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 125 · prototype

```
const char * _upb_EpsCopyInputStream_IsDoneFallbackNoCallback(upb_EpsCopyInputStream * e,const char * ptr,int overrun)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896033"></a>

## upb_EpsCopyInputStream_IsDone

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 134 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_IsDone(upb_EpsCopyInputStream * e,const char ** ptr)
```

Возвращает результат upb_EpsCopyInputStream_IsDoneWithCallback с аргументами  e, ptr, _upb_EpsCopyInputStream_IsDoneFallbackNoCallback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–138

```
136 Возвращает upb_EpsCopyInputStream_IsDoneWithCallback( e, ptr, _upb_EpsCopyInputStream_IsDoneFallbackNoCallback)
```

<a id="sym-1896034"></a>

## upb_EpsCopyInputStream_BytesAvailable

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 148 · function

```
UPB_INLINE size_t upb_EpsCopyInputStream_BytesAvailable(upb_EpsCopyInputStream * e,const char * ptr)
```

AST · строки 148–151

```
150 Возвращает (e->end - ptr) + kUpb_EpsCopyInputStream_SlopBytes
```

<a id="sym-1896035"></a>

## upb_EpsCopyInputStream_CheckSize

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 159 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_CheckSize(const upb_EpsCopyInputStream * e,const char * ptr,int size)
```

AST · строки 159–163

```
161 Вызывает UPB_ASSERT(size >= 0)
162 Возвращает ptr - e->end + size <= e->limit
```

<a id="sym-1896036"></a>

## _upb_EpsCopyInputStream_CheckSizeAvailable

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 165 · function

```
UPB_INLINE bool _upb_EpsCopyInputStream_CheckSizeAvailable(upb_EpsCopyInputStream * e,const char * ptr,int size,bool submessage)
```

AST · строки 165–181

```
172 Объявляет — uintptr_t uptr = (uintptr_t)ptr;
173 Объявляет — uintptr_t uend = (uintptr_t)e->limit_ptr;
174 Объявляет — uintptr_t res = uptr + (size_t)size;
175 Если (!submessage)
175   Обновляет uend операцией += с kUpb_EpsCopyInputStream_SlopBytes
178 Объявляет — bool ret = res >= uptr && res <= uend;
179 Если (size < 0)
179   Вызывает UPB_ASSERT(!ret)
180 Возвращает ret
```

<a id="sym-1896037"></a>

## upb_EpsCopyInputStream_CheckDataSizeAvailable

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 189 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_CheckDataSizeAvailable(upb_EpsCopyInputStream * e,const char * ptr,int size)
```

Возвращает результат _upb_EpsCopyInputStream_CheckSizeAvailable с аргументами e, ptr, size, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает _upb_EpsCopyInputStream_CheckSizeAvailable(e, ptr, size, false)
```

<a id="sym-1896038"></a>

## upb_EpsCopyInputStream_CheckSubMessageSizeAvailable

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 205 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_CheckSubMessageSizeAvailable(upb_EpsCopyInputStream * e,const char * ptr,int size)
```

Возвращает результат _upb_EpsCopyInputStream_CheckSizeAvailable с аргументами e, ptr, size, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает _upb_EpsCopyInputStream_CheckSizeAvailable(e, ptr, size, true)
```

<a id="sym-1896039"></a>

## upb_EpsCopyInputStream_AliasingEnabled

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 212 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_AliasingEnabled(upb_EpsCopyInputStream * e)
```

AST · строки 212–215

```
214 Возвращает e->aliasing
```

<a id="sym-1896040"></a>

## upb_EpsCopyInputStream_AliasingAvailable

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 220 · function

```
UPB_INLINE bool upb_EpsCopyInputStream_AliasingAvailable(upb_EpsCopyInputStream * e,const char * ptr,size_t size)
```

AST · строки 220–226

```
224 Возвращает e->aliasing && upb_EpsCopyInputStream_CheckDataSizeAvailable(e, ptr, size)
```

<a id="sym-1896041"></a>

## upb_EpsCopyInputStream_GetInputPtr

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 231 · function

```
UPB_INLINE const char * upb_EpsCopyInputStream_GetInputPtr(upb_EpsCopyInputStream * e,const char * ptr)
```

AST · строки 231–234

```
233 Возвращает (const char*)(((uintptr_t)ptr) + e->input_delta)
```

<a id="sym-1896042"></a>

## upb_EpsCopyInputStream_GetAliasedPtr

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 242 · function

```
UPB_INLINE const char * upb_EpsCopyInputStream_GetAliasedPtr(upb_EpsCopyInputStream * e,const char * ptr)
```

AST · строки 242–246

```
244 Вызывает UPB_ASSUME(upb_EpsCopyInputStream_AliasingAvailable(e, ptr, 0))
245 Возвращает upb_EpsCopyInputStream_GetInputPtr(e, ptr)
```

<a id="sym-1896043"></a>

## upb_EpsCopyInputStream_ReadStringAliased

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 255 · function

```
UPB_INLINE const char * upb_EpsCopyInputStream_ReadStringAliased(upb_EpsCopyInputStream * e,const char ** ptr,size_t size)
```

AST · строки 255–262

```
257 Вызывает UPB_ASSUME(upb_EpsCopyInputStream_AliasingAvailable(e, *ptr, size))
258 Объявляет — const char* ret = *ptr + size;
259 Записывает в *ptr значение upb_EpsCopyInputStream_GetAliasedPtr(e, *ptr)
260 Вызывает UPB_ASSUME(ret != NULL)
261 Возвращает ret
```

<a id="sym-1896044"></a>

## upb_EpsCopyInputStream_Skip

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 266 · function

```
UPB_INLINE const char * upb_EpsCopyInputStream_Skip(upb_EpsCopyInputStream * e,const char * ptr,int size)
```

AST · строки 266–270

```
268 Если (!upb_EpsCopyInputStream_CheckDataSizeAvailable(e, ptr, size))
268   Возвращает NULL
269 Возвращает ptr + size
```

<a id="sym-1896045"></a>

## upb_EpsCopyInputStream_Copy

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 274 · function

```
UPB_INLINE const char * upb_EpsCopyInputStream_Copy(upb_EpsCopyInputStream * e,const char * ptr,void * to,int size)
```

AST · строки 274–280

```
277 Если (!upb_EpsCopyInputStream_CheckDataSizeAvailable(e, ptr, size))
277   Возвращает NULL
278 Вызывает memcpy(to, ptr, size)
279 Возвращает ptr + size
```

<a id="sym-1896046"></a>

## upb_EpsCopyInputStream_ReadString

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 289 · function

```
UPB_INLINE const char * upb_EpsCopyInputStream_ReadString(upb_EpsCopyInputStream * e,const char ** ptr,size_t size,upb_Arena * arena)
```

AST · строки 289–306

```
292 Если (upb_EpsCopyInputStream_AliasingAvailable(e, *ptr, size))
293   Возвращает upb_EpsCopyInputStream_ReadStringAliased(e, ptr, size)
294 Иначе
296   Если (!upb_EpsCopyInputStream_CheckDataSizeAvailable(e, *ptr, size))
297     Возвращает NULL
299   Вызывает UPB_ASSERT(arena)
300   Объявляет — char* data = (char*)upb_Arena_Malloc(arena, size);
301   Если (!data)
301     Возвращает NULL
302   Объявляет — const char* ret = upb_EpsCopyInputStream_Copy(e, *ptr, data, size);
303   Записывает в *ptr значение data
304   Возвращает ret
```

<a id="sym-1896047"></a>

## _upb_EpsCopyInputStream_CheckLimit

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 308 · function

```
UPB_INLINE void _upb_EpsCopyInputStream_CheckLimit(upb_EpsCopyInputStream * e)
```

AST · строки 308–310

```
309 Вызывает UPB_ASSERT(e->limit_ptr == e->end + UPB_MIN(0, e->limit))
```

<a id="sym-1896048"></a>

## upb_EpsCopyInputStream_PushLimit

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 318 · function

```
UPB_INLINE int upb_EpsCopyInputStream_PushLimit(upb_EpsCopyInputStream * e,const char * ptr,int size)
```

AST · строки 318–328

```
320 Объявляет — int limit = size + (int)(ptr - e->end);
321 Объявляет — int delta = e->limit - limit;
322 Вызывает _upb_EpsCopyInputStream_CheckLimit(e)
323 Вызывает UPB_ASSERT(limit <= e->limit)
324 Записывает в e->limit значение limit
325 Записывает в e->limit_ptr значение e->end + UPB_MIN(0, limit)
326 Вызывает _upb_EpsCopyInputStream_CheckLimit(e)
327 Возвращает delta
```

<a id="sym-1896049"></a>

## upb_EpsCopyInputStream_PopLimit

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 333 · function

```
UPB_INLINE void upb_EpsCopyInputStream_PopLimit(upb_EpsCopyInputStream * e,const char * ptr,int saved_delta)
```

AST · строки 333–341

```
336 Вызывает UPB_ASSERT(ptr - e->end == e->limit)
337 Вызывает _upb_EpsCopyInputStream_CheckLimit(e)
338 Обновляет e->limit операцией += с saved_delta
339 Записывает в e->limit_ptr значение e->end + UPB_MIN(0, e->limit)
340 Вызывает _upb_EpsCopyInputStream_CheckLimit(e)
```

<a id="sym-1896050"></a>

## _upb_EpsCopyInputStream_IsDoneFallbackInline

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 343 · function

```
UPB_INLINE const char * _upb_EpsCopyInputStream_IsDoneFallbackInline(upb_EpsCopyInputStream * e,const char * ptr,int overrun,upb_EpsCopyInputStream_BufferFlipCallback * callback)
```

AST · строки 343–366

```
346 Если (overrun < e->limit)
348   Вызывает UPB_ASSERT(overrun < kUpb_EpsCopyInputStream_SlopBytes)
349   Объявляет — const char* old_end = ptr;
350   Объявляет — const char* new_start = &e->patch[0] + overrun;
351   Вызывает memset(e->patch + kUpb_EpsCopyInputStream_SlopBytes, 0, kUpb_EpsCopyInputStream_SlopBytes)
353   Вызывает memcpy(e->patch, e->end, kUpb_EpsCopyInputStream_SlopBytes)
354   Записывает в ptr значение new_start
355   Записывает в e->end значение &e->patch[kUpb_EpsCopyInputStream_SlopBytes]
356   Обновляет e->limit операцией -= с kUpb_EpsCopyInputStream_SlopBytes
357   Записывает в e->limit_ptr значение e->end + e->limit
358   Вызывает UPB_ASSERT(ptr < e->limit_ptr)
359   Записывает в e->input_delta значение (uintptr_t)old_end - (uintptr_t)new_start
360   Возвращает callback(e, old_end, new_start)
361 Иначе
362   Вызывает UPB_ASSERT(overrun > e->limit)
363   Записывает в e->error значение true
364   Возвращает callback(e, NULL, NULL)
```

<a id="sym-1896051"></a>

## upb_EpsCopyInputStream_TryParseDelimitedFast

Source/ThirdParty/Protobuf/30.0/include/upb/wire/eps_copy_input_stream.h, строка 376 · function

```
UPB_FORCEINLINE bool upb_EpsCopyInputStream_TryParseDelimitedFast(upb_EpsCopyInputStream * e,const char ** ptr,int len,upb_EpsCopyInputStream_ParseDelimitedFunc * func,void * ctx)
```

AST · строки 376–395

```
379 Если (!upb_EpsCopyInputStream_CheckSubMessageSizeAvailable(e, *ptr, len))
380   Возвращает false
385 Объявляет — const char* saved_limit_ptr = e->limit_ptr;
386 Объявляет — int saved_limit = e->limit;
387 Записывает в e->limit_ptr значение *ptr + len
388 Записывает в e->limit значение e->limit_ptr - e->end
389 Вызывает UPB_ASSERT(e->limit_ptr == e->end + UPB_MIN(0, e->limit))
390 Записывает в *ptr значение func(e, *ptr, ctx)
391 Записывает в e->limit_ptr значение saved_limit_ptr
392 Записывает в e->limit значение saved_limit
393 Вызывает UPB_ASSERT(e->limit_ptr == e->end + UPB_MIN(0, e->limit))
394 Возвращает true
```

<a id="sym-1896052"></a>

## _upb_FastDecoder_DecodeGeneric

Source/ThirdParty/Protobuf/30.0/include/upb/wire/internal/decode_fast.h, строка 58 · prototype

```
const char * _upb_FastDecoder_DecodeGeneric(struct upb_Decoder * d,const char * ptr,upb_Message * msg,intptr_t table,uint64_t hasbits,uint64_t data)
```

Комментарий исходника

```
The fallback, generic parsing function that can handle any field type.
This just uses the regular (non-fast) parser to parse a single field.
```

<a id="sym-1896053"></a>

## upb_WireReader_ReadTag

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 35 · function

```
UPB_FORCEINLINE const char * upb_WireReader_ReadTag(const char * ptr,uint32_t * tag)
```

AST · строки 35–42

```
37 Объявляет — uint64_t val;
38 Записывает в ptr значение UPB_PRIVATE(_upb_WireReader_ReadVarint)(ptr, &val, 5, UINT32_MAX)
39 Если (!ptr)
39   Возвращает NULL
40 Записывает в *tag значение val
41 Возвращает ptr
```

<a id="sym-1896054"></a>

## upb_WireReader_GetFieldNumber

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 45 · prototype

```
UPB_API_INLINE uint32_t upb_WireReader_GetFieldNumber(uint32_t tag)
```

Комментарий исходника

```
Given a tag, returns the field number.
```

<a id="sym-1896055"></a>

## upb_WireReader_GetWireType

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 48 · prototype

```
UPB_API_INLINE uint8_t upb_WireReader_GetWireType(uint32_t tag)
```

Комментарий исходника

```
Given a tag, returns the wire type.
```

<a id="sym-1896056"></a>

## upb_WireReader_ReadVarint

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 50 · function

```
UPB_INLINE const char * upb_WireReader_ReadVarint(const char * ptr,uint64_t * val)
```

AST · строки 50–53

```
52 Возвращает UPB_PRIVATE(_upb_WireReader_ReadVarint)(ptr, val, 10, UINT64_MAX)
```

<a id="sym-1896057"></a>

## upb_WireReader_SkipVarint

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 61 · function

```
UPB_INLINE const char * upb_WireReader_SkipVarint(const char * ptr)
```

AST · строки 61–64

```
62 Объявляет — uint64_t val;
63 Возвращает upb_WireReader_ReadVarint(ptr, &val)
```

<a id="sym-1896058"></a>

## upb_WireReader_ReadSize

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 72 · function

```
UPB_INLINE const char * upb_WireReader_ReadSize(const char * ptr,int * size)
```

AST · строки 72–78

```
73 Объявляет — uint64_t size64;
74 Записывает в ptr значение upb_WireReader_ReadVarint(ptr, &size64)
75 Если (!ptr || size64 >= INT32_MAX)
75   Возвращает NULL
76 Записывает в *size значение size64
77 Возвращает ptr
```

<a id="sym-1896059"></a>

## upb_WireReader_ReadFixed32

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 85 · function

```
UPB_INLINE const char * upb_WireReader_ReadFixed32(const char * ptr,void * val)
```

AST · строки 85–91

```
86 Объявляет — uint32_t uval;
87 Вызывает memcpy(&uval, ptr, 4)
88 Записывает в uval значение upb_BigEndian32(uval)
89 Вызывает memcpy(val, &uval, 4)
90 Возвращает ptr + 4
```

<a id="sym-1896060"></a>

## upb_WireReader_ReadFixed64

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 98 · function

```
UPB_INLINE const char * upb_WireReader_ReadFixed64(const char * ptr,void * val)
```

AST · строки 98–104

```
99 Объявляет — uint64_t uval;
100 Вызывает memcpy(&uval, ptr, 8)
101 Записывает в uval значение upb_BigEndian64(uval)
102 Вызывает memcpy(val, &uval, 8)
103 Возвращает ptr + 8
```

<a id="sym-1896061"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 106 · prototype

```
const char * UPB_PRIVATE(_upb_WireReader_SkipGroup)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1896062"></a>

## upb_WireReader_SkipGroup

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 119 · function

```
UPB_INLINE const char * upb_WireReader_SkipGroup(const char * ptr,uint32_t tag,upb_EpsCopyInputStream * stream)
```

AST · строки 119–122

```
121 Возвращает UPB_PRIVATE(_upb_WireReader_SkipGroup)(ptr, tag, 100, stream)
```

<a id="sym-1896063"></a>

## _upb_WireReader_SkipValue

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 124 · function

```
UPB_INLINE const char * _upb_WireReader_SkipValue(const char * ptr,uint32_t tag,int depth_limit,upb_EpsCopyInputStream * stream)
```

AST · строки 124–149

```
127 Выбор ветви — switch (upb_WireReader_GetWireType(tag))
128   Ветка kUpb_WireType_Varint
129     Возвращает upb_WireReader_SkipVarint(ptr)
130   Ветка kUpb_WireType_32Bit
131     Возвращает ptr + 4
132   Ветка kUpb_WireType_64Bit
133     Возвращает ptr + 8
134   Ветка kUpb_WireType_Delimited
135     Объявляет — int size;
136     Записывает в ptr значение upb_WireReader_ReadSize(ptr, &size)
137     Если (!ptr)
137       Возвращает NULL
138     Обновляет ptr операцией += с size
139     Возвращает ptr
141   Ветка kUpb_WireType_StartGroup
142     Возвращает UPB_PRIVATE(_upb_WireReader_SkipGroup)(ptr, tag, depth_limit, stream)
144   Ветка kUpb_WireType_EndGroup
145     Возвращает NULL
146   Ветка default
147     Возвращает NULL
```

<a id="sym-1896064"></a>

## upb_WireReader_SkipValue

Source/ThirdParty/Protobuf/30.0/include/upb/wire/reader.h, строка 163 · function

```
UPB_INLINE const char * upb_WireReader_SkipValue(const char * ptr,uint32_t tag,upb_EpsCopyInputStream * stream)
```

Возвращает результат _upb_WireReader_SkipValue с аргументами ptr, tag, 100, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает _upb_WireReader_SkipValue(ptr, tag, 100, stream)
```

<a id="sym-1896065"></a>

## utf8_range_IsValid

Source/ThirdParty/Protobuf/30.0/include/utf8_range.h, строка 12 · prototype

```
int utf8_range_IsValid(const char * data,size_t len)
```

Комментарий исходника

```
Returns 1 if the sequence of characters is a valid UTF-8 sequence, otherwise
0.
```

<a id="sym-1896066"></a>

## utf8_range_ValidPrefix

Source/ThirdParty/Protobuf/30.0/include/utf8_range.h, строка 16 · prototype

```
size_t utf8_range_ValidPrefix(const char * data,size_t len)
```

Комментарий исходника

```
Returns the length in bytes of the prefix of str that is all
structurally valid UTF-8.
```

<a id="sym-1896067"></a>

## utf8_range::IsStructurallyValid

Source/ThirdParty/Protobuf/30.0/include/utf8_validity.h, строка 17 · prototype

```
bool utf8_range::IsStructurallyValid(absl::string_view str)
```

Комментарий исходника

```
Returns true if the sequence of characters is a valid UTF-8 sequence.
```

<a id="sym-1896068"></a>

## utf8_range::SpanStructurallyValid

Source/ThirdParty/Protobuf/30.0/include/utf8_validity.h, строка 21 · prototype

```
size_t utf8_range::SpanStructurallyValid(absl::string_view str)
```

Комментарий исходника

```
Returns the length in bytes of the prefix of str that is all
structurally valid UTF-8.
```

<a id="sym-1896069"></a>

## PyObject_CallNoArgs

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 146 · prototype

```
PyObject * PyObject_CallNoArgs(PyObject * func)
```

Комментарий исходника

```
Call a callable Python object without any arguments
```

<a id="sym-1896070"></a>

## PyObject_Call

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 158 · prototype

```
PyObject * PyObject_Call(PyObject * callable,PyObject * args,PyObject * kwargs)
```

Комментарий исходника

```
Call a callable Python object 'callable' with arguments given by the
tuple 'args' and keywords arguments given by the dictionary 'kwargs'.

'args' must not be NULL, use an empty tuple if no arguments are
needed. If no named arguments are needed, 'kwargs' can be NULL.

This is the equivalent of the Python expression:
callable(*args, **kwargs).
```

<a id="sym-1896071"></a>

## PyObject_CallObject

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 169 · prototype

```
PyObject * PyObject_CallObject(PyObject * callable,PyObject * args)
```

Комментарий исходника

```
Call a callable Python object 'callable', with arguments given by the
tuple 'args'.  If no arguments are needed, then 'args' can be NULL.

Returns the result of the call on success, or NULL on failure.

This is the equivalent of the Python expression:
callable(*args).
```

<a id="sym-1896072"></a>

## PyObject_CallFunction

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 182 · prototype

```
PyObject * PyObject_CallFunction(PyObject * callable,const char * format,...)
```

Комментарий исходника

```
Call a callable Python object, callable, with a variable number of C
arguments. The C arguments are described using a mkvalue-style format
string.

The format may be NULL, indicating that no arguments are provided.

Returns the result of the call on success, or NULL on failure.

This is the equivalent of the Python expression:
callable(arg1, arg2, ...).
```

<a id="sym-1896073"></a>

## PyObject_CallMethod

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 194 · prototype

```
PyObject * PyObject_CallMethod(PyObject * obj,const char * name,const char * format,...)
```

Комментарий исходника

```
Call the method named 'name' of object 'obj' with a variable number of
C arguments.  The C arguments are described by a mkvalue format string.

The format can be NULL, indicating that no arguments are provided.

Returns the result of the call on success, or NULL on failure.

This is the equivalent of the Python expression:
obj.name(arg1, arg2, ...).
```

<a id="sym-1896074"></a>

## _PyObject_CallFunction_SizeT

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 198 · prototype

```
PyObject * _PyObject_CallFunction_SizeT(PyObject * callable,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896075"></a>

## _PyObject_CallMethod_SizeT

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 202 · prototype

```
PyObject * _PyObject_CallMethod_SizeT(PyObject * obj,const char * name,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896076"></a>

## PyObject_CallFunctionObjArgs

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 215 · prototype

```
PyObject * PyObject_CallFunctionObjArgs(PyObject * callable,...)
```

Комментарий исходника

```
Call a callable Python object 'callable' with a variable number of C
arguments. The C arguments are provided as PyObject* values, terminated
by a NULL.

Returns the result of the call on success, or NULL on failure.

This is the equivalent of the Python expression:
callable(arg1, arg2, ...).
```

<a id="sym-1896077"></a>

## PyObject_CallMethodObjArgs

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 226 · prototype

```
PyObject * PyObject_CallMethodObjArgs(PyObject * obj,PyObject * name,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896078"></a>

## PyObject_Type

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 268 · prototype

```
PyObject * PyObject_Type(PyObject * o)
```

Комментарий исходника

```
Get the type of an object.

On success, returns a type object corresponding to the object type of object
'o'. On failure, returns NULL.

This is equivalent to the Python expression: type(o)
```

<a id="sym-1896079"></a>

## PyObject_Size

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 277 · prototype

```
Py_ssize_t PyObject_Size(PyObject * o)
```

Комментарий исходника

```
Return the size of object 'o'.  If the object 'o' provides both sequence and
mapping protocols, the sequence size is returned.

On error, -1 is returned.

This is the equivalent to the Python expression: len(o)
```

<a id="sym-1896080"></a>

## PyObject_Length

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 282 · prototype

```
Py_ssize_t PyObject_Length(PyObject * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896081"></a>

## PyObject_GetItem

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 289 · prototype

```
PyObject * PyObject_GetItem(PyObject * o,PyObject * key)
```

Комментарий исходника

```
Return element of 'o' corresponding to the object 'key'. Return NULL
on failure.

This is the equivalent of the Python expression: o[key]
```

<a id="sym-1896082"></a>

## PyObject_SetItem

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 297 · prototype

```
int PyObject_SetItem(PyObject * o,PyObject * key,PyObject * v)
```

Комментарий исходника

```
Map the object 'key' to the value 'v' into 'o'.

Raise an exception and return -1 on failure; return 0 on success.

This is the equivalent of the Python statement: o[key]=v.
```

<a id="sym-1896083"></a>

## PyObject_DelItemString

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 303 · prototype

```
int PyObject_DelItemString(PyObject * o,const char * key)
```

Комментарий исходника

```
Remove the mapping for the string 'key' from the object 'o'.
Returns -1 on failure.

This is equivalent to the Python statement: del o[key].
```

<a id="sym-1896084"></a>

## PyObject_DelItem

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 309 · prototype

```
int PyObject_DelItem(PyObject * o,PyObject * key)
```

Комментарий исходника

```
Delete the mapping for the object 'key' from the object 'o'.
Returns -1 on failure.

This is the equivalent of the Python statement: del o[key].
```

<a id="sym-1896085"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 326 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896086"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 334 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Checks whether an arbitrary object supports the (character, single segment)
buffer interface.

Returns 1 on success, 0 on failure.
```

<a id="sym-1896087"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 343 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896088"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 354 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896089"></a>

## PyObject_Format

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 363 · prototype

```
PyObject * PyObject_Format(PyObject * obj,PyObject * format_spec)
```

Комментарий исходника

```
Takes an arbitrary object and returns the result of calling
obj.__format__(format_spec).
```

<a id="sym-1896090"></a>

## PyObject_GetIter

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 372 · prototype

```
PyObject * PyObject_GetIter(PyObject *)
```

Комментарий исходника

```
Takes an object and returns an iterator for it.
This is typically a new iterator but if the argument is an iterator, this
returns itself.
```

<a id="sym-1896091"></a>

## PyObject_GetAIter

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 377 · prototype

```
PyObject * PyObject_GetAIter(PyObject *)
```

Комментарий исходника

```
Takes an AsyncIterable object and returns an AsyncIterator for it.
This is typically a new iterator but if the argument is an AsyncIterator,
this returns itself.
```

<a id="sym-1896092"></a>

## PyIter_Check

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 382 · prototype

```
int PyIter_Check(PyObject *)
```

Комментарий исходника

```
Returns non-zero if the object 'obj' provides iterator protocols, and 0 otherwise.

This function always succeeds.
```

<a id="sym-1896093"></a>

## PyAIter_Check

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 387 · prototype

```
int PyAIter_Check(PyObject *)
```

Комментарий исходника

```
Returns non-zero if the object 'obj' provides AsyncIterator protocols, and 0 otherwise.

This function always succeeds.
```

<a id="sym-1896094"></a>

## PyIter_Next

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 396 · prototype

```
PyObject * PyIter_Next(PyObject *)
```

Комментарий исходника

```
Takes an iterator object and calls its tp_iternext slot,
returning the next value.

If the iterator is exhausted, this returns NULL without setting an
exception.

NULL with an exception means an error occurred.
```

<a id="sym-1896095"></a>

## PyIter_Send

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 408 · prototype

```
PySendResult PyIter_Send(PyObject *,PyObject *,PyObject **)
```

Комментарий исходника

```
Takes generator, coroutine or iterator object and sends the value into it.
Returns:
- PYGEN_RETURN (0) if generator has returned.
'result' parameter is filled with return value
- PYGEN_ERROR (-1) if exception was raised.
'result' parameter is NULL
- PYGEN_NEXT (1) if generator has yielded.
'result' parameter is filled with yielded value.
```

<a id="sym-1896096"></a>

## PyNumber_Check

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 417 · prototype

```
int PyNumber_Check(PyObject * o)
```

Комментарий исходника

```
Returns 1 if the object 'o' provides numeric protocols, and 0 otherwise.

This function always succeeds.
```

<a id="sym-1896097"></a>

## PyNumber_Add

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 422 · prototype

```
PyObject * PyNumber_Add(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of adding o1 and o2, or NULL on failure.

This is the equivalent of the Python expression: o1 + o2.
```

<a id="sym-1896098"></a>

## PyNumber_Subtract

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 427 · prototype

```
PyObject * PyNumber_Subtract(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of subtracting o2 from o1, or NULL on failure.

This is the equivalent of the Python expression: o1 - o2.
```

<a id="sym-1896099"></a>

## PyNumber_Multiply

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 432 · prototype

```
PyObject * PyNumber_Multiply(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of multiplying o1 and o2, or NULL on failure.

This is the equivalent of the Python expression: o1 * o2.
```

<a id="sym-1896100"></a>

## PyNumber_MatrixMultiply

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 436 · prototype

```
PyObject * PyNumber_MatrixMultiply(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
This is the equivalent of the Python expression: o1 @ o2.
```

<a id="sym-1896101"></a>

## PyNumber_FloorDivide

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 443 · prototype

```
PyObject * PyNumber_FloorDivide(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of dividing o1 by o2 giving an integral result,
or NULL on failure.

This is the equivalent of the Python expression: o1 // o2.
```

<a id="sym-1896102"></a>

## PyNumber_TrueDivide

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 449 · prototype

```
PyObject * PyNumber_TrueDivide(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of dividing o1 by o2 giving a float result, or NULL on
failure.

This is the equivalent of the Python expression: o1 / o2.
```

<a id="sym-1896103"></a>

## PyNumber_Remainder

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 454 · prototype

```
PyObject * PyNumber_Remainder(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the remainder of dividing o1 by o2, or NULL on failure.

This is the equivalent of the Python expression: o1 % o2.
```

<a id="sym-1896104"></a>

## PyNumber_Divmod

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 461 · prototype

```
PyObject * PyNumber_Divmod(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
See the built-in function divmod.

Returns NULL on failure.

This is the equivalent of the Python expression: divmod(o1, o2).
```

<a id="sym-1896105"></a>

## PyNumber_Power

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 467 · prototype

```
PyObject * PyNumber_Power(PyObject * o1,PyObject * o2,PyObject * o3)
```

Комментарий исходника

```
See the built-in function pow. Returns NULL on failure.

This is the equivalent of the Python expression: pow(o1, o2, o3),
where o3 is optional.
```

<a id="sym-1896106"></a>

## PyNumber_Negative

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 473 · prototype

```
PyObject * PyNumber_Negative(PyObject * o)
```

Комментарий исходника

```
Returns the negation of o on success, or NULL on failure.

This is the equivalent of the Python expression: -o.
```

<a id="sym-1896107"></a>

## PyNumber_Positive

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 478 · prototype

```
PyObject * PyNumber_Positive(PyObject * o)
```

Комментарий исходника

```
Returns the positive of o on success, or NULL on failure.

This is the equivalent of the Python expression: +o.
```

<a id="sym-1896108"></a>

## PyNumber_Absolute

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 483 · prototype

```
PyObject * PyNumber_Absolute(PyObject * o)
```

Комментарий исходника

```
Returns the absolute value of 'o', or NULL on failure.

This is the equivalent of the Python expression: abs(o).
```

<a id="sym-1896109"></a>

## PyNumber_Invert

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 488 · prototype

```
PyObject * PyNumber_Invert(PyObject * o)
```

Комментарий исходника

```
Returns the bitwise negation of 'o' on success, or NULL on failure.

This is the equivalent of the Python expression: ~o.
```

<a id="sym-1896110"></a>

## PyNumber_Lshift

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 493 · prototype

```
PyObject * PyNumber_Lshift(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of left shifting o1 by o2 on success, or NULL on failure.

This is the equivalent of the Python expression: o1 << o2.
```

<a id="sym-1896111"></a>

## PyNumber_Rshift

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 499 · prototype

```
PyObject * PyNumber_Rshift(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of right shifting o1 by o2 on success, or NULL on
failure.

This is the equivalent of the Python expression: o1 >> o2.
```

<a id="sym-1896112"></a>

## PyNumber_And

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 505 · prototype

```
PyObject * PyNumber_And(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of bitwise and of o1 and o2 on success, or NULL on
failure.

This is the equivalent of the Python expression: o1 & o2.
```

<a id="sym-1896113"></a>

## PyNumber_Xor

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 510 · prototype

```
PyObject * PyNumber_Xor(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the bitwise exclusive or of o1 by o2 on success, or NULL on failure.

This is the equivalent of the Python expression: o1 ^ o2.
```

<a id="sym-1896114"></a>

## PyNumber_Or

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 516 · prototype

```
PyObject * PyNumber_Or(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of bitwise or on o1 and o2 on success, or NULL on
failure.

This is the equivalent of the Python expression: o1 | o2.
```

<a id="sym-1896115"></a>

## PyIndex_Check

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 520 · prototype

```
int PyIndex_Check(PyObject *)
```

Комментарий исходника

```
Returns 1 if obj is an index integer (has the nb_index slot of the
tp_as_number structure filled in), and 0 otherwise.
```

<a id="sym-1896116"></a>

## PyNumber_Index

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 524 · prototype

```
PyObject * PyNumber_Index(PyObject * o)
```

Комментарий исходника

```
Returns the object 'o' converted to a Python int, or NULL with an exception
raised on failure.
```

<a id="sym-1896117"></a>

## PyNumber_AsSsize_t

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 532 · prototype

```
Py_ssize_t PyNumber_AsSsize_t(PyObject * o,PyObject * exc)
```

Комментарий исходника

```
Returns the object 'o' converted to Py_ssize_t by going through
PyNumber_Index() first.

If an overflow error occurs while converting the int to Py_ssize_t, then the
second argument 'exc' is the error-type to return.  If it is NULL, then the
overflow error is cleared and the value is clipped.
```

<a id="sym-1896118"></a>

## PyNumber_Long

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 538 · prototype

```
PyObject * PyNumber_Long(PyObject * o)
```

Комментарий исходника

```
Returns the object 'o' converted to an integer object on success, or NULL
on failure.

This is the equivalent of the Python expression: int(o).
```

<a id="sym-1896119"></a>

## PyNumber_Float

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 544 · prototype

```
PyObject * PyNumber_Float(PyObject * o)
```

Комментарий исходника

```
Returns the object 'o' converted to a float object on success, or NULL
on failure.

This is the equivalent of the Python expression: float(o).
```

<a id="sym-1896120"></a>

## PyNumber_InPlaceAdd

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 553 · prototype

```
PyObject * PyNumber_InPlaceAdd(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of adding o2 to o1, possibly in-place, or NULL
on failure.

This is the equivalent of the Python expression: o1 += o2.
```

<a id="sym-1896121"></a>

## PyNumber_InPlaceSubtract

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 559 · prototype

```
PyObject * PyNumber_InPlaceSubtract(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of subtracting o2 from o1, possibly in-place or
NULL on failure.

This is the equivalent of the Python expression: o1 -= o2.
```

<a id="sym-1896122"></a>

## PyNumber_InPlaceMultiply

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 565 · prototype

```
PyObject * PyNumber_InPlaceMultiply(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of multiplying o1 by o2, possibly in-place, or NULL on
failure.

This is the equivalent of the Python expression: o1 *= o2.
```

<a id="sym-1896123"></a>

## PyNumber_InPlaceMatrixMultiply

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 569 · prototype

```
PyObject * PyNumber_InPlaceMatrixMultiply(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
This is the equivalent of the Python expression: o1 @= o2.
```

<a id="sym-1896124"></a>

## PyNumber_InPlaceFloorDivide

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 576 · prototype

```
PyObject * PyNumber_InPlaceFloorDivide(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of dividing o1 by o2 giving an integral result, possibly
in-place, or NULL on failure.

This is the equivalent of the Python expression: o1 /= o2.
```

<a id="sym-1896125"></a>

## PyNumber_InPlaceTrueDivide

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 583 · prototype

```
PyObject * PyNumber_InPlaceTrueDivide(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of dividing o1 by o2 giving a float result, possibly
in-place, or null on failure.

This is the equivalent of the Python expression: o1 /= o2.
```

<a id="sym-1896126"></a>

## PyNumber_InPlaceRemainder

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 590 · prototype

```
PyObject * PyNumber_InPlaceRemainder(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the remainder of dividing o1 by o2, possibly in-place, or NULL on
failure.

This is the equivalent of the Python expression: o1 %= o2.
```

<a id="sym-1896127"></a>

## PyNumber_InPlacePower

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 597 · prototype

```
PyObject * PyNumber_InPlacePower(PyObject * o1,PyObject * o2,PyObject * o3)
```

Комментарий исходника

```
Returns the result of raising o1 to the power of o2, possibly in-place,
or NULL on failure.

This is the equivalent of the Python expression: o1 **= o2,
or o1 = pow(o1, o2, o3) if o3 is present.
```

<a id="sym-1896128"></a>

## PyNumber_InPlaceLshift

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 604 · prototype

```
PyObject * PyNumber_InPlaceLshift(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of left shifting o1 by o2, possibly in-place, or NULL
on failure.

This is the equivalent of the Python expression: o1 <<= o2.
```

<a id="sym-1896129"></a>

## PyNumber_InPlaceRshift

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 610 · prototype

```
PyObject * PyNumber_InPlaceRshift(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of right shifting o1 by o2, possibly in-place or NULL
on failure.

This is the equivalent of the Python expression: o1 >>= o2.
```

<a id="sym-1896130"></a>

## PyNumber_InPlaceAnd

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 616 · prototype

```
PyObject * PyNumber_InPlaceAnd(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of bitwise and of o1 and o2, possibly in-place, or NULL
on failure.

This is the equivalent of the Python expression: o1 &= o2.
```

<a id="sym-1896131"></a>

## PyNumber_InPlaceXor

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 622 · prototype

```
PyObject * PyNumber_InPlaceXor(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the bitwise exclusive or of o1 by o2, possibly in-place, or NULL
on failure.

This is the equivalent of the Python expression: o1 ^= o2.
```

<a id="sym-1896132"></a>

## PyNumber_InPlaceOr

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 628 · prototype

```
PyObject * PyNumber_InPlaceOr(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Returns the result of bitwise or of o1 and o2, possibly in-place,
or NULL on failure.

This is the equivalent of the Python expression: o1 |= o2.
```

<a id="sym-1896133"></a>

## PyNumber_ToBase

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 634 · prototype

```
PyObject * PyNumber_ToBase(PyObject * n,int base)
```

Комментарий исходника

```
Returns the integer n converted to a string with a base, with a base
marker of 0b, 0o or 0x prefixed if applicable.

If n is not an int object, it is converted with PyNumber_Index first.
```

<a id="sym-1896134"></a>

## PySequence_Check

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 643 · prototype

```
int PySequence_Check(PyObject * o)
```

Комментарий исходника

```
Return 1 if the object provides sequence protocol, and zero
otherwise.

This function always succeeds.
```

<a id="sym-1896135"></a>

## PySequence_Size

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 646 · prototype

```
Py_ssize_t PySequence_Size(PyObject * o)
```

Комментарий исходника

```
Return the size of sequence object o, or -1 on failure.
```

<a id="sym-1896136"></a>

## PySequence_Length

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 650 · prototype

```
Py_ssize_t PySequence_Length(PyObject * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896137"></a>

## PySequence_Concat

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 657 · prototype

```
PyObject * PySequence_Concat(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Return the concatenation of o1 and o2 on success, and NULL on failure.

This is the equivalent of the Python expression: o1 + o2.
```

<a id="sym-1896138"></a>

## PySequence_Repeat

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 663 · prototype

```
PyObject * PySequence_Repeat(PyObject * o,Py_ssize_t count)
```

Комментарий исходника

```
Return the result of repeating sequence object 'o' 'count' times,
or NULL on failure.

This is the equivalent of the Python expression: o * count.
```

<a id="sym-1896139"></a>

## PySequence_GetItem

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 668 · prototype

```
PyObject * PySequence_GetItem(PyObject * o,Py_ssize_t i)
```

Комментарий исходника

```
Return the ith element of o, or NULL on failure.

This is the equivalent of the Python expression: o[i].
```

<a id="sym-1896140"></a>

## PySequence_GetSlice

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 673 · prototype

```
PyObject * PySequence_GetSlice(PyObject * o,Py_ssize_t i1,Py_ssize_t i2)
```

Комментарий исходника

```
Return the slice of sequence object o between i1 and i2, or NULL on failure.

This is the equivalent of the Python expression: o[i1:i2].
```

<a id="sym-1896141"></a>

## PySequence_SetItem

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 679 · prototype

```
int PySequence_SetItem(PyObject * o,Py_ssize_t i,PyObject * v)
```

Комментарий исходника

```
Assign object 'v' to the ith element of the sequence 'o'. Raise an exception
and return -1 on failure; return 0 on success.

This is the equivalent of the Python statement o[i] = v.
```

<a id="sym-1896142"></a>

## PySequence_DelItem

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 684 · prototype

```
int PySequence_DelItem(PyObject * o,Py_ssize_t i)
```

Комментарий исходника

```
Delete the 'i'-th element of the sequence 'v'. Returns -1 on failure.

This is the equivalent of the Python statement: del o[i].
```

<a id="sym-1896143"></a>

## PySequence_SetSlice

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 690 · prototype

```
int PySequence_SetSlice(PyObject * o,Py_ssize_t i1,Py_ssize_t i2,PyObject * v)
```

Комментарий исходника

```
Assign the sequence object 'v' to the slice in sequence object 'o',
from 'i1' to 'i2'. Returns -1 on failure.

This is the equivalent of the Python statement: o[i1:i2] = v.
```

<a id="sym-1896144"></a>

## PySequence_DelSlice

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 697 · prototype

```
int PySequence_DelSlice(PyObject * o,Py_ssize_t i1,Py_ssize_t i2)
```

Комментарий исходника

```
Delete the slice in sequence object 'o' from 'i1' to 'i2'.
Returns -1 on failure.

This is the equivalent of the Python statement: del o[i1:i2].
```

<a id="sym-1896145"></a>

## PySequence_Tuple

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 702 · prototype

```
PyObject * PySequence_Tuple(PyObject * o)
```

Комментарий исходника

```
Returns the sequence 'o' as a tuple on success, and NULL on failure.

This is equivalent to the Python expression: tuple(o).
```

<a id="sym-1896146"></a>

## PySequence_List

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 706 · prototype

```
PyObject * PySequence_List(PyObject * o)
```

Комментарий исходника

```
Returns the sequence 'o' as a list on success, and NULL on failure.
This is equivalent to the Python expression: list(o)
```

<a id="sym-1896147"></a>

## PySequence_Fast

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 715 · prototype

```
PyObject * PySequence_Fast(PyObject * o,const char * m)
```

Комментарий исходника

```
Return the sequence 'o' as a list, unless it's already a tuple or list.

Use PySequence_Fast_GET_ITEM to access the members of this list, and
PySequence_Fast_GET_SIZE to get its length.

Returns NULL on failure.  If the object does not support iteration, raises a
TypeError exception with 'm' as the message text.
```

<a id="sym-1896148"></a>

## PySequence_Count

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 738 · prototype

```
Py_ssize_t PySequence_Count(PyObject * o,PyObject * value)
```

Комментарий исходника

```
Return the number of occurrences on value on 'o', that is, return
the number of keys for which o[key] == value.

On failure, return -1.  This is equivalent to the Python expression:
o.count(value).
```

<a id="sym-1896149"></a>

## PySequence_Contains

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 744 · prototype

```
int PySequence_Contains(PyObject * seq,PyObject * ob)
```

Комментарий исходника

```
Return 1 if 'ob' is in the sequence 'seq'; 0 if 'ob' is not in the sequence
'seq'; -1 on error.

Use __contains__ if possible, else _PySequence_IterSearch().
```

<a id="sym-1896150"></a>

## PySequence_In

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 752 · prototype

```
int PySequence_In(PyObject * o,PyObject * value)
```

Комментарий исходника

```
Determine if the sequence 'o' contains 'value'. If an item in 'o' is equal
to 'value', return 1, otherwise return 0. On error, return -1.

This is equivalent to the Python expression: value in o.
```

<a id="sym-1896151"></a>

## PySequence_Index

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 762 · prototype

```
Py_ssize_t PySequence_Index(PyObject * o,PyObject * value)
```

Комментарий исходника

```
Return the first index for which o[i] == value.
On error, return -1.

This is equivalent to the Python expression: o.index(value).
```

<a id="sym-1896152"></a>

## PySequence_InPlaceConcat

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 771 · prototype

```
PyObject * PySequence_InPlaceConcat(PyObject * o1,PyObject * o2)
```

Комментарий исходника

```
Append sequence 'o2' to sequence 'o1', in-place when possible. Return the
resulting object, which could be 'o1', or NULL on failure.

This is the equivalent of the Python expression: o1 += o2.
```

<a id="sym-1896153"></a>

## PySequence_InPlaceRepeat

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 777 · prototype

```
PyObject * PySequence_InPlaceRepeat(PyObject * o,Py_ssize_t count)
```

Комментарий исходника

```
Repeat sequence 'o' by 'count', in-place when possible. Return the resulting
object, which could be 'o', or NULL on failure.

This is the equivalent of the Python expression: o1 *= count.
```

<a id="sym-1896154"></a>

## PyMapping_Check

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 785 · prototype

```
int PyMapping_Check(PyObject * o)
```

Комментарий исходника

```
Return 1 if the object provides mapping protocol, and 0 otherwise.

This function always succeeds.
```

<a id="sym-1896155"></a>

## PyMapping_Size

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 789 · prototype

```
Py_ssize_t PyMapping_Size(PyObject * o)
```

Комментарий исходника

```
Returns the number of keys in mapping object 'o' on success, and -1 on
failure. This is equivalent to the Python expression: len(o).
```

<a id="sym-1896156"></a>

## PyMapping_Length

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 793 · prototype

```
Py_ssize_t PyMapping_Length(PyObject * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896157"></a>

## PyMapping_HasKeyString

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 823 · prototype

```
int PyMapping_HasKeyString(PyObject * o,const char * key)
```

Комментарий исходника

```
On success, return 1 if the mapping object 'o' has the key 'key',
and 0 otherwise.

This is equivalent to the Python expression: key in o.

This function always succeeds.
```

<a id="sym-1896158"></a>

## PyMapping_HasKey

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 830 · prototype

```
int PyMapping_HasKey(PyObject * o,PyObject * key)
```

Комментарий исходника

```
Return 1 if the mapping object has the key 'key', and 0 otherwise.

This is equivalent to the Python expression: key in o.

This function always succeeds.
```

<a id="sym-1896159"></a>

## PyMapping_Keys

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 834 · prototype

```
PyObject * PyMapping_Keys(PyObject * o)
```

Комментарий исходника

```
On success, return a list or tuple of the keys in mapping object 'o'.
On failure, return NULL.
```

<a id="sym-1896160"></a>

## PyMapping_Values

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 838 · prototype

```
PyObject * PyMapping_Values(PyObject * o)
```

Комментарий исходника

```
On success, return a list or tuple of the values in mapping object 'o'.
On failure, return NULL.
```

<a id="sym-1896161"></a>

## PyMapping_Items

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 843 · prototype

```
PyObject * PyMapping_Items(PyObject * o)
```

Комментарий исходника

```
On success, return a list or tuple of the items in mapping object 'o',
where each item is a tuple containing a key-value pair. On failure, return
NULL.
```

<a id="sym-1896162"></a>

## PyMapping_GetItemString

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 848 · prototype

```
PyObject * PyMapping_GetItemString(PyObject * o,const char * key)
```

Комментарий исходника

```
Return element of 'o' corresponding to the string 'key' or NULL on failure.

This is the equivalent of the Python expression: o[key].
```

<a id="sym-1896163"></a>

## PyMapping_SetItemString

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 855 · prototype

```
int PyMapping_SetItemString(PyObject * o,const char * key,PyObject * value)
```

Комментарий исходника

```
Map the string 'key' to the value 'v' in the mapping 'o'.
Returns -1 on failure.

This is the equivalent of the Python statement: o[key]=v.
```

<a id="sym-1896164"></a>

## PyObject_IsInstance

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 859 · prototype

```
int PyObject_IsInstance(PyObject * object,PyObject * typeorclass)
```

Комментарий исходника

```
isinstance(object, typeorclass)
```

<a id="sym-1896165"></a>

## PyObject_IsSubclass

Source/ThirdParty/Python3/Win64/include/abstract.h, строка 862 · prototype

```
int PyObject_IsSubclass(PyObject * object,PyObject * typeorclass)
```

Комментарий исходника

```
issubclass(object, typeorclass)
```

<a id="sym-1896166"></a>

## Py_IsTrue

Source/ThirdParty/Python3/Win64/include/boolobject.h, строка 26 · prototype

```
int Py_IsTrue(PyObject * x)
```

[Одноимённые определения макроса](macros.md#macro-1705)

Комментарий исходника

```
Test if an object is the True singleton, the same as "x is True" in Python.
```

<a id="sym-1896167"></a>

## Py_IsFalse

Source/ThirdParty/Python3/Win64/include/boolobject.h, строка 30 · prototype

```
int Py_IsFalse(PyObject * x)
```

[Одноимённые определения макроса](macros.md#macro-1703)

Комментарий исходника

```
Test if an object is the False singleton, the same as "x is False" in Python.
```

<a id="sym-1896168"></a>

## PyBool_FromLong

Source/ThirdParty/Python3/Win64/include/boolobject.h, строка 38 · prototype

```
PyObject * PyBool_FromLong(long)
```

Комментарий исходника

```
Function to return a bool from a C long
```

<a id="sym-1896169"></a>

## PyByteArray_FromObject

Source/ThirdParty/Python3/Win64/include/bytearrayobject.h, строка 28 · prototype

```
PyObject * PyByteArray_FromObject(PyObject *)
```

Комментарий исходника

```
Direct API functions
```

<a id="sym-1896170"></a>

## PyByteArray_Concat

Source/ThirdParty/Python3/Win64/include/bytearrayobject.h, строка 29 · prototype

```
PyObject * PyByteArray_Concat(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896171"></a>

## PyByteArray_FromStringAndSize

Source/ThirdParty/Python3/Win64/include/bytearrayobject.h, строка 30 · prototype

```
PyObject * PyByteArray_FromStringAndSize(const char *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896172"></a>

## PyByteArray_Size

Source/ThirdParty/Python3/Win64/include/bytearrayobject.h, строка 31 · prototype

```
Py_ssize_t PyByteArray_Size(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896173"></a>

## PyByteArray_AsString

Source/ThirdParty/Python3/Win64/include/bytearrayobject.h, строка 32 · prototype

```
char * PyByteArray_AsString(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896174"></a>

## PyByteArray_Resize

Source/ThirdParty/Python3/Win64/include/bytearrayobject.h, строка 33 · prototype

```
int PyByteArray_Resize(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896175"></a>

## PyBytes_FromStringAndSize

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 34 · prototype

```
PyObject * PyBytes_FromStringAndSize(const char *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896176"></a>

## PyBytes_FromString

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 35 · prototype

```
PyObject * PyBytes_FromString(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896177"></a>

## PyBytes_FromObject

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 36 · prototype

```
PyObject * PyBytes_FromObject(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896178"></a>

## PyBytes_FromFormatV

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 37 · prototype

```
PyObject * PyBytes_FromFormatV(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896179"></a>

## PyBytes_FromFormat

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 39 · prototype

```
PyObject * PyBytes_FromFormat(const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896180"></a>

## PyBytes_Size

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 41 · prototype

```
Py_ssize_t PyBytes_Size(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896181"></a>

## PyBytes_AsString

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 42 · prototype

```
char * PyBytes_AsString(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896182"></a>

## PyBytes_Repr

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 43 · prototype

```
PyObject * PyBytes_Repr(PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896183"></a>

## PyBytes_Concat

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 44 · prototype

```
void PyBytes_Concat(PyObject **,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896184"></a>

## PyBytes_ConcatAndDel

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 45 · prototype

```
void PyBytes_ConcatAndDel(PyObject **,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896185"></a>

## PyBytes_DecodeEscape

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 46 · prototype

```
PyObject * PyBytes_DecodeEscape(const char *,Py_ssize_t,const char *,Py_ssize_t,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896186"></a>

## PyBytes_AsStringAndSize

Source/ThirdParty/Python3/Win64/include/bytesobject.h, строка 54 · prototype

```
int PyBytes_AsStringAndSize(PyObject * obj,char ** s,Py_ssize_t * len)
```

Комментарий исходника

```
Provides access to the internal data buffer and size of a bytes object.
Passing NULL as len parameter will force the string buffer to be
0-terminated (passing a string with embedded NUL characters will
cause an exception).
```

<a id="sym-1896187"></a>

## PyEval_EvalCode

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 10 · prototype

```
PyObject * PyEval_EvalCode(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896188"></a>

## PyEval_EvalCodeEx

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 12 · prototype

```
PyObject * PyEval_EvalCodeEx(PyObject * co,PyObject * globals,PyObject * locals,PyObject * const * args,int argc,PyObject * const * kwds,int kwdc,PyObject * const * defs,int defc,PyObject * kwdefs,PyObject * closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896189"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 27 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896190"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 36 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896191"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 38 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896192"></a>

## PyEval_GetBuiltins

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 41 · prototype

```
PyObject * PyEval_GetBuiltins(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896193"></a>

## PyEval_GetGlobals

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 42 · prototype

```
PyObject * PyEval_GetGlobals(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896194"></a>

## PyEval_GetLocals

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 43 · prototype

```
PyObject * PyEval_GetLocals(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896195"></a>

## PyEval_GetFrame

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 44 · prototype

```
PyFrameObject * PyEval_GetFrame(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896196"></a>

## Py_AddPendingCall

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 46 · prototype

```
int Py_AddPendingCall(int (* func)(void *),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896197"></a>

## Py_MakePendingCalls

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 47 · prototype

```
int Py_MakePendingCalls(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896198"></a>

## Py_SetRecursionLimit

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 74 · prototype

```
void Py_SetRecursionLimit(int)
```

Комментарий исходника

```
Protection against deeply nested recursive calls

In Python 3.0, this protection has two levels:
normal anti-recursion protection is triggered when the recursion level
exceeds the current recursion limit. It raises a RecursionError, and sets
the "overflowed" flag in the thread state structure. This flag
temporarily *disables* the normal protection; this allows cleanup code
to potentially outgrow the recursion limit while processing the
RecursionError.
"last chance" anti-recursion protection is triggered when the recursion
level exceeds "current recursion limit + 50". By construction, this
protection can only be triggered when the "overflowed" flag is set. It
means the cleanup code has itself gone into an infinite loop, or the
RecursionError has been mistakingly ignored. When this protection is
triggered, the interpreter aborts with a Fatal Error.

In addition, the "overflowed" flag is automatically reset when the
recursion level drops below "current recursion limit - 50". This heuristic
is meant to ensure that the normal anti-recursion protection doesn't get
disabled too long.

Please note: this scheme has its own limitations. See:
http://mail.python.org/pipermail/python-dev/2008-August/082106.html
for some observations.
```

<a id="sym-1896199"></a>

## Py_GetRecursionLimit

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 75 · prototype

```
int Py_GetRecursionLimit(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896200"></a>

## Py_EnterRecursiveCall

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 77 · prototype

```
int Py_EnterRecursiveCall(const char * where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896201"></a>

## Py_LeaveRecursiveCall

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 78 · prototype

```
void Py_LeaveRecursiveCall(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896202"></a>

## PyEval_GetFuncName

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 80 · prototype

```
const char * PyEval_GetFuncName(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896203"></a>

## PyEval_GetFuncDesc

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 81 · prototype

```
const char * PyEval_GetFuncDesc(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896204"></a>

## PyEval_EvalFrame

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 83 · prototype

```
PyObject * PyEval_EvalFrame(PyFrameObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896205"></a>

## PyEval_EvalFrameEx

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 84 · prototype

```
PyObject * PyEval_EvalFrameEx(PyFrameObject * f,int exc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896206"></a>

## PyEval_SaveThread

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 128 · prototype

```
PyThreadState * PyEval_SaveThread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896207"></a>

## PyEval_RestoreThread

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 129 · prototype

```
void PyEval_RestoreThread(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896208"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 131 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896209"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 132 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896210"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 137 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
PyEval_AcquireLock() and PyEval_ReleaseLock() are part of stable ABI.
They will be removed from this header file in the future version.
But they will be remained in ABI until Python 4.0.
```

<a id="sym-1896211"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 138 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896212"></a>

## PyEval_AcquireThread

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 139 · prototype

```
void PyEval_AcquireThread(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896213"></a>

## PyEval_ReleaseThread

Source/ThirdParty/Python3/Win64/include/ceval.h, строка 140 · prototype

```
void PyEval_ReleaseThread(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896214"></a>

## PyCodec_Register

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 26 · prototype

```
int PyCodec_Register(PyObject * search_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896215"></a>

## PyCodec_Unregister

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 34 · prototype

```
int PyCodec_Unregister(PyObject * search_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896216"></a>

## _PyCodec_Lookup

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 57 · prototype

```
PyObject * _PyCodec_Lookup(const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896217"></a>

## _PyCodec_Forget

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 61 · prototype

```
int _PyCodec_Forget(const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896218"></a>

## PyCodec_KnownEncoding

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 73 · prototype

```
int PyCodec_KnownEncoding(const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896219"></a>

## PyCodec_Encode

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 87 · prototype

```
PyObject * PyCodec_Encode(PyObject * object,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896220"></a>

## PyCodec_Decode

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 103 · prototype

```
PyObject * PyCodec_Decode(PyObject * object,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896221"></a>

## _PyCodec_LookupTextEncoding

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 123 · prototype

```
PyObject * _PyCodec_LookupTextEncoding(const char * encoding,const char * alternate_command)
```

Комментарий исходника

```
Text codec specific encoding and decoding API.

Checks the encoding against a list of codecs which do not
implement a str<->bytes encoding before attempting the
operation.

Please note that these APIs are internal and should not
be used in Python C extensions.

XXX (ncoghlan): should we make these, or something like them, public
in Python 3.5+?
```

<a id="sym-1896222"></a>

## _PyCodec_EncodeText

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 128 · prototype

```
PyObject * _PyCodec_EncodeText(PyObject * object,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896223"></a>

## _PyCodec_DecodeText

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 134 · prototype

```
PyObject * _PyCodec_DecodeText(PyObject * object,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896224"></a>

## _PyCodecInfo_GetIncrementalDecoder

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 143 · prototype

```
PyObject * _PyCodecInfo_GetIncrementalDecoder(PyObject * codec_info,const char * errors)
```

Комментарий исходника

```
These two aren't actually text encoding specific, but _io.TextIOWrapper
is the only current API consumer.
```

<a id="sym-1896225"></a>

## _PyCodecInfo_GetIncrementalEncoder

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 148 · prototype

```
PyObject * _PyCodecInfo_GetIncrementalEncoder(PyObject * codec_info,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896226"></a>

## PyCodec_Encoder

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 166 · prototype

```
PyObject * PyCodec_Encoder(const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896227"></a>

## PyCodec_Decoder

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 172 · prototype

```
PyObject * PyCodec_Decoder(const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896228"></a>

## PyCodec_IncrementalEncoder

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 178 · prototype

```
PyObject * PyCodec_IncrementalEncoder(const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896229"></a>

## PyCodec_IncrementalDecoder

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 185 · prototype

```
PyObject * PyCodec_IncrementalDecoder(const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896230"></a>

## PyCodec_StreamReader

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 192 · prototype

```
PyObject * PyCodec_StreamReader(const char * encoding,PyObject * stream,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896231"></a>

## PyCodec_StreamWriter

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 200 · prototype

```
PyObject * PyCodec_StreamWriter(const char * encoding,PyObject * stream,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896232"></a>

## PyCodec_RegisterError

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 214 · prototype

```
int PyCodec_RegisterError(const char * name,PyObject * error)
```

Комментарий исходника

```
Register the error handling callback function error under the given
name. This function will be called by the codec when it encounters
unencodable characters/undecodable bytes and doesn't know the
callback name, when name is specified as the error parameter
in the call to the encode/decode function.
Return 0 on success, -1 on error
```

<a id="sym-1896233"></a>

## PyCodec_LookupError

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 219 · prototype

```
PyObject * PyCodec_LookupError(const char * name)
```

Комментарий исходника

```
Lookup the error handling callback function registered under the given
name. As a special case NULL can be passed, in which case
the error handling callback for "strict" will be returned.
```

<a id="sym-1896234"></a>

## PyCodec_StrictErrors

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 222 · prototype

```
PyObject * PyCodec_StrictErrors(PyObject * exc)
```

Комментарий исходника

```
raise exc as an exception
```

<a id="sym-1896235"></a>

## PyCodec_IgnoreErrors

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 225 · prototype

```
PyObject * PyCodec_IgnoreErrors(PyObject * exc)
```

Комментарий исходника

```
ignore the unicode error, skipping the faulty input
```

<a id="sym-1896236"></a>

## PyCodec_ReplaceErrors

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 228 · prototype

```
PyObject * PyCodec_ReplaceErrors(PyObject * exc)
```

Комментарий исходника

```
replace the unicode encode error with ? or U+FFFD
```

<a id="sym-1896237"></a>

## PyCodec_XMLCharRefReplaceErrors

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 231 · prototype

```
PyObject * PyCodec_XMLCharRefReplaceErrors(PyObject * exc)
```

Комментарий исходника

```
replace the unicode encode error with XML character references
```

<a id="sym-1896238"></a>

## PyCodec_BackslashReplaceErrors

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 234 · prototype

```
PyObject * PyCodec_BackslashReplaceErrors(PyObject * exc)
```

Комментарий исходника

```
replace the unicode encode error with backslash escapes (\x, \u and \U)
```

<a id="sym-1896239"></a>

## PyCodec_NameReplaceErrors

Source/ThirdParty/Python3/Win64/include/codecs.h, строка 238 · prototype

```
PyObject * PyCodec_NameReplaceErrors(PyObject * exc)
```

Комментарий исходника

```
replace the unicode encode error with backslash escapes (\N, \x, \u and \U)
```

<a id="sym-1896240"></a>

## PyComplex_FromDoubles

Source/ThirdParty/Python3/Win64/include/complexobject.h, строка 16 · prototype

```
PyObject * PyComplex_FromDoubles(double real,double imag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896241"></a>

## PyComplex_RealAsDouble

Source/ThirdParty/Python3/Win64/include/complexobject.h, строка 18 · prototype

```
double PyComplex_RealAsDouble(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896242"></a>

## PyComplex_ImagAsDouble

Source/ThirdParty/Python3/Win64/include/complexobject.h, строка 19 · prototype

```
double PyComplex_ImagAsDouble(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896243"></a>

## _PyStack_AsDict

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 21 · prototype

```
PyObject * _PyStack_AsDict(PyObject * const * values,PyObject * kwnames)
```

Комментарий исходника

```
Convert keyword arguments from the FASTCALL (stack: C array, kwnames: tuple)
format to a Python dictionary ("kwargs" dict).

The type of kwnames keys is not checked. The final function getting
arguments is responsible to check if all keys are strings, for example using
PyArg_ParseTupleAndKeywords() or PyArg_ValidateKeywordArguments().

Duplicate keys are merged using the last value. If duplicate keys must raise
an exception, the caller is responsible to implement an explicit keys on
kwnames.
```

<a id="sym-1896244"></a>

## _Py_CheckFunctionResult

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 36 · prototype

```
PyObject * _Py_CheckFunctionResult(PyThreadState * tstate,PyObject * callable,PyObject * result,const char * where)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 93](symbols-1898.md#sym-1897073)

<a id="sym-1896245"></a>

## _PyObject_MakeTpCall

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 47 · prototype

```
PyObject * _PyObject_MakeTpCall(PyThreadState * tstate,PyObject * callable,PyObject * const * args,Py_ssize_t nargs,PyObject * keywords)
```

Комментарий исходника

```
Call callable using tp_call. Arguments are like PyObject_Vectorcall()
or PyObject_FastCallDict() (both forms are supported),
except that nargs is plainly the number of arguments without flags.
```

<a id="sym-1896246"></a>

## PyVectorcall_NARGS

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 57 · function

```
Py_ssize_t PyVectorcall_NARGS(size_t n)
```

AST · строки 57–60

```
59 Возвращает n & ~PY_VECTORCALL_ARGUMENTS_OFFSET
```

<a id="sym-1896247"></a>

## PyVectorcall_Function

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 62 · prototype

```
vectorcallfunc PyVectorcall_Function(PyObject * callable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896248"></a>

## PyObject_Vectorcall

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 64 · prototype

```
PyObject * PyObject_Vectorcall(PyObject * callable,PyObject * const * args,size_t nargsf,PyObject * kwnames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896249"></a>

## PyObject_VectorcallDict

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 81 · prototype

```
PyObject * PyObject_VectorcallDict(PyObject * callable,PyObject * const * args,size_t nargsf,PyObject * kwargs)
```

Комментарий исходника

```
Same as PyObject_Vectorcall except that keyword arguments are passed as
dict, which may be NULL if there are no keyword arguments.
```

<a id="sym-1896250"></a>

## PyVectorcall_Call

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 89 · prototype

```
PyObject * PyVectorcall_Call(PyObject * callable,PyObject * tuple,PyObject * dict)
```

Комментарий исходника

```
Call "callable" (which must support vectorcall) with positional arguments
"tuple" and keyword arguments "dict". "dict" may also be NULL
```

<a id="sym-1896251"></a>

## _PyObject_FastCall

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 92 · prototype

```
PyObject * _PyObject_FastCall(PyObject * func,PyObject * const * args,Py_ssize_t nargs)
```

Комментарий исходника

```
Same as PyObject_Vectorcall(), except without keyword arguments
```

<a id="sym-1896252"></a>

## PyObject_CallOneArg

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 97 · prototype

```
PyObject * PyObject_CallOneArg(PyObject * func,PyObject * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896253"></a>

## PyObject_VectorcallMethod

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 99 · prototype

```
PyObject * PyObject_VectorcallMethod(PyObject * name,PyObject * const * args,size_t nargsf,PyObject * kwnames)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 107](symbols-1897.md#sym-1896254) · [строка 116](symbols-1897.md#sym-1896255) · [строка 148](symbols-1897.md#sym-1896260)

<a id="sym-1896254"></a>

## PyObject_CallMethodNoArgs

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 104 · function

```
PyObject * PyObject_CallMethodNoArgs(PyObject * self,PyObject * name)
```

AST · строки 104–108

```
106 Объявляет — size_t nargsf = 1 | PY_VECTORCALL_ARGUMENTS_OFFSET;
107 Возвращает PyObject_VectorcallMethod(name, &self, nargsf, _Py_NULL)
```

<a id="sym-1896255"></a>

## PyObject_CallMethodOneArg

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 111 · function

```
PyObject * PyObject_CallMethodOneArg(PyObject * self,PyObject * name,PyObject * arg)
```

AST · строки 111–117

```
113 Объявляет — PyObject *args[2] = {self, arg};
114 Объявляет — size_t nargsf = 2 | PY_VECTORCALL_ARGUMENTS_OFFSET;
115 Вызывает assert(arg != NULL)
116 Возвращает PyObject_VectorcallMethod(name, args, nargsf, _Py_NULL)
```

<a id="sym-1896256"></a>

## _PyObject_CallMethod

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 119 · prototype

```
PyObject * _PyObject_CallMethod(PyObject * obj,PyObject * name,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896257"></a>

## _PyObject_CallMethodId

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 125 · prototype

```
PyObject * _PyObject_CallMethodId(PyObject * obj,_Py_Identifier * name,const char * format,...)
```

Комментарий исходника

```
Like PyObject_CallMethod(), but expect a _Py_Identifier*
as the method name.
```

<a id="sym-1896258"></a>

## _PyObject_CallMethodId_SizeT

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 129 · prototype

```
PyObject * _PyObject_CallMethodId_SizeT(PyObject * obj,_Py_Identifier * name,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896259"></a>

## _PyObject_CallMethodIdObjArgs

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 134 · prototype

```
PyObject * _PyObject_CallMethodIdObjArgs(PyObject * obj,_Py_Identifier * name,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896260"></a>

## _PyObject_VectorcallMethodId

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 140 · function

```
PyObject * _PyObject_VectorcallMethodId(_Py_Identifier * name,PyObject * const * args,size_t nargsf,PyObject * kwnames)
```

AST · строки 140–149

```
144 Объявляет — PyObject *oname = _PyUnicode_FromId(name);
145 Если (!oname)
146   Возвращает _Py_NULL
148 Возвращает PyObject_VectorcallMethod(oname, args, nargsf, kwnames)
```

<a id="sym-1896261"></a>

## _PyObject_CallMethodIdNoArgs

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 152 · function

```
PyObject * _PyObject_CallMethodIdNoArgs(PyObject * self,_Py_Identifier * name)
```

AST · строки 152–156

```
154 Объявляет — size_t nargsf = 1 | PY_VECTORCALL_ARGUMENTS_OFFSET;
155 Возвращает _PyObject_VectorcallMethodId(name, &self, nargsf, _Py_NULL)
```

<a id="sym-1896262"></a>

## _PyObject_CallMethodIdOneArg

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 159 · function

```
PyObject * _PyObject_CallMethodIdOneArg(PyObject * self,_Py_Identifier * name,PyObject * arg)
```

AST · строки 159–165

```
161 Объявляет — PyObject *args[2] = {self, arg};
162 Объявляет — size_t nargsf = 2 | PY_VECTORCALL_ARGUMENTS_OFFSET;
163 Вызывает assert(arg != NULL)
164 Возвращает _PyObject_VectorcallMethodId(name, args, nargsf, _Py_NULL)
```

<a id="sym-1896263"></a>

## _PyObject_HasLen

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 167 · prototype

```
int _PyObject_HasLen(PyObject * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896264"></a>

## PyObject_LengthHint

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 172 · prototype

```
Py_ssize_t PyObject_LengthHint(PyObject * o,Py_ssize_t)
```

Комментарий исходника

```
Guess the size of object 'o' using len(o) or o.__length_hint__().
If neither of those return a non-negative value, then return the default
value.  If one of the calls fails, this function returns -1.
```

<a id="sym-1896265"></a>

## _PySequence_IterSearch

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 196 · prototype

```
Py_ssize_t _PySequence_IterSearch(PyObject * seq,PyObject * obj,int operation)
```

Комментарий исходника

```
Iterate over seq.

Result depends on the operation:

PY_ITERSEARCH_COUNT:  return # of times obj appears in seq; -1 if
error.
PY_ITERSEARCH_INDEX:  return 0-based index of first occurrence of
obj in seq; set ValueError and return -1 if none found;
also return -1 on error.
PY_ITERSEARCH_CONTAINS:  return 1 if obj in seq, else 0; -1 on
error.
```

<a id="sym-1896266"></a>

## _PyObject_RealIsInstance

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 201 · prototype

```
int _PyObject_RealIsInstance(PyObject * inst,PyObject * cls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896267"></a>

## _PyObject_RealIsSubclass

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 203 · prototype

```
int _PyObject_RealIsSubclass(PyObject * derived,PyObject * cls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896268"></a>

## _PySequence_BytesToCharpArray

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 205 · prototype

```
char * const * _PySequence_BytesToCharpArray(PyObject * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896269"></a>

## _Py_FreeCharPArray

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 207 · prototype

```
void _Py_FreeCharPArray(char * const array[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1896270"></a>

## _Py_add_one_to_index_F

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 210 · prototype

```
void _Py_add_one_to_index_F(int nd,Py_ssize_t * index,const Py_ssize_t * shape)
```

Комментарий исходника

```
For internal use by buffer API functions
```

<a id="sym-1896271"></a>

## _Py_add_one_to_index_C

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 212 · prototype

```
void _Py_add_one_to_index_C(int nd,Py_ssize_t * index,const Py_ssize_t * shape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896272"></a>

## _Py_convert_optional_to_ssize_t

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 216 · prototype

```
int _Py_convert_optional_to_ssize_t(PyObject *,void *)
```

Комментарий исходника

```
Convert Python int to Py_ssize_t. Do nothing if the argument is None.
```

<a id="sym-1896273"></a>

## _PyNumber_Index

Source/ThirdParty/Python3/Win64/include/cpython/abstract.h, строка 219 · prototype

```
PyObject * _PyNumber_Index(PyObject * o)
```

Комментарий исходника

```
Same as PyNumber_Index but can return an instance of a subclass of int.
```

<a id="sym-1896274"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/bytearrayobject.h, строка 14 · prototype

```
PyAPI_DATA(char)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1896275"></a>

## PyByteArray_AS_STRING

Source/ThirdParty/Python3/Win64/include/cpython/bytearrayobject.h, строка 20 · function

```
char * PyByteArray_AS_STRING(PyObject * op)
```

AST · строки 20–27

```
22 Объявляет — PyByteArrayObject *self = _PyByteArray_CAST(op);
23 Если (Py_SIZE(self))
24   Возвращает self->ob_start
26 Возвращает _PyByteArray_empty_string
```

<a id="sym-1896276"></a>

## PyByteArray_GET_SIZE

Source/ThirdParty/Python3/Win64/include/cpython/bytearrayobject.h, строка 32 · function

```
Py_ssize_t PyByteArray_GET_SIZE(PyObject * op)
```

AST · строки 32–35

```
33 Объявляет — PyByteArrayObject *self = _PyByteArray_CAST(op);
34 Возвращает Py_SIZE(self)
```

<a id="sym-1896277"></a>

## _PyBytes_Resize

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 17 · prototype

```
int _PyBytes_Resize(PyObject **,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896278"></a>

## _PyBytes_FormatEx

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 18 · prototype

```
PyObject * _PyBytes_FormatEx(const char * format,Py_ssize_t format_len,PyObject * args,int use_bytearray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896279"></a>

## _PyBytes_FromHex

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 23 · prototype

```
PyObject * _PyBytes_FromHex(PyObject * string,int use_bytearray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896280"></a>

## _PyBytes_DecodeEscape

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 28 · prototype

```
PyObject * _PyBytes_DecodeEscape(const char *,Py_ssize_t,const char *,const char **)
```

Комментарий исходника

```
Helper for PyBytes_DecodeEscape that detects invalid escape chars.
```

<a id="sym-1896281"></a>

## PyBytes_AS_STRING

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 35 · function

```
char * PyBytes_AS_STRING(PyObject * op)
```

AST · строки 35–38

```
37 Возвращает _PyBytes_CAST(op)->ob_sval
```

<a id="sym-1896282"></a>

## PyBytes_GET_SIZE

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 43 · function

```
Py_ssize_t PyBytes_GET_SIZE(PyObject * op)
```

AST · строки 43–46

```
44 Объявляет — PyBytesObject *self = _PyBytes_CAST(op);
45 Возвращает Py_SIZE(self)
```

<a id="sym-1896283"></a>

## _PyBytes_Join

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 53 · prototype

```
PyObject * _PyBytes_Join(PyObject * sep,PyObject * x)
```

Комментарий исходника

```
_PyBytes_Join(sep, x) is like sep.join(x).  sep must be PyBytesObject*,
x must be an iterable object.
```

<a id="sym-1896284"></a>

## _PyBytesWriter_Init

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 86 · prototype

```
void _PyBytesWriter_Init(_PyBytesWriter * writer)
```

Комментарий исходника

```
Initialize a bytes writer

By default, the overallocation is disabled. Set the overallocate attribute
to control the allocation of the buffer.
```

<a id="sym-1896285"></a>

## _PyBytesWriter_Finish

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 91 · prototype

```
PyObject * _PyBytesWriter_Finish(_PyBytesWriter * writer,void * str)
```

Комментарий исходника

```
Get the buffer content and reset the writer.
Return a bytes object, or a bytearray object if use_bytearray is non-zero.
Raise an exception and return NULL on error.
```

<a id="sym-1896286"></a>

## _PyBytesWriter_Dealloc

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 95 · prototype

```
void _PyBytesWriter_Dealloc(_PyBytesWriter * writer)
```

Комментарий исходника

```
Deallocate memory of a writer (clear its internal buffer).
```

<a id="sym-1896287"></a>

## _PyBytesWriter_Alloc

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 100 · prototype

```
void * _PyBytesWriter_Alloc(_PyBytesWriter * writer,Py_ssize_t size)
```

Комментарий исходника

```
Allocate the buffer to write size bytes.
Return the pointer to the beginning of buffer data.
Raise an exception and return NULL on error.
```

<a id="sym-1896288"></a>

## _PyBytesWriter_Prepare

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 109 · prototype

```
void * _PyBytesWriter_Prepare(_PyBytesWriter * writer,void * str,Py_ssize_t size)
```

Комментарий исходника

```
Ensure that the buffer is large enough to write *size* bytes.
Add size to the writer minimum size (min_size attribute).

str is the current pointer inside the buffer.
Return the updated current pointer inside the buffer.
Raise an exception and return NULL on error.
```

<a id="sym-1896289"></a>

## _PyBytesWriter_Resize

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 124 · prototype

```
void * _PyBytesWriter_Resize(_PyBytesWriter * writer,void * str,Py_ssize_t size)
```

Комментарий исходника

```
Resize the buffer to make it larger.
The new buffer may be larger than size bytes because of overallocation.
Return the updated current pointer inside the buffer.
Raise an exception and return NULL on error.

Note: size must be greater than the number of allocated bytes in the writer.

This function doesn't use the writer minimum size (min_size attribute).

See also _PyBytesWriter_Prepare().
```

<a id="sym-1896290"></a>

## _PyBytesWriter_WriteBytes

Source/ThirdParty/Python3/Win64/include/cpython/bytesobject.h, строка 130 · prototype

```
void * _PyBytesWriter_WriteBytes(_PyBytesWriter * writer,void * str,const void * bytes,Py_ssize_t size)
```

Комментарий исходника

```
Write bytes.
Raise an exception and return NULL on error.
```

<a id="sym-1896291"></a>

## PyCell_New

Source/ThirdParty/Python3/Win64/include/cpython/cellobject.h, строка 20 · prototype

```
PyObject * PyCell_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896292"></a>

## PyCell_Get

Source/ThirdParty/Python3/Win64/include/cpython/cellobject.h, строка 21 · prototype

```
PyObject * PyCell_Get(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896293"></a>

## PyCell_Set

Source/ThirdParty/Python3/Win64/include/cpython/cellobject.h, строка 22 · prototype

```
int PyCell_Set(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896294"></a>

## PyEval_SetProfile

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 5 · prototype

```
void PyEval_SetProfile(Py_tracefunc,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896295"></a>

## _PyEval_SetProfile

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 6 · prototype

```
int _PyEval_SetProfile(PyThreadState * tstate,Py_tracefunc func,PyObject * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896296"></a>

## PyEval_SetTrace

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 7 · prototype

```
void PyEval_SetTrace(Py_tracefunc,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896297"></a>

## _PyEval_SetTrace

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 8 · prototype

```
int _PyEval_SetTrace(PyThreadState * tstate,Py_tracefunc func,PyObject * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896298"></a>

## _PyEval_GetBuiltin

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 11 · prototype

```
PyObject * _PyEval_GetBuiltin(PyObject *)
```

Комментарий исходника

```
Helper to look up a builtin object
```

<a id="sym-1896299"></a>

## _PyEval_GetBuiltinId

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 12 · prototype

```
PyObject * _PyEval_GetBuiltinId(_Py_Identifier *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896300"></a>

## PyEval_MergeCompilerFlags

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 16 · prototype

```
int PyEval_MergeCompilerFlags(PyCompilerFlags * cf)
```

Комментарий исходника

```
Look at the current frame's (if any) code's co_flags, and turn on
the corresponding compiler flags in cf->cf_flags.  Return 1 if any
flag was set, else return 0.
```

<a id="sym-1896301"></a>

## _PyEval_EvalFrameDefault

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 18 · prototype

```
PyObject * _PyEval_EvalFrameDefault(PyThreadState * tstate,struct _PyInterpreterFrame * f,int exc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-1898.md#sym-1897095)

<a id="sym-1896302"></a>

## _PyEval_SetSwitchInterval

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 20 · prototype

```
void _PyEval_SetSwitchInterval(unsigned long microseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896303"></a>

## _PyEval_GetSwitchInterval

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 21 · prototype

```
unsigned long _PyEval_GetSwitchInterval(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896304"></a>

## _PyEval_RequestCodeExtraIndex

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 23 · prototype

```
Py_ssize_t _PyEval_RequestCodeExtraIndex(freefunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896305"></a>

## _PyEval_SliceIndex

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 25 · prototype

```
int _PyEval_SliceIndex(PyObject *,Py_ssize_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896306"></a>

## _PyEval_SliceIndexNotNone

Source/ThirdParty/Python3/Win64/include/cpython/ceval.h, строка 26 · prototype

```
int _PyEval_SliceIndexNotNone(PyObject *,Py_ssize_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896307"></a>

## PyMethod_New

Source/ThirdParty/Python3/Win64/include/cpython/classobject.h, строка 24 · prototype

```
PyObject * PyMethod_New(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896308"></a>

## PyMethod_Function

Source/ThirdParty/Python3/Win64/include/cpython/classobject.h, строка 26 · prototype

```
PyObject * PyMethod_Function(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896309"></a>

## PyMethod_Self

Source/ThirdParty/Python3/Win64/include/cpython/classobject.h, строка 27 · prototype

```
PyObject * PyMethod_Self(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896310"></a>

## PyInstanceMethod_New

Source/ThirdParty/Python3/Win64/include/cpython/classobject.h, строка 45 · prototype

```
PyObject * PyInstanceMethod_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896311"></a>

## PyInstanceMethod_Function

Source/ThirdParty/Python3/Win64/include/cpython/classobject.h, строка 46 · prototype

```
PyObject * PyInstanceMethod_Function(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896312"></a>

## PyCode_New

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 148 · prototype

```
PyCodeObject * PyCode_New(int,int,int,int,int,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,int,PyObject *,PyObject *)
```

Комментарий исходника

```
Public interface
```

<a id="sym-1896313"></a>

## PyCode_NewWithPosOnlyArgs

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 154 · prototype

```
PyCodeObject * PyCode_NewWithPosOnlyArgs(int,int,int,int,int,int,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,PyObject *,int,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896314"></a>

## PyCode_NewEmpty

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 163 · prototype

```
PyCodeObject * PyCode_NewEmpty(const char * filename,const char * funcname,int firstlineno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896315"></a>

## PyCode_Addr2Line

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 168 · prototype

```
int PyCode_Addr2Line(PyCodeObject *,int)
```

Комментарий исходника

```
Return the line number associated with the specified bytecode index
in this code object.  If you just need the line number of a frame,
use PyFrame_GetLineNumber() instead.
```

<a id="sym-1896316"></a>

## PyCode_Addr2Location

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 170 · prototype

```
int PyCode_Addr2Location(PyCodeObject *,int,int *,int *,int *,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896317"></a>

## _PyCode_CheckLineNumber

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 189 · prototype

```
int _PyCode_CheckLineNumber(int lasti,PyCodeAddressRange * bounds)
```

Комментарий исходника

```
Update *bounds to describe the first and one-past-the-last instructions in the
same line as lasti.  Return the number of that line.
```

<a id="sym-1896318"></a>

## _PyCode_ConstantKey

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 198 · prototype

```
PyObject * _PyCode_ConstantKey(PyObject * obj)
```

Комментарий исходника

```
Create a comparable key used to compare constants taking in account the
object type. It is used to make sure types are not coerced (e.g., float and
complex) _and_ to distinguish 0.0 from -0.0 e.g. on IEEE platforms

Return (type(obj), obj, ...): a tuple with variable size (at least 2 items)
depending on the type and the value. The type is the first item to not
compare bytes and str which can raise a BytesWarning exception.
```

<a id="sym-1896319"></a>

## PyCode_Optimize

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 200 · prototype

```
PyObject * PyCode_Optimize(PyObject * code,PyObject * consts,PyObject * names,PyObject * lnotab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896320"></a>

## _PyCode_GetExtra

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 204 · prototype

```
int _PyCode_GetExtra(PyObject * code,Py_ssize_t index,void ** extra)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896321"></a>

## _PyCode_SetExtra

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 206 · prototype

```
int _PyCode_SetExtra(PyObject * code,Py_ssize_t index,void * extra)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896322"></a>

## PyCode_GetCode

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 211 · prototype

```
PyObject * PyCode_GetCode(PyCodeObject * code)
```

Комментарий исходника

```
Equivalent to getattr(code, 'co_code') in Python.
Returns a strong reference to a bytes object.
```

<a id="sym-1896323"></a>

## PyCode_GetVarnames

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 213 · prototype

```
PyObject * PyCode_GetVarnames(PyCodeObject * code)
```

Комментарий исходника

```
Equivalent to getattr(code, 'co_varnames') in Python.
```

<a id="sym-1896324"></a>

## PyCode_GetCellvars

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 215 · prototype

```
PyObject * PyCode_GetCellvars(PyCodeObject * code)
```

Комментарий исходника

```
Equivalent to getattr(code, 'co_cellvars') in Python.
```

<a id="sym-1896325"></a>

## PyCode_GetFreevars

Source/ThirdParty/Python3/Win64/include/cpython/code.h, строка 217 · prototype

```
PyObject * PyCode_GetFreevars(PyCodeObject * code)
```

Комментарий исходника

```
Equivalent to getattr(code, 'co_freevars') in Python.
```

<a id="sym-1896326"></a>

## PyCompile_OpcodeStackEffect

Source/ThirdParty/Python3/Win64/include/cpython/compile.h, строка 53 · prototype

```
int PyCompile_OpcodeStackEffect(int opcode,int oparg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896327"></a>

## PyCompile_OpcodeStackEffectWithJump

Source/ThirdParty/Python3/Win64/include/cpython/compile.h, строка 54 · prototype

```
int PyCompile_OpcodeStackEffectWithJump(int opcode,int oparg,int jump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896328"></a>

## _Py_c_sum

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 12 · prototype

```
Py_complex _Py_c_sum(Py_complex,Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896329"></a>

## _Py_c_diff

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 13 · prototype

```
Py_complex _Py_c_diff(Py_complex,Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896330"></a>

## _Py_c_neg

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 14 · prototype

```
Py_complex _Py_c_neg(Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896331"></a>

## _Py_c_prod

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 15 · prototype

```
Py_complex _Py_c_prod(Py_complex,Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896332"></a>

## _Py_c_quot

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 16 · prototype

```
Py_complex _Py_c_quot(Py_complex,Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896333"></a>

## _Py_c_pow

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 17 · prototype

```
Py_complex _Py_c_pow(Py_complex,Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896334"></a>

## _Py_c_abs

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 18 · prototype

```
double _Py_c_abs(Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896335"></a>

## PyComplex_FromCComplex

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 31 · prototype

```
PyObject * PyComplex_FromCComplex(Py_complex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896336"></a>

## PyComplex_AsCComplex

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 33 · prototype

```
Py_complex PyComplex_AsCComplex(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896337"></a>

## _PyComplex_FormatAdvancedWriter

Source/ThirdParty/Python3/Win64/include/cpython/complexobject.h, строка 38 · prototype

```
int _PyComplex_FormatAdvancedWriter(_PyUnicodeWriter * writer,PyObject * obj,PyObject * format_spec,Py_ssize_t start,Py_ssize_t end)
```

Комментарий исходника

```
Format the object based on the format_spec, as defined in PEP 3101
(Advanced String Formatting).
```

<a id="sym-1896338"></a>

## PyContext_New

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 23 · prototype

```
PyObject * PyContext_New(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896339"></a>

## PyContext_Copy

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 24 · prototype

```
PyObject * PyContext_Copy(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896340"></a>

## PyContext_CopyCurrent

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 25 · prototype

```
PyObject * PyContext_CopyCurrent(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896341"></a>

## PyContext_Enter

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 27 · prototype

```
int PyContext_Enter(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896342"></a>

## PyContext_Exit

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 28 · prototype

```
int PyContext_Exit(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896343"></a>

## PyContextVar_New

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 35 · prototype

```
PyObject * PyContextVar_New(const char * name,PyObject * default_value)
```

Комментарий исходника

```
Create a new context variable.

default_value can be NULL.
```

<a id="sym-1896344"></a>

## PyContextVar_Get

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 54 · prototype

```
int PyContextVar_Get(PyObject * var,PyObject * default_value,PyObject ** value)
```

Комментарий исходника

```
Get a value for the variable.

Returns -1 if an error occurred during lookup.

Returns 0 if value either was or was not found.

If value was found, *value will point to it.
If not, it will point to:

- default_value, if not NULL;
- the default value of "var", if not NULL;
- NULL.

'*value' will be a new ref, if not NULL.
```

<a id="sym-1896345"></a>

## PyContextVar_Set

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 61 · prototype

```
PyObject * PyContextVar_Set(PyObject * var,PyObject * value)
```

Комментарий исходника

```
Set a new value for the variable.
Returns NULL if an error occurs.
```

<a id="sym-1896346"></a>

## PyContextVar_Reset

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 67 · prototype

```
int PyContextVar_Reset(PyObject * var,PyObject * token)
```

Комментарий исходника

```
Reset a variable to its previous value.
Returns 0 on success, -1 on error.
```

<a id="sym-1896347"></a>

## _PyContext_NewHamtForTests

Source/ThirdParty/Python3/Win64/include/cpython/context.h, строка 71 · prototype

```
PyObject * _PyContext_NewHamtForTests(void)
```

Комментарий исходника

```
This method is exposed only for CPython tests. Don not use it.
```

<a id="sym-1896348"></a>

## PyDescr_NewWrapper

Source/ThirdParty/Python3/Win64/include/cpython/descrobject.h, строка 62 · prototype

```
PyObject * PyDescr_NewWrapper(PyTypeObject *,struct wrapperbase *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896349"></a>

## PyDescr_IsData

Source/ThirdParty/Python3/Win64/include/cpython/descrobject.h, строка 64 · prototype

```
int PyDescr_IsData(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896350"></a>

## _PyDict_GetItem_KnownHash

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 31 · prototype

```
PyObject * _PyDict_GetItem_KnownHash(PyObject * mp,PyObject * key,Py_hash_t hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896351"></a>

## _PyDict_GetItemWithError

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 33 · prototype

```
PyObject * _PyDict_GetItemWithError(PyObject * dp,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896352"></a>

## _PyDict_GetItemIdWithError

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 34 · prototype

```
PyObject * _PyDict_GetItemIdWithError(PyObject * dp,_Py_Identifier * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896353"></a>

## _PyDict_GetItemStringWithError

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 36 · prototype

```
PyObject * _PyDict_GetItemStringWithError(PyObject *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896354"></a>

## PyDict_SetDefault

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 37 · prototype

```
PyObject * PyDict_SetDefault(PyObject * mp,PyObject * key,PyObject * defaultobj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896355"></a>

## _PyDict_SetItem_KnownHash

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 39 · prototype

```
int _PyDict_SetItem_KnownHash(PyObject * mp,PyObject * key,PyObject * item,Py_hash_t hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896356"></a>

## _PyDict_DelItem_KnownHash

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 41 · prototype

```
int _PyDict_DelItem_KnownHash(PyObject * mp,PyObject * key,Py_hash_t hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896357"></a>

## _PyDict_DelItemIf

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 43 · prototype

```
int _PyDict_DelItemIf(PyObject * mp,PyObject * key,int (* predicate)(PyObject * value))
```

Реализация для этой записи пока не установлена.

<a id="sym-1896358"></a>

## _PyDict_Next

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 45 · prototype

```
int _PyDict_Next(PyObject * mp,Py_ssize_t * pos,PyObject ** key,PyObject ** value,Py_hash_t * hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896359"></a>

## _PyDict_Contains_KnownHash

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 50 · prototype

```
int _PyDict_Contains_KnownHash(PyObject *,PyObject *,Py_hash_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896360"></a>

## _PyDict_ContainsId

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 51 · prototype

```
int _PyDict_ContainsId(PyObject *,_Py_Identifier *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896361"></a>

## _PyDict_NewPresized

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 52 · prototype

```
PyObject * _PyDict_NewPresized(Py_ssize_t minused)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896362"></a>

## _PyDict_MaybeUntrack

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 53 · prototype

```
void _PyDict_MaybeUntrack(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896363"></a>

## _PyDict_HasOnlyStringKeys

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 54 · prototype

```
int _PyDict_HasOnlyStringKeys(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896364"></a>

## _PyDict_SizeOf

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 55 · prototype

```
Py_ssize_t _PyDict_SizeOf(PyDictObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896365"></a>

## _PyDict_Pop

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 56 · prototype

```
PyObject * _PyDict_Pop(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896366"></a>

## _PyDict_MergeEx

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 64 · prototype

```
int _PyDict_MergeEx(PyObject * mp,PyObject * other,int override)
```

Комментарий исходника

```
Like PyDict_Merge, but override can be 0, 1 or 2.  If override is 0,
the first occurrence of a key wins, if override is 1, the last occurrence
of a key wins, if override is 2, a KeyError with conflicting key as
argument is raised.
```

<a id="sym-1896367"></a>

## _PyDict_SetItemId

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 65 · prototype

```
int _PyDict_SetItemId(PyObject * dp,_Py_Identifier * key,PyObject * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896368"></a>

## _PyDict_DelItemId

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 67 · prototype

```
int _PyDict_DelItemId(PyObject * mp,_Py_Identifier * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896369"></a>

## _PyDict_DebugMallocStats

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 68 · prototype

```
void _PyDict_DebugMallocStats(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896370"></a>

## _PyDictView_New

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 77 · prototype

```
PyObject * _PyDictView_New(PyObject *,PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896371"></a>

## _PyDictView_Intersect

Source/ThirdParty/Python3/Win64/include/cpython/dictobject.h, строка 78 · prototype

```
PyObject * _PyDictView_Intersect(PyObject * self,PyObject * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896372"></a>

## Py_UniversalNewlineFgets

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 5 · prototype

```
char * Py_UniversalNewlineFgets(char *,int,FILE *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896373"></a>

## _Py_UniversalNewlineFgetsWithSize

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 6 · prototype

```
char * _Py_UniversalNewlineFgetsWithSize(char *,int,FILE *,PyObject *,size_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896374"></a>

## PyFile_NewStdPrinter

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 10 · prototype

```
PyObject * PyFile_NewStdPrinter(int)
```

Комментарий исходника

```
The std printer acts as a preliminary sys.stderr until the new io
infrastructure is in place.
```

<a id="sym-1896375"></a>

## PyFile_OpenCode

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 15 · prototype

```
PyObject * PyFile_OpenCode(const char * utf8path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896376"></a>

## PyFile_OpenCodeObject

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 16 · prototype

```
PyObject * PyFile_OpenCodeObject(PyObject * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896377"></a>

## PyFile_SetOpenCodeHook

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 17 · prototype

```
int PyFile_SetOpenCodeHook(Py_OpenCodeHookFunction hook,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896378"></a>

## _PyLong_FileDescriptor_Converter

Source/ThirdParty/Python3/Win64/include/cpython/fileobject.h, строка 19 · prototype

```
int _PyLong_FileDescriptor_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896379"></a>

## _Py_fopen_obj

Source/ThirdParty/Python3/Win64/include/cpython/fileutils.h, строка 6 · prototype

```
FILE * _Py_fopen_obj(PyObject * path,const char * mode)
```

Комментарий исходника

```
Used by _testcapi which must not use the internal C API
```

<a id="sym-1896380"></a>

## PyFloat_Pack2

Source/ThirdParty/Python3/Win64/include/cpython/floatobject.h, строка 15 · prototype

```
int PyFloat_Pack2(double x,char * p,int le)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896381"></a>

## PyFloat_Pack4

Source/ThirdParty/Python3/Win64/include/cpython/floatobject.h, строка 16 · prototype

```
int PyFloat_Pack4(double x,char * p,int le)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896382"></a>

## PyFloat_Pack8

Source/ThirdParty/Python3/Win64/include/cpython/floatobject.h, строка 17 · prototype

```
int PyFloat_Pack8(double x,char * p,int le)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896383"></a>

## PyFloat_Unpack2

Source/ThirdParty/Python3/Win64/include/cpython/floatobject.h, строка 19 · prototype

```
double PyFloat_Unpack2(const char * p,int le)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896384"></a>

## PyFloat_Unpack4

Source/ThirdParty/Python3/Win64/include/cpython/floatobject.h, строка 20 · prototype

```
double PyFloat_Unpack4(const char * p,int le)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896385"></a>

## PyFloat_Unpack8

Source/ThirdParty/Python3/Win64/include/cpython/floatobject.h, строка 21 · prototype

```
double PyFloat_Unpack8(const char * p,int le)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896386"></a>

## PyFrame_New

Source/ThirdParty/Python3/Win64/include/cpython/frameobject.h, строка 9 · prototype

```
PyFrameObject * PyFrame_New(PyThreadState *,PyCodeObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896387"></a>

## PyFrame_LocalsToFast

Source/ThirdParty/Python3/Win64/include/cpython/frameobject.h, строка 16 · prototype

```
void PyFrame_LocalsToFast(PyFrameObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896388"></a>

## _PyFrame_IsEntryFrame

Source/ThirdParty/Python3/Win64/include/cpython/frameobject.h, строка 26 · prototype

```
int _PyFrame_IsEntryFrame(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896389"></a>

## PyFrame_FastToLocalsWithError

Source/ThirdParty/Python3/Win64/include/cpython/frameobject.h, строка 28 · prototype

```
int PyFrame_FastToLocalsWithError(PyFrameObject * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896390"></a>

## PyFrame_FastToLocals

Source/ThirdParty/Python3/Win64/include/cpython/frameobject.h, строка 29 · prototype

```
void PyFrame_FastToLocals(PyFrameObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896391"></a>

## __anon80ee0fca0208::COMMON_FIELDS

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 38 · prototype

```
PyObject_HEAD __anon80ee0fca0208::COMMON_FIELDS(func_)
```

[Одноимённые определения макроса](macros.md#macro-188)

<a id="sym-1896392"></a>

## PyFunction_New

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 65 · prototype

```
PyObject * PyFunction_New(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896393"></a>

## PyFunction_NewWithQualName

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 66 · prototype

```
PyObject * PyFunction_NewWithQualName(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896394"></a>

## PyFunction_GetCode

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 67 · prototype

```
PyObject * PyFunction_GetCode(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896395"></a>

## PyFunction_GetGlobals

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 68 · prototype

```
PyObject * PyFunction_GetGlobals(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896396"></a>

## PyFunction_GetModule

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 69 · prototype

```
PyObject * PyFunction_GetModule(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896397"></a>

## PyFunction_GetDefaults

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 70 · prototype

```
PyObject * PyFunction_GetDefaults(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896398"></a>

## PyFunction_SetDefaults

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 71 · prototype

```
int PyFunction_SetDefaults(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896399"></a>

## PyFunction_GetKwDefaults

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 72 · prototype

```
PyObject * PyFunction_GetKwDefaults(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896400"></a>

## PyFunction_SetKwDefaults

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 73 · prototype

```
int PyFunction_SetKwDefaults(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896401"></a>

## PyFunction_GetClosure

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 74 · prototype

```
PyObject * PyFunction_GetClosure(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896402"></a>

## PyFunction_SetClosure

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 75 · prototype

```
int PyFunction_SetClosure(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896403"></a>

## PyFunction_GetAnnotations

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 76 · prototype

```
PyObject * PyFunction_GetAnnotations(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896404"></a>

## PyFunction_SetAnnotations

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 77 · prototype

```
int PyFunction_SetAnnotations(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896405"></a>

## _PyFunction_Vectorcall

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 79 · prototype

```
PyObject * _PyFunction_Vectorcall(PyObject * func,PyObject * const * stack,size_t nargsf,PyObject * kwnames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896406"></a>

## PyClassMethod_New

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 106 · prototype

```
PyObject * PyClassMethod_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896407"></a>

## PyStaticMethod_New

Source/ThirdParty/Python3/Win64/include/cpython/funcobject.h, строка 107 · prototype

```
PyObject * PyStaticMethod_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896408"></a>

## PyGen_New

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 43 · prototype

```
PyObject * PyGen_New(PyFrameObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896409"></a>

## PyGen_NewWithQualName

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 44 · prototype

```
PyObject * PyGen_NewWithQualName(PyFrameObject *,PyObject * name,PyObject * qualname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896410"></a>

## _PyGen_SetStopIterationValue

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 46 · prototype

```
int _PyGen_SetStopIterationValue(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896411"></a>

## _PyGen_FetchStopIterationValue

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 47 · prototype

```
int _PyGen_FetchStopIterationValue(PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896412"></a>

## _PyGen_Finalize

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 48 · prototype

```
void _PyGen_Finalize(PyObject * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896413"></a>

## PyCoro_New

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 61 · prototype

```
PyObject * PyCoro_New(PyFrameObject *,PyObject * name,PyObject * qualname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896414"></a>

## PyAsyncGen_New

Source/ThirdParty/Python3/Win64/include/cpython/genobject.h, строка 76 · prototype

```
PyObject * PyAsyncGen_New(PyFrameObject *,PyObject * name,PyObject * qualname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896415"></a>

## PyInit__imp

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 5 · prototype

```
PyMODINIT_FUNC PyInit__imp(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896416"></a>

## _PyImport_IsInitialized

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 7 · prototype

```
int _PyImport_IsInitialized(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896417"></a>

## _PyImport_GetModuleId

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 9 · prototype

```
PyObject * _PyImport_GetModuleId(_Py_Identifier * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896418"></a>

## _PyImport_SetModule

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 10 · prototype

```
int _PyImport_SetModule(PyObject * name,PyObject * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896419"></a>

## _PyImport_SetModuleString

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 11 · prototype

```
int _PyImport_SetModuleString(const char * name,PyObject * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896420"></a>

## _PyImport_AcquireLock

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 13 · prototype

```
void _PyImport_AcquireLock(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896421"></a>

## _PyImport_ReleaseLock

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 14 · prototype

```
int _PyImport_ReleaseLock(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896422"></a>

## _PyImport_FixupBuiltin

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 16 · prototype

```
int _PyImport_FixupBuiltin(PyObject * mod,const char * name,PyObject * modules)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896423"></a>

## _PyImport_FixupExtensionObject

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 21 · prototype

```
int _PyImport_FixupExtensionObject(PyObject *,PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896424"></a>

## PyImport_ExtendInittab

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 29 · prototype

```
int PyImport_ExtendInittab(struct _inittab * newtab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896425"></a>

## _PyImport_GetModuleAttr

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 44 · prototype

```
PyObject * _PyImport_GetModuleAttr(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896426"></a>

## _PyImport_GetModuleAttrString

Source/ThirdParty/Python3/Win64/include/cpython/import.h, строка 45 · prototype

```
PyObject * _PyImport_GetModuleAttrString(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896427"></a>

## PyStatus_Ok

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 21 · prototype

```
PyStatus PyStatus_Ok(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896428"></a>

## PyStatus_Error

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 22 · prototype

```
PyStatus PyStatus_Error(const char * err_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896429"></a>

## PyStatus_NoMemory

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 23 · prototype

```
PyStatus PyStatus_NoMemory(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896430"></a>

## PyStatus_Exit

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 24 · prototype

```
PyStatus PyStatus_Exit(int exitcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896431"></a>

## PyStatus_IsError

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 25 · prototype

```
int PyStatus_IsError(PyStatus err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896432"></a>

## PyStatus_IsExit

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 26 · prototype

```
int PyStatus_IsExit(PyStatus err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896433"></a>

## PyStatus_Exception

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 27 · prototype

```
int PyStatus_Exception(PyStatus err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896434"></a>

## PyWideStringList_Append

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 38 · prototype

```
PyStatus PyWideStringList_Append(PyWideStringList * list,const wchar_t * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896435"></a>

## PyWideStringList_Insert

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 40 · prototype

```
PyStatus PyWideStringList_Insert(PyWideStringList * list,Py_ssize_t index,const wchar_t * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896436"></a>

## PyPreConfig_InitPythonConfig

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 127 · prototype

```
void PyPreConfig_InitPythonConfig(PyPreConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896437"></a>

## PyPreConfig_InitIsolatedConfig

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 128 · prototype

```
void PyPreConfig_InitIsolatedConfig(PyPreConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896438"></a>

## PyConfig_InitPythonConfig

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 222 · prototype

```
void PyConfig_InitPythonConfig(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896439"></a>

## PyConfig_InitIsolatedConfig

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 223 · prototype

```
void PyConfig_InitIsolatedConfig(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896440"></a>

## PyConfig_Clear

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 224 · prototype

```
void PyConfig_Clear(PyConfig *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896441"></a>

## PyConfig_SetString

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 225 · prototype

```
PyStatus PyConfig_SetString(PyConfig * config,wchar_t ** config_str,const wchar_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896442"></a>

## PyConfig_SetBytesString

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 229 · prototype

```
PyStatus PyConfig_SetBytesString(PyConfig * config,wchar_t ** config_str,const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896443"></a>

## PyConfig_Read

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 233 · prototype

```
PyStatus PyConfig_Read(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896444"></a>

## PyConfig_SetBytesArgv

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 234 · prototype

```
PyStatus PyConfig_SetBytesArgv(PyConfig * config,Py_ssize_t argc,char * const * argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896445"></a>

## PyConfig_SetArgv

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 238 · prototype

```
PyStatus PyConfig_SetArgv(PyConfig * config,Py_ssize_t argc,wchar_t * const * argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896446"></a>

## PyConfig_SetWideStringList

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 241 · prototype

```
PyStatus PyConfig_SetWideStringList(PyConfig * config,PyWideStringList * list,Py_ssize_t length,wchar_t ** items)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896447"></a>

## Py_GetArgcArgv

Source/ThirdParty/Python3/Win64/include/cpython/initconfig.h, строка 251 · prototype

```
void Py_GetArgcArgv(int * argc,wchar_t *** argv)
```

Комментарий исходника

```
Get the original command line arguments, before Python modified them.

See also PyConfig.orig_argv.
```

<a id="sym-1896448"></a>

## _PyList_Extend

Source/ThirdParty/Python3/Win64/include/cpython/listobject.h, строка 24 · prototype

```
PyObject * _PyList_Extend(PyListObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896449"></a>

## _PyList_DebugMallocStats

Source/ThirdParty/Python3/Win64/include/cpython/listobject.h, строка 25 · prototype

```
void _PyList_DebugMallocStats(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896450"></a>

## PyList_GET_SIZE

Source/ThirdParty/Python3/Win64/include/cpython/listobject.h, строка 33 · function

```
Py_ssize_t PyList_GET_SIZE(PyObject * op)
```

AST · строки 33–36

```
34 Объявляет — PyListObject *list = _PyList_CAST(op);
35 Возвращает Py_SIZE(list)
```

<a id="sym-1896451"></a>

## PyList_SET_ITEM

Source/ThirdParty/Python3/Win64/include/cpython/listobject.h, строка 44 · function

```
void PyList_SET_ITEM(PyObject * op,Py_ssize_t index,PyObject * value)
```

AST · строки 44–47

```
45 Объявляет — PyListObject *list = _PyList_CAST(op);
46 Записывает в list->ob_item[index] значение value
```

<a id="sym-1896452"></a>

## _PyLong_New

Source/ThirdParty/Python3/Win64/include/cpython/longintrepr.h, строка 87 · prototype

```
PyLongObject * _PyLong_New(Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896453"></a>

## _PyLong_Copy

Source/ThirdParty/Python3/Win64/include/cpython/longintrepr.h, строка 90 · prototype

```
PyObject * _PyLong_Copy(PyLongObject * src)
```

Комментарий исходника

```
Return a copy of src.
```

<a id="sym-1896454"></a>

## _PyLong_AsInt

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 5 · prototype

```
int _PyLong_AsInt(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896455"></a>

## _PyLong_UnsignedShort_Converter

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 7 · prototype

```
int _PyLong_UnsignedShort_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896456"></a>

## _PyLong_UnsignedInt_Converter

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 8 · prototype

```
int _PyLong_UnsignedInt_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896457"></a>

## _PyLong_UnsignedLong_Converter

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 9 · prototype

```
int _PyLong_UnsignedLong_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896458"></a>

## _PyLong_UnsignedLongLong_Converter

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 10 · prototype

```
int _PyLong_UnsignedLongLong_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896459"></a>

## _PyLong_Size_t_Converter

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 11 · prototype

```
int _PyLong_Size_t_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896460"></a>

## _PyLong_Frexp

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 19 · prototype

```
double _PyLong_Frexp(PyLongObject * a,Py_ssize_t * e)
```

Комментарий исходника

```
_PyLong_Frexp returns a double x and an exponent e such that the
true value is approximately equal to x * 2**e.  e is >= 0.  x is
0.0 if and only if the input is 0 (in which case, e and x are both
zeroes); otherwise, 0.5 <= abs(x) < 1.0.  On overflow, which is
possible if the number of bits doesn't fit into a Py_ssize_t, sets
OverflowError and returns -1.0 for x, 0 for e.
```

<a id="sym-1896461"></a>

## PyLong_FromUnicodeObject

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 21 · prototype

```
PyObject * PyLong_FromUnicodeObject(PyObject * u,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896462"></a>

## _PyLong_FromBytes

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 22 · prototype

```
PyObject * _PyLong_FromBytes(const char *,Py_ssize_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896463"></a>

## _PyLong_Sign

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 28 · prototype

```
int _PyLong_Sign(PyObject * v)
```

Комментарий исходника

```
_PyLong_Sign.  Return 0 if v is 0, -1 if v < 0, +1 if v > 0.
v must not be NULL, and must be a normalized long.
There are no error cases.
```

<a id="sym-1896464"></a>

## _PyLong_NumBits

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 37 · prototype

```
size_t _PyLong_NumBits(PyObject * v)
```

Комментарий исходника

```
_PyLong_NumBits.  Return the number of bits needed to represent the
absolute value of a long.  For example, this returns 1 for 1 and -1, 2
for 2 and -2, and 2 for 3 and -3.  It returns 0 for 0.
v must not be NULL, and must be a normalized long.
(size_t)-1 is returned and OverflowError set if the true result doesn't
fit in a size_t.
```

<a id="sym-1896465"></a>

## _PyLong_DivmodNear

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 45 · prototype

```
PyObject * _PyLong_DivmodNear(PyObject *,PyObject *)
```

Комментарий исходника

```
_PyLong_DivmodNear.  Given integers a and b, compute the nearest
integer q to the exact quotient a / b, rounding to the nearest even integer
in the case of a tie.  Return (q, r), where r = a - q*b.  The remainder r
will satisfy abs(r) <= abs(b)/2, with equality possible only if q is
even.
```

<a id="sym-1896466"></a>

## _PyLong_FromByteArray

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 60 · prototype

```
PyObject * _PyLong_FromByteArray(const unsigned char * bytes,size_t n,int little_endian,int is_signed)
```

Комментарий исходника

```
_PyLong_FromByteArray:  View the n unsigned bytes as a binary integer in
base 256, and return a Python int with the same numeric value.
If n is 0, the integer is 0.  Else:
If little_endian is 1/true, bytes[n-1] is the MSB and bytes[0] the LSB;
else (little_endian is 0/false) bytes[0] is the MSB and bytes[n-1] the
LSB.
If is_signed is 0/false, view the bytes as a non-negative integer.
If is_signed is 1/true, view the bytes as a 2's-complement integer,
non-negative if bit 0x80 of the MSB is clear, negative if set.
Error returns:
+ Return NULL with the appropriate exception set if there's not
enough memory to create the Python int.
```

<a id="sym-1896467"></a>

## _PyLong_AsByteArray

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 83 · prototype

```
int _PyLong_AsByteArray(PyLongObject * v,unsigned char * bytes,size_t n,int little_endian,int is_signed)
```

Комментарий исходника

```
_PyLong_AsByteArray: Convert the least-significant 8*n bits of long
v to a base-256 integer, stored in array bytes.  Normally return 0,
return -1 on error.
If little_endian is 1/true, store the MSB at bytes[n-1] and the LSB at
bytes[0]; else (little_endian is 0/false) store the MSB at bytes[0] and
the LSB at bytes[n-1].
If is_signed is 0/false, it's an error if v < 0; else (v >= 0) n bytes
are filled and there's nothing special about bit 0x80 of the MSB.
If is_signed is 1/true, bytes is filled with the 2's-complement
representation of v's value.  Bit 0x80 of the MSB is the sign bit.
Error returns (-1):
+ is_signed is 0 and v < 0.  TypeError is set in this case, and bytes
isn't altered.
+ n isn't big enough to hold the full mathematical value of v.  For
example, if is_signed is 0 and there are more digits in the v than
fit in n; or if is_signed is 1, v < 0, and n is just 1 bit shy of
being large enough to hold a sign bit.  OverflowError is set in this
case, but bytes holds the least-significant n bytes of the true value.
```

<a id="sym-1896468"></a>

## _PyLong_Format

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 89 · prototype

```
PyObject * _PyLong_Format(PyObject * obj,int base)
```

Комментарий исходника

```
_PyLong_Format: Convert the long to a string object with given base,
appending a base prefix of 0[box] if base is 2, 8 or 16.
```

<a id="sym-1896469"></a>

## _PyLong_GCD

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 92 · prototype

```
PyObject * _PyLong_GCD(PyObject *,PyObject *)
```

Комментарий исходника

```
For use by the gcd function in mathmodule.c
```

<a id="sym-1896470"></a>

## _PyLong_Rshift

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 94 · prototype

```
PyObject * _PyLong_Rshift(PyObject *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896471"></a>

## _PyLong_Lshift

Source/ThirdParty/Python3/Win64/include/cpython/longobject.h, строка 95 · prototype

```
PyObject * _PyLong_Lshift(PyObject *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896472"></a>

## PyCFunction_GET_FUNCTION

Source/ThirdParty/Python3/Win64/include/cpython/methodobject.h, строка 40 · function

```
PyCFunction PyCFunction_GET_FUNCTION(PyObject * func)
```

AST · строки 40–42

```
41 Возвращает _PyCFunctionObject_CAST(func)->m_ml->ml_meth
```

<a id="sym-1896473"></a>

## PyCFunction_GET_SELF

Source/ThirdParty/Python3/Win64/include/cpython/methodobject.h, строка 47 · function

```
PyObject * PyCFunction_GET_SELF(PyObject * func_obj)
```

AST · строки 47–53

```
48 Объявляет — PyCFunctionObject *func = _PyCFunctionObject_CAST(func_obj);
49 Если (func->m_ml->ml_flags & METH_STATIC)
50   Возвращает _Py_NULL
52 Возвращает func->m_self
```

<a id="sym-1896474"></a>

## PyCFunction_GET_FLAGS

Source/ThirdParty/Python3/Win64/include/cpython/methodobject.h, строка 58 · function

```
int PyCFunction_GET_FLAGS(PyObject * func)
```

AST · строки 58–60

```
59 Возвращает _PyCFunctionObject_CAST(func)->m_ml->ml_flags
```

<a id="sym-1896475"></a>

## PyCFunction_GET_CLASS

Source/ThirdParty/Python3/Win64/include/cpython/methodobject.h, строка 65 · function

```
PyTypeObject * PyCFunction_GET_CLASS(PyObject * func_obj)
```

AST · строки 65–71

```
66 Объявляет — PyCFunctionObject *func = _PyCFunctionObject_CAST(func_obj);
67 Если (func->m_ml->ml_flags & METH_METHOD)
68   Возвращает _PyCMethodObject_CAST(func)->mm_class
70 Возвращает _Py_NULL
```

<a id="sym-1896476"></a>

## _Py_VaBuildValue_SizeT

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 10 · prototype

```
PyObject * _Py_VaBuildValue_SizeT(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896477"></a>

## _Py_VaBuildStack_SizeT

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 11 · prototype

```
PyObject ** _Py_VaBuildStack_SizeT(PyObject ** small_stack,Py_ssize_t small_stack_len,const char * format,va_list va,Py_ssize_t * p_nargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896478"></a>

## _PyArg_UnpackStack

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 19 · prototype

```
int _PyArg_UnpackStack(PyObject * const * args,Py_ssize_t nargs,const char * name,Py_ssize_t min,Py_ssize_t max,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896479"></a>

## _PyArg_NoKeywords

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 27 · prototype

```
int _PyArg_NoKeywords(const char * funcname,PyObject * kwargs)
```

[Одноимённые определения макроса](macros.md#macro-2082)

<a id="sym-1896480"></a>

## _PyArg_NoKwnames

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 28 · prototype

```
int _PyArg_NoKwnames(const char * funcname,PyObject * kwnames)
```

[Одноимённые определения макроса](macros.md#macro-2083)

<a id="sym-1896481"></a>

## _PyArg_NoPositional

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 29 · prototype

```
int _PyArg_NoPositional(const char * funcname,PyObject * args)
```

[Одноимённые определения макроса](macros.md#macro-2084)

<a id="sym-1896482"></a>

## _PyArg_BadArgument

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 37 · prototype

```
void _PyArg_BadArgument(const char *,const char *,const char *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896483"></a>

## _PyArg_CheckPositional

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 38 · prototype

```
int _PyArg_CheckPositional(const char *,Py_ssize_t,Py_ssize_t,Py_ssize_t)
```

[Одноимённые определения макроса](macros.md#macro-2081)

<a id="sym-1896484"></a>

## _Py_VaBuildStack

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 44 · prototype

```
PyObject ** _Py_VaBuildStack(PyObject ** small_stack,Py_ssize_t small_stack_len,const char * format,va_list va,Py_ssize_t * p_nargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896485"></a>

## _PyArg_ParseTupleAndKeywordsFast

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 70 · prototype

```
int _PyArg_ParseTupleAndKeywordsFast(PyObject *,PyObject *,struct _PyArg_Parser *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896486"></a>

## _PyArg_ParseStack

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 72 · prototype

```
int _PyArg_ParseStack(PyObject * const * args,Py_ssize_t nargs,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896487"></a>

## _PyArg_ParseStackAndKeywords

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 77 · prototype

```
int _PyArg_ParseStackAndKeywords(PyObject * const * args,Py_ssize_t nargs,PyObject * kwnames,struct _PyArg_Parser *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896488"></a>

## _PyArg_VaParseTupleAndKeywordsFast

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 83 · prototype

```
int _PyArg_VaParseTupleAndKeywordsFast(PyObject *,PyObject *,struct _PyArg_Parser *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896489"></a>

## _PyArg_UnpackKeywords

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 85 · prototype

```
PyObject * const * _PyArg_UnpackKeywords(PyObject * const * args,Py_ssize_t nargs,PyObject * kwargs,PyObject * kwnames,struct _PyArg_Parser * parser,int minpos,int maxpos,int minkw,PyObject ** buf)
```

[Одноимённые определения макроса](macros.md#macro-2085)

<a id="sym-1896490"></a>

## _PyArg_UnpackKeywordsWithVararg

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 92 · prototype

```
PyObject * const * _PyArg_UnpackKeywordsWithVararg(PyObject * const * args,Py_ssize_t nargs,PyObject * kwargs,PyObject * kwnames,struct _PyArg_Parser * parser,int minpos,int maxpos,int minkw,int vararg,PyObject ** buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896491"></a>

## _PyModule_CreateInitialized

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 105 · prototype

```
PyObject * _PyModule_CreateInitialized(PyModuleDef *,int apiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896492"></a>

## _PyModule_Add

Source/ThirdParty/Python3/Win64/include/cpython/modsupport.h, строка 106 · prototype

```
int _PyModule_Add(PyObject *,const char *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896493"></a>

## _Py_NewReference

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 5 · prototype

```
void _Py_NewReference(PyObject * op)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 96](symbols-1898.md#sym-1897383)

<a id="sym-1896494"></a>

## _Py_ForgetReference

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 9 · prototype

```
void _Py_ForgetReference(PyObject *)
```

Комментарий исходника

```
Py_TRACE_REFS is such major surgery that we call external routines.
```

<a id="sym-1896495"></a>

## _Py_GetRefTotal

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 13 · prototype

```
Py_ssize_t _Py_GetRefTotal(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896496"></a>

## _PyType_Name

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 261 · prototype

```
const char * _PyType_Name(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896497"></a>

## _PyType_Lookup

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 262 · prototype

```
PyObject * _PyType_Lookup(PyTypeObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896498"></a>

## _PyType_LookupId

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 263 · prototype

```
PyObject * _PyType_LookupId(PyTypeObject *,_Py_Identifier *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896499"></a>

## _PyObject_LookupSpecialId

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 264 · prototype

```
PyObject * _PyObject_LookupSpecialId(PyObject *,_Py_Identifier *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896500"></a>

## _PyType_CalculateMetaclass

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 270 · prototype

```
PyTypeObject * _PyType_CalculateMetaclass(PyTypeObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896501"></a>

## _PyType_GetDocFromInternalDoc

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 271 · prototype

```
PyObject * _PyType_GetDocFromInternalDoc(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896502"></a>

## _PyType_GetTextSignatureFromInternalDoc

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 272 · prototype

```
PyObject * _PyType_GetTextSignatureFromInternalDoc(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896503"></a>

## PyType_GetModuleByDef

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 273 · prototype

```
PyObject * PyType_GetModuleByDef(PyTypeObject *,PyModuleDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896504"></a>

## PyObject_Print

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 275 · prototype

```
int PyObject_Print(PyObject *,FILE *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896505"></a>

## _Py_BreakPoint

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 276 · prototype

```
void _Py_BreakPoint(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896506"></a>

## _PyObject_Dump

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 277 · prototype

```
void _PyObject_Dump(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896507"></a>

## _PyObject_IsFreed

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 278 · prototype

```
int _PyObject_IsFreed(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896508"></a>

## _PyObject_IsAbstract

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 280 · prototype

```
int _PyObject_IsAbstract(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896509"></a>

## _PyObject_GetAttrId

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 281 · prototype

```
PyObject * _PyObject_GetAttrId(PyObject *,_Py_Identifier *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896510"></a>

## _PyObject_SetAttrId

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 282 · prototype

```
int _PyObject_SetAttrId(PyObject *,_Py_Identifier *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896511"></a>

## _PyObject_LookupAttr

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 292 · prototype

```
int _PyObject_LookupAttr(PyObject *,PyObject *,PyObject **)
```

Комментарий исходника

```
Replacements of PyObject_GetAttr() and _PyObject_GetAttrId() which
don't raise AttributeError.

Return 1 and set *result != NULL if an attribute is found.
Return 0 and set *result == NULL if an attribute is not found;
an AttributeError is silenced.
Return -1 and set *result == NULL if an error other than AttributeError
is raised.
```

<a id="sym-1896512"></a>

## _PyObject_LookupAttrId

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 293 · prototype

```
int _PyObject_LookupAttrId(PyObject *,_Py_Identifier *,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896513"></a>

## _PyObject_GetMethod

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 295 · prototype

```
int _PyObject_GetMethod(PyObject * obj,PyObject * name,PyObject ** method)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896514"></a>

## _PyObject_GetDictPtr

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 297 · prototype

```
PyObject ** _PyObject_GetDictPtr(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896515"></a>

## _PyObject_NextNotImplemented

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 298 · prototype

```
PyObject * _PyObject_NextNotImplemented(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896516"></a>

## PyObject_CallFinalizer

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 299 · prototype

```
void PyObject_CallFinalizer(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896517"></a>

## PyObject_CallFinalizerFromDealloc

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 300 · prototype

```
int PyObject_CallFinalizerFromDealloc(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896518"></a>

## _PyObject_GenericGetAttrWithDict

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 305 · prototype

```
PyObject * _PyObject_GenericGetAttrWithDict(PyObject *,PyObject *,PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896519"></a>

## _PyObject_GenericSetAttrWithDict

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 307 · prototype

```
int _PyObject_GenericSetAttrWithDict(PyObject *,PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896520"></a>

## _PyObject_FunctionStr

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 310 · prototype

```
PyObject * _PyObject_FunctionStr(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896521"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 352 · prototype

```
PyAPI_DATA(int)
```

[Одноимённые определения макроса](macros.md#macro-1684)

Комментарий исходника

```
Maps Py_LT to Py_GT, ..., Py_GE to Py_LE.
Defined in object.c.
```

<a id="sym-1896522"></a>

## _PyDebugAllocatorStats

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 355 · prototype

```
void _PyDebugAllocatorStats(FILE * out,const char * block_name,int num_blocks,size_t sizeof_block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896523"></a>

## _PyObject_DebugTypeStats

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 358 · prototype

```
void _PyObject_DebugTypeStats(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896524"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 400 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Declare and define _PyObject_AssertFailed() even when NDEBUG is defined,
to avoid causing compiler/linker errors when building extensions without
NDEBUG against a Python built with NDEBUG defined.

msg, expr and function can be NULL.
```

<a id="sym-1896525"></a>

## _PyObject_CheckConsistency

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 419 · prototype

```
int _PyObject_CheckConsistency(PyObject * op,int check_content)
```

Комментарий исходника

```
Check if an object is consistent. For example, ensure that the reference
counter is greater than or equal to 1, and ensure that ob_type is not NULL.

Call _PyObject_AssertFailed() if the object is inconsistent.

If check_content is zero, only check header fields: reduce the overhead.

The function always return 1. The return value is just here to be able to
write:

assert(_PyObject_CheckConsistency(obj, 1));
```

<a id="sym-1896526"></a>

## _PyTrash_begin

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 472 · prototype

```
int _PyTrash_begin(PyThreadState * tstate,PyObject * op)
```

Комментарий исходника

```
Python 3.9 private API, invoked by the macros below.
```

<a id="sym-1896527"></a>

## _PyTrash_end

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 473 · prototype

```
void _PyTrash_end(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896528"></a>

## _PyTrash_cond

Source/ThirdParty/Python3/Win64/include/cpython/object.h, строка 475 · prototype

```
int _PyTrash_cond(PyObject * op,destructor dealloc)
```

Комментарий исходника

```
Python 3.10 private API, invoked by the Py_TRASHCAN_BEGIN().
```

<a id="sym-1896529"></a>

## PyObject_GetArenaAllocator

Source/ThirdParty/Python3/Win64/include/cpython/objimpl.h, строка 68 · prototype

```
void PyObject_GetArenaAllocator(PyObjectArenaAllocator * allocator)
```

Комментарий исходника

```
Get the arena allocator.
```

<a id="sym-1896530"></a>

## PyObject_SetArenaAllocator

Source/ThirdParty/Python3/Win64/include/cpython/objimpl.h, строка 71 · prototype

```
void PyObject_SetArenaAllocator(PyObjectArenaAllocator * allocator)
```

Комментарий исходника

```
Set the arena allocator.
```

<a id="sym-1896531"></a>

## PyObject_IS_GC

Source/ThirdParty/Python3/Win64/include/cpython/objimpl.h, строка 75 · prototype

```
int PyObject_IS_GC(PyObject * obj)
```

Комментарий исходника

```
Test if an object implements the garbage collector protocol
```

<a id="sym-1896532"></a>

## PyType_SUPPORTS_WEAKREFS

Source/ThirdParty/Python3/Win64/include/cpython/objimpl.h, строка 87 · prototype

```
int PyType_SUPPORTS_WEAKREFS(PyTypeObject * type)
```

Комментарий исходника

```
Test if a type supports weak references
```

<a id="sym-1896533"></a>

## PyObject_GET_WEAKREFS_LISTPTR

Source/ThirdParty/Python3/Win64/include/cpython/objimpl.h, строка 89 · prototype

```
PyObject ** PyObject_GET_WEAKREFS_LISTPTR(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896534"></a>

## PyODict_New

Source/ThirdParty/Python3/Win64/include/cpython/odictobject.h, строка 25 · prototype

```
PyObject * PyODict_New(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896535"></a>

## PyODict_SetItem

Source/ThirdParty/Python3/Win64/include/cpython/odictobject.h, строка 26 · prototype

```
int PyODict_SetItem(PyObject * od,PyObject * key,PyObject * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896536"></a>

## PyODict_DelItem

Source/ThirdParty/Python3/Win64/include/cpython/odictobject.h, строка 27 · prototype

```
int PyODict_DelItem(PyObject * od,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896537"></a>

## PyPickleBuffer_FromObject

Source/ThirdParty/Python3/Win64/include/cpython/picklebufobject.h, строка 18 · prototype

```
PyObject * PyPickleBuffer_FromObject(PyObject *)
```

Комментарий исходника

```
Create a PickleBuffer redirecting to the given buffer-enabled object
```

<a id="sym-1896538"></a>

## PyPickleBuffer_GetBuffer

Source/ThirdParty/Python3/Win64/include/cpython/picklebufobject.h, строка 22 · prototype

```
const Py_buffer * PyPickleBuffer_GetBuffer(PyObject *)
```

Комментарий исходника

```
Get the PickleBuffer's underlying view to the original object
(NULL if released)
```

<a id="sym-1896539"></a>

## PyPickleBuffer_Release

Source/ThirdParty/Python3/Win64/include/cpython/picklebufobject.h, строка 24 · prototype

```
int PyPickleBuffer_Release(PyObject *)
```

Комментарий исходника

```
Release the PickleBuffer.  Returns 0 on success, -1 on error.
```

<a id="sym-1896540"></a>

## pthread_mutex_init

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 43 · prototype

```
int pthread_mutex_init(pthread_mutex_t * restrict mutex,const pthread_mutexattr_t * restrict attr)
```

Комментарий исходника

```
mutex
```

<a id="sym-1896541"></a>

## pthread_mutex_destroy

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 45 · prototype

```
int pthread_mutex_destroy(pthread_mutex_t * mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896542"></a>

## pthread_mutex_trylock

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 46 · prototype

```
int pthread_mutex_trylock(pthread_mutex_t * mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896543"></a>

## pthread_mutex_lock

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 47 · prototype

```
int pthread_mutex_lock(pthread_mutex_t * mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896544"></a>

## pthread_mutex_unlock

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 48 · prototype

```
int pthread_mutex_unlock(pthread_mutex_t * mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896545"></a>

## pthread_cond_init

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 51 · prototype

```
int pthread_cond_init(pthread_cond_t * restrict cond,const pthread_condattr_t * restrict attr)
```

Комментарий исходника

```
condition
```

<a id="sym-1896546"></a>

## pthread_cond_destroy

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 53 · prototype

```
int pthread_cond_destroy(pthread_cond_t * cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896547"></a>

## pthread_cond_wait

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 54 · prototype

```
int pthread_cond_wait(pthread_cond_t * restrict cond,pthread_mutex_t * restrict mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896548"></a>

## pthread_cond_timedwait

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 56 · prototype

```
int pthread_cond_timedwait(pthread_cond_t * restrict cond,pthread_mutex_t * restrict mutex,const struct timespec * restrict abstime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896549"></a>

## pthread_cond_signal

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 59 · prototype

```
int pthread_cond_signal(pthread_cond_t * cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896550"></a>

## pthread_condattr_init

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 60 · prototype

```
int pthread_condattr_init(pthread_condattr_t * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896551"></a>

## pthread_condattr_setclock

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 61 · prototype

```
int pthread_condattr_setclock(pthread_condattr_t * attr,clockid_t clock_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896552"></a>

## pthread_create

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 65 · prototype

```
int pthread_create(pthread_t * restrict thread,const pthread_attr_t * restrict attr,void * (* start_routine)(void *),void * restrict arg)
```

Комментарий исходника

```
pthread
```

<a id="sym-1896553"></a>

## pthread_detach

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 69 · prototype

```
int pthread_detach(pthread_t thread)
```

[Одноимённые определения макроса](macros.md#macro-2333)

<a id="sym-1896554"></a>

## pthread_self

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 70 · prototype

```
pthread_t pthread_self(void)
```

[Одноимённые определения макроса](macros.md#macro-2335)

<a id="sym-1896555"></a>

## pthread_exit

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 71 · prototype

```
int pthread_exit(void * retval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896556"></a>

## pthread_attr_init

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 72 · prototype

```
int pthread_attr_init(pthread_attr_t * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896557"></a>

## pthread_attr_setstacksize

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 73 · prototype

```
int pthread_attr_setstacksize(pthread_attr_t * attr,size_t stacksize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896558"></a>

## pthread_attr_destroy

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 74 · prototype

```
int pthread_attr_destroy(pthread_attr_t * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896559"></a>

## pthread_key_create

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 82 · prototype

```
int pthread_key_create(pthread_key_t * key,void (* destr_function)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1896560"></a>

## pthread_key_delete

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 84 · prototype

```
int pthread_key_delete(pthread_key_t key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896561"></a>

## pthread_getspecific

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 85 · prototype

```
void * pthread_getspecific(pthread_key_t key)
```

[Одноимённые определения макроса](macros.md#macro-2334)

<a id="sym-1896562"></a>

## pthread_setspecific

Source/ThirdParty/Python3/Win64/include/cpython/pthread_stubs.h, строка 86 · prototype

```
int pthread_setspecific(pthread_key_t key,const void * value)
```

[Одноимённые определения макроса](macros.md#macro-2336)

<a id="sym-1896563"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/pyctype.h, строка 16 · prototype

```
PyAPI_DATA(const unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1896564"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/pyctype.h, строка 29 · prototype

```
PyAPI_DATA(const unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1896565"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/pyctype.h, строка 30 · prototype

```
PyAPI_DATA(const unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1896566"></a>

## Py_GETENV

Source/ThirdParty/Python3/Win64/include/cpython/pydebug.h, строка 32 · prototype

```
char * Py_GETENV(const char * name)
```

Комментарий исходника

```
this is a wrapper around getenv() that pays attention to
Py_IgnoreEnvironmentFlag.  It should be used for getting variables like
PYTHONPATH and PYTHONHOME from the environment
```

<a id="sym-1896567"></a>

## _PyErr_SetKeyError

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 92 · prototype

```
void _PyErr_SetKeyError(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896568"></a>

## _PyErr_GetTopmostException

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 93 · prototype

```
_PyErr_StackItem * _PyErr_GetTopmostException(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896569"></a>

## _PyErr_GetHandledException

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 94 · prototype

```
PyObject * _PyErr_GetHandledException(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896570"></a>

## _PyErr_SetHandledException

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 95 · prototype

```
void _PyErr_SetHandledException(PyThreadState *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896571"></a>

## _PyErr_GetExcInfo

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 96 · prototype

```
void _PyErr_GetExcInfo(PyThreadState *,PyObject **,PyObject **,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896572"></a>

## _PyErr_ChainExceptions

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 100 · prototype

```
void _PyErr_ChainExceptions(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896573"></a>

## _PyErr_FormatFromCause

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 105 · prototype

```
PyObject * _PyErr_FormatFromCause(PyObject * exception,const char * format,...)
```

Комментарий исходника

```
Like PyErr_Format(), but saves current exception as __context__ and
__cause__.
```

<a id="sym-1896574"></a>

## _PyErr_TrySetFromCause

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 126 · prototype

```
PyObject * _PyErr_TrySetFromCause(const char * prefix_format,...)
```

Комментарий исходника

```
Helper that attempts to replace the current exception with one of the
same type but with a prefix added to the exception text. The resulting
exception description looks like:

    prefix (exc_type: original_exc_str)

Only some exceptions can be safely replaced. If the function determines
it isn't safe to perform the replacement, it will leave the original
unmodified exception in place.

Returns a borrowed reference to the new exception (if any), NULL if the
existing exception was left in place.
```

<a id="sym-1896575"></a>

## PySignal_SetWakeupFd

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 133 · prototype

```
int PySignal_SetWakeupFd(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896576"></a>

## _PyErr_CheckSignals

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 134 · prototype

```
int _PyErr_CheckSignals(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896577"></a>

## PyErr_SyntaxLocationObject

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 138 · prototype

```
void PyErr_SyntaxLocationObject(PyObject * filename,int lineno,int col_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896578"></a>

## PyErr_RangedSyntaxLocationObject

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 143 · prototype

```
void PyErr_RangedSyntaxLocationObject(PyObject * filename,int lineno,int col_offset,int end_lineno,int end_col_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896579"></a>

## PyErr_ProgramTextObject

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 150 · prototype

```
PyObject * PyErr_ProgramTextObject(PyObject * filename,int lineno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896580"></a>

## _PyErr_ProgramDecodedTextObject

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 154 · prototype

```
PyObject * _PyErr_ProgramDecodedTextObject(PyObject * filename,int lineno,const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896581"></a>

## _PyUnicodeTranslateError_Create

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 159 · prototype

```
PyObject * _PyUnicodeTranslateError_Create(PyObject * object,Py_ssize_t start,Py_ssize_t end,const char * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896582"></a>

## _PyErr_WriteUnraisableMsg

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 166 · prototype

```
void _PyErr_WriteUnraisableMsg(const char * err_msg,PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896583"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 170 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896584"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/pyerrors.h, строка 174 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896585"></a>

## PyFrame_GetBack

Source/ThirdParty/Python3/Win64/include/cpython/pyframe.h, строка 9 · prototype

```
PyFrameObject * PyFrame_GetBack(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896586"></a>

## PyFrame_GetLocals

Source/ThirdParty/Python3/Win64/include/cpython/pyframe.h, строка 10 · prototype

```
PyObject * PyFrame_GetLocals(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896587"></a>

## PyFrame_GetGlobals

Source/ThirdParty/Python3/Win64/include/cpython/pyframe.h, строка 12 · prototype

```
PyObject * PyFrame_GetGlobals(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896588"></a>

## PyFrame_GetBuiltins

Source/ThirdParty/Python3/Win64/include/cpython/pyframe.h, строка 13 · prototype

```
PyObject * PyFrame_GetBuiltins(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896589"></a>

## PyFrame_GetGenerator

Source/ThirdParty/Python3/Win64/include/cpython/pyframe.h, строка 15 · prototype

```
PyObject * PyFrame_GetGenerator(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896590"></a>

## PyFrame_GetLasti

Source/ThirdParty/Python3/Win64/include/cpython/pyframe.h, строка 16 · prototype

```
int PyFrame_GetLasti(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896591"></a>

## Py_FrozenMain

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 7 · prototype

```
int Py_FrozenMain(int argc,char ** argv)
```

Комментарий исходника

```
Py_FrozenMain is kept out of the Limited API until documented and present
in all builds of Python
```

<a id="sym-1896592"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 12 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Only used by applications that embed the interpreter and need to
override the standard encoding determination mechanism
```

<a id="sym-1896593"></a>

## Py_PreInitialize

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 18 · prototype

```
PyStatus Py_PreInitialize(const PyPreConfig * src_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896594"></a>

## Py_PreInitializeFromBytesArgs

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 20 · prototype

```
PyStatus Py_PreInitializeFromBytesArgs(const PyPreConfig * src_config,Py_ssize_t argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896595"></a>

## Py_PreInitializeFromArgs

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 24 · prototype

```
PyStatus Py_PreInitializeFromArgs(const PyPreConfig * src_config,Py_ssize_t argc,wchar_t ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896596"></a>

## _Py_IsCoreInitialized

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 29 · prototype

```
int _Py_IsCoreInitialized(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896597"></a>

## Py_InitializeFromConfig

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 34 · prototype

```
PyStatus Py_InitializeFromConfig(const PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896598"></a>

## _Py_InitializeMain

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 36 · prototype

```
PyStatus _Py_InitializeMain(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896599"></a>

## Py_RunMain

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 38 · prototype

```
int Py_RunMain(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896600"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 41 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896601"></a>

## _Py_RestoreSignals

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 44 · prototype

```
void _Py_RestoreSignals(void)
```

Комментарий исходника

```
Restore signals that the interpreter has called SIG_IGN on to SIG_DFL.
```

<a id="sym-1896602"></a>

## Py_FdIsInteractive

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 46 · prototype

```
int Py_FdIsInteractive(FILE *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896603"></a>

## _Py_FdIsInteractive

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 47 · prototype

```
int _Py_FdIsInteractive(FILE * fp,PyObject * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896604"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 49 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896605"></a>

## _Py_gitidentifier

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 51 · prototype

```
const char * _Py_gitidentifier(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896606"></a>

## _Py_gitversion

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 52 · prototype

```
const char * _Py_gitversion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896607"></a>

## _Py_IsFinalizing

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 54 · prototype

```
int _Py_IsFinalizing(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896608"></a>

## _PyOS_URandom

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 57 · prototype

```
int _PyOS_URandom(void * buffer,Py_ssize_t size)
```

Комментарий исходника

```
Random
```

<a id="sym-1896609"></a>

## _PyOS_URandomNonblock

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 58 · prototype

```
int _PyOS_URandomNonblock(void * buffer,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896610"></a>

## _Py_CoerceLegacyLocale

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 61 · prototype

```
int _Py_CoerceLegacyLocale(int warn)
```

Комментарий исходника

```
Legacy locale support
```

<a id="sym-1896611"></a>

## _Py_LegacyLocaleDetected

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 62 · prototype

```
int _Py_LegacyLocaleDetected(int warn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896612"></a>

## _Py_SetLocaleFromEnv

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 63 · prototype

```
char * _Py_SetLocaleFromEnv(int category)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896613"></a>

## _Py_NewInterpreter

Source/ThirdParty/Python3/Win64/include/cpython/pylifecycle.h, строка 65 · prototype

```
PyThreadState * _Py_NewInterpreter(int isolated_subinterpreter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896614"></a>

## PyMem_RawMalloc

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 5 · prototype

```
void * PyMem_RawMalloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896615"></a>

## PyMem_RawCalloc

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 6 · prototype

```
void * PyMem_RawCalloc(size_t nelem,size_t elsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896616"></a>

## PyMem_RawRealloc

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 7 · prototype

```
void * PyMem_RawRealloc(void * ptr,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896617"></a>

## PyMem_RawFree

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 8 · prototype

```
void PyMem_RawFree(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896618"></a>

## _PyMem_GetCurrentAllocatorName

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 11 · prototype

```
const char * _PyMem_GetCurrentAllocatorName(void)
```

Комментарий исходника

```
Try to get the allocators name set by _PyMem_SetupAllocators().
```

<a id="sym-1896619"></a>

## _PyMem_RawStrdup

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 14 · prototype

```
char * _PyMem_RawStrdup(const char * str)
```

Комментарий исходника

```
strdup() using PyMem_RawMalloc()
```

<a id="sym-1896620"></a>

## _PyMem_Strdup

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 17 · prototype

```
char * _PyMem_Strdup(const char * str)
```

Комментарий исходника

```
strdup() using PyMem_Malloc()
```

<a id="sym-1896621"></a>

## _PyMem_RawWcsdup

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 20 · prototype

```
wchar_t * _PyMem_RawWcsdup(const wchar_t * str)
```

Комментарий исходника

```
wcsdup() using PyMem_RawMalloc()
```

<a id="sym-1896622"></a>

## PyMem_GetAllocator

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 65 · prototype

```
void PyMem_GetAllocator(PyMemAllocatorDomain domain,PyMemAllocatorEx * allocator)
```

Комментарий исходника

```
Get the memory block allocator of the specified domain.
```

<a id="sym-1896623"></a>

## PyMem_SetAllocator

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 79 · prototype

```
void PyMem_SetAllocator(PyMemAllocatorDomain domain,PyMemAllocatorEx * allocator)
```

Комментарий исходника

```
Set the memory block allocator of the specified domain.

The new allocator must return a distinct non-NULL pointer when requesting
zero bytes.

For the PYMEM_DOMAIN_RAW domain, the allocator must be thread-safe: the GIL
is not held when the allocator is called.

If the new allocator is not a hook (don't call the previous allocator), the
PyMem_SetupDebugHooks() function must be called to reinstall the debug hooks
on top on the new allocator.
```

<a id="sym-1896624"></a>

## PyMem_SetupDebugHooks

Source/ThirdParty/Python3/Win64/include/cpython/pymem.h, строка 98 · prototype

```
void PyMem_SetupDebugHooks(void)
```

Комментарий исходника

```
Setup hooks to detect bugs in the following Python memory allocator
functions:

- PyMem_RawMalloc(), PyMem_RawRealloc(), PyMem_RawFree()
- PyMem_Malloc(), PyMem_Realloc(), PyMem_Free()
- PyObject_Malloc(), PyObject_Realloc() and PyObject_Free()

Newly allocated memory is filled with the byte 0xCB, freed memory is filled
with the byte 0xDB. Additional checks:

- detect API violations, ex: PyObject_Free() called on a buffer allocated
by PyMem_Malloc()
- detect write before the start of the buffer (buffer underflow)
- detect write after the end of the buffer (buffer overflow)

The function does nothing if Python is not compiled is debug mode.
```

<a id="sym-1896625"></a>

## _PyInterpreterState_RequiresIDRef

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 6 · prototype

```
int _PyInterpreterState_RequiresIDRef(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896626"></a>

## _PyInterpreterState_RequireIDRef

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 7 · prototype

```
void _PyInterpreterState_RequireIDRef(PyInterpreterState *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896627"></a>

## _PyInterpreterState_GetMainModule

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 9 · prototype

```
PyObject * _PyInterpreterState_GetMainModule(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896628"></a>

## _PyThreadState_Prealloc

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 211 · prototype

```
PyThreadState * _PyThreadState_Prealloc(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896629"></a>

## _PyThreadState_UncheckedGet

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 215 · prototype

```
PyThreadState * _PyThreadState_UncheckedGet(void)
```

Комментарий исходника

```
Similar to PyThreadState_Get(), but don't issue a fatal error
if it is NULL.
```

<a id="sym-1896630"></a>

## _PyThreadState_GetDict

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 217 · prototype

```
PyObject * _PyThreadState_GetDict(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896631"></a>

## PyThreadState_EnterTracing

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 220 · prototype

```
void PyThreadState_EnterTracing(PyThreadState * tstate)
```

Комментарий исходника

```
Disable tracing and profiling.
```

<a id="sym-1896632"></a>

## PyThreadState_LeaveTracing

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 224 · prototype

```
void PyThreadState_LeaveTracing(PyThreadState * tstate)
```

Комментарий исходника

```
Reset tracing and profiling: enable them if a trace function or a profile
function is set, otherwise disable them.
```

<a id="sym-1896633"></a>

## PyGILState_Check

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 232 · prototype

```
int PyGILState_Check(void)
```

Комментарий исходника

```
Helper/diagnostic function - return 1 if the current thread
currently holds the GIL, 0 otherwise.

The function returns 1 if _PyGILState_check_enabled is non-zero.
```

<a id="sym-1896634"></a>

## _PyGILState_GetInterpreterStateUnsafe

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 241 · prototype

```
PyInterpreterState * _PyGILState_GetInterpreterStateUnsafe(void)
```

Комментарий исходника

```
Get the single PyInterpreterState used by this process' GILState
implementation.

This function doesn't check for error. Return NULL before _PyGILState_Init()
is called and after _PyGILState_Fini() is called.

See also _PyInterpreterState_Get() and _PyInterpreterState_GET().
```

<a id="sym-1896635"></a>

## _PyThread_CurrentFrames

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 246 · prototype

```
PyObject * _PyThread_CurrentFrames(void)
```

Комментарий исходника

```
The implementation of sys._current_frames()  Returns a dict mapping
thread id to that thread's current frame.
```

<a id="sym-1896636"></a>

## _PyThread_CurrentExceptions

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 251 · prototype

```
PyObject * _PyThread_CurrentExceptions(void)
```

Комментарий исходника

```
The implementation of sys._current_exceptions()  Returns a dict mapping
thread id to that thread's current exception.
```

<a id="sym-1896637"></a>

## PyInterpreterState_Main

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 255 · prototype

```
PyInterpreterState * PyInterpreterState_Main(void)
```

Комментарий исходника

```
Routines for advanced debuggers, requested by David Beazley.
Don't use unless you know what you are doing!
```

<a id="sym-1896638"></a>

## PyInterpreterState_Head

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 256 · prototype

```
PyInterpreterState * PyInterpreterState_Head(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896639"></a>

## PyInterpreterState_Next

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 257 · prototype

```
PyInterpreterState * PyInterpreterState_Next(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896640"></a>

## PyInterpreterState_ThreadHead

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 258 · prototype

```
PyThreadState * PyInterpreterState_ThreadHead(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896641"></a>

## PyThreadState_Next

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 259 · prototype

```
PyThreadState * PyThreadState_Next(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896642"></a>

## PyThreadState_DeleteCurrent

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 260 · prototype

```
void PyThreadState_DeleteCurrent(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896643"></a>

## _PyInterpreterState_GetEvalFrameFunc

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 266 · prototype

```
_PyFrameEvalFunction _PyInterpreterState_GetEvalFrameFunc(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896644"></a>

## _PyInterpreterState_SetEvalFrameFunc

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 268 · prototype

```
void _PyInterpreterState_SetEvalFrameFunc(PyInterpreterState * interp,_PyFrameEvalFunction eval_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896645"></a>

## _PyInterpreterState_GetConfig

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 272 · prototype

```
const PyConfig * _PyInterpreterState_GetConfig(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1898.md#sym-1897509)

<a id="sym-1896646"></a>

## _PyInterpreterState_GetConfigCopy

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 283 · prototype

```
int _PyInterpreterState_GetConfigCopy(struct PyConfig * config)
```

Комментарий исходника

```
Get a copy of the current interpreter configuration.

Return 0 on success. Raise an exception and return -1 on error.

The caller must initialize 'config', using PyConfig_InitPythonConfig()
for example.

Python must be preinitialized to call this method.
The caller must hold the GIL.
```

<a id="sym-1896647"></a>

## _PyInterpreterState_SetConfig

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 301 · prototype

```
int _PyInterpreterState_SetConfig(const struct PyConfig * config)
```

Комментарий исходника

```
Set the configuration of the current interpreter.

This function should be called during or just after the Python
initialization.

Update the sys module with the new configuration. If the sys module was
modified directly after the Python initialization, these changes are lost.

Some configuration like faulthandler or warnoptions can be updated in the
configuration, but don't reconfigure Python (don't enable/disable
faulthandler and don't reconfigure warnings filters).

Return 0 on success. Raise an exception and return -1 on error.

The configuration should come from _PyInterpreterState_GetConfigCopy().
```

<a id="sym-1896648"></a>

## _Py_GetConfig

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 306 · prototype

```
const PyConfig * _Py_GetConfig(void)
```

Комментарий исходника

```
Get the configuration of the current interpreter.
The caller must hold the GIL.
```

<a id="sym-1896649"></a>

## _PyObject_GetCrossInterpreterData

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 355 · prototype

```
int _PyObject_GetCrossInterpreterData(PyObject *,_PyCrossInterpreterData *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896650"></a>

## _PyCrossInterpreterData_NewObject

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 356 · prototype

```
PyObject * _PyCrossInterpreterData_NewObject(_PyCrossInterpreterData *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896651"></a>

## _PyCrossInterpreterData_Release

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 357 · prototype

```
void _PyCrossInterpreterData_Release(_PyCrossInterpreterData *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896652"></a>

## _PyObject_CheckCrossInterpreterData

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 359 · prototype

```
int _PyObject_CheckCrossInterpreterData(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896653"></a>

## _PyCrossInterpreterData_RegisterClass

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 365 · prototype

```
int _PyCrossInterpreterData_RegisterClass(PyTypeObject *,crossinterpdatafunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896654"></a>

## _PyCrossInterpreterData_Lookup

Source/ThirdParty/Python3/Win64/include/cpython/pystate.h, строка 366 · prototype

```
crossinterpdatafunc _PyCrossInterpreterData_Lookup(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896655"></a>

## PyRun_SimpleStringFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 5 · prototype

```
int PyRun_SimpleStringFlags(const char *,PyCompilerFlags *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896656"></a>

## _PyRun_SimpleFileObject

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 6 · prototype

```
int _PyRun_SimpleFileObject(FILE * fp,PyObject * filename,int closeit,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896657"></a>

## PyRun_AnyFileExFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 11 · prototype

```
int PyRun_AnyFileExFlags(FILE * fp,const char * filename,int closeit,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896658"></a>

## _PyRun_AnyFileObject

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 16 · prototype

```
int _PyRun_AnyFileObject(FILE * fp,PyObject * filename,int closeit,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896659"></a>

## PyRun_SimpleFileExFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 21 · prototype

```
int PyRun_SimpleFileExFlags(FILE * fp,const char * filename,int closeit,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896660"></a>

## PyRun_InteractiveOneFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 26 · prototype

```
int PyRun_InteractiveOneFlags(FILE * fp,const char * filename,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896661"></a>

## PyRun_InteractiveOneObject

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 30 · prototype

```
int PyRun_InteractiveOneObject(FILE * fp,PyObject * filename,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896662"></a>

## PyRun_InteractiveLoopFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 34 · prototype

```
int PyRun_InteractiveLoopFlags(FILE * fp,const char * filename,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896663"></a>

## _PyRun_InteractiveLoopObject

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 38 · prototype

```
int _PyRun_InteractiveLoopObject(FILE * fp,PyObject * filename,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896664"></a>

## PyRun_StringFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 44 · prototype

```
PyObject * PyRun_StringFlags(const char *,int,PyObject *,PyObject *,PyCompilerFlags *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896665"></a>

## PyRun_FileExFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 47 · prototype

```
PyObject * PyRun_FileExFlags(FILE * fp,const char * filename,int start,PyObject * globals,PyObject * locals,int closeit,PyCompilerFlags * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896666"></a>

## Py_CompileStringExFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 57 · prototype

```
PyObject * Py_CompileStringExFlags(const char * str,const char * filename,int start,PyCompilerFlags * flags,int optimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896667"></a>

## Py_CompileStringObject

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 63 · prototype

```
PyObject * Py_CompileStringObject(const char * str,PyObject * filename,int start,PyCompilerFlags * flags,int optimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896668"></a>

## _Py_SourceAsString

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 73 · prototype

```
const char * _Py_SourceAsString(PyObject * cmd,const char * funcname,const char * what,PyCompilerFlags * cf,PyObject ** cmd_copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896669"></a>

## PyRun_String

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 85 · prototype

```
PyObject * PyRun_String(const char * str,int s,PyObject * g,PyObject * l)
```

[Одноимённые определения макроса](macros.md#macro-1700)

Комментарий исходника

```
A function flavor is also exported by libpython. It is required when
libpython is accessed directly rather than using header files which defines
macros below. On Windows, for example, PyAPI_FUNC() uses dllexport to
export functions in pythonXX.dll.
```

<a id="sym-1896670"></a>

## PyRun_AnyFile

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 86 · prototype

```
int PyRun_AnyFile(FILE * fp,const char * name)
```

[Одноимённые определения макроса](macros.md#macro-1689)

<a id="sym-1896671"></a>

## PyRun_AnyFileEx

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 87 · prototype

```
int PyRun_AnyFileEx(FILE * fp,const char * name,int closeit)
```

[Одноимённые определения макроса](macros.md#macro-1690)

<a id="sym-1896672"></a>

## PyRun_AnyFileFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 88 · prototype

```
int PyRun_AnyFileFlags(FILE *,const char *,PyCompilerFlags *)
```

[Одноимённые определения макроса](macros.md#macro-1691)

<a id="sym-1896673"></a>

## PyRun_SimpleString

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 89 · prototype

```
int PyRun_SimpleString(const char * s)
```

[Одноимённые определения макроса](macros.md#macro-1699)

<a id="sym-1896674"></a>

## PyRun_SimpleFile

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 90 · prototype

```
int PyRun_SimpleFile(FILE * f,const char * p)
```

[Одноимённые определения макроса](macros.md#macro-1697)

<a id="sym-1896675"></a>

## PyRun_SimpleFileEx

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 91 · prototype

```
int PyRun_SimpleFileEx(FILE * f,const char * p,int c)
```

[Одноимённые определения макроса](macros.md#macro-1698)

<a id="sym-1896676"></a>

## PyRun_InteractiveOne

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 92 · prototype

```
int PyRun_InteractiveOne(FILE * f,const char * p)
```

[Одноимённые определения макроса](macros.md#macro-1696)

<a id="sym-1896677"></a>

## PyRun_InteractiveLoop

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 93 · prototype

```
int PyRun_InteractiveLoop(FILE * f,const char * p)
```

[Одноимённые определения макроса](macros.md#macro-1695)

<a id="sym-1896678"></a>

## PyRun_File

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 94 · prototype

```
PyObject * PyRun_File(FILE * fp,const char * p,int s,PyObject * g,PyObject * l)
```

[Одноимённые определения макроса](macros.md#macro-1692)

<a id="sym-1896679"></a>

## PyRun_FileEx

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 95 · prototype

```
PyObject * PyRun_FileEx(FILE * fp,const char * p,int s,PyObject * g,PyObject * l,int c)
```

[Одноимённые определения макроса](macros.md#macro-1693)

<a id="sym-1896680"></a>

## PyRun_FileFlags

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 96 · prototype

```
PyObject * PyRun_FileFlags(FILE * fp,const char * p,int s,PyObject * g,PyObject * l,PyCompilerFlags * flags)
```

[Одноимённые определения макроса](macros.md#macro-1694)

<a id="sym-1896681"></a>

## PyOS_Readline

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 119 · prototype

```
char * PyOS_Readline(FILE *,FILE *,const char *)
```

Комментарий исходника

```
Stuff with no proper home (yet)
```

<a id="sym-1896682"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/pythonrun.h, строка 121 · prototype

```
PyAPI_DATA(char)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1896683"></a>

## _PyThread_at_fork_reinit

Source/ThirdParty/Python3/Win64/include/cpython/pythread.h, строка 11 · prototype

```
int _PyThread_at_fork_reinit(PyThread_type_lock * lock)
```

Комментарий исходника

```
Private function to reinitialize a lock at fork in the child process.
Reset the lock to the unlocked state.
Return 0 on success, return -1 on error.
```

<a id="sym-1896684"></a>

## _PyLong_FromTime_t

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 90 · prototype

```
PyObject * _PyLong_FromTime_t(time_t sec)
```

Комментарий исходника

```
Convert a time_t to a PyLong.
```

<a id="sym-1896685"></a>

## _PyLong_AsTime_t

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 94 · prototype

```
time_t _PyLong_AsTime_t(PyObject * obj)
```

Комментарий исходника

```
Convert a PyLong to a time_t.
```

<a id="sym-1896686"></a>

## _PyTime_ObjectToTime_t

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 98 · prototype

```
int _PyTime_ObjectToTime_t(PyObject * obj,time_t * sec,_PyTime_round_t)
```

Комментарий исходника

```
Convert a number of seconds, int or float, to time_t.
```

<a id="sym-1896687"></a>

## _PyTime_ObjectToTimeval

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 106 · prototype

```
int _PyTime_ObjectToTimeval(PyObject * obj,time_t * sec,long * usec,_PyTime_round_t)
```

Комментарий исходника

```
Convert a number of seconds, int or float, to a timeval structure.
usec is in the range [0; 999999] and rounded towards zero.
For example, -1.2 is converted to (-2, 800000).
```

<a id="sym-1896688"></a>

## _PyTime_ObjectToTimespec

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 115 · prototype

```
int _PyTime_ObjectToTimespec(PyObject * obj,time_t * sec,long * nsec,_PyTime_round_t)
```

Комментарий исходника

```
Convert a number of seconds, int or float, to a timespec structure.
nsec is in the range [0; 999999999] and rounded towards zero.
For example, -1.2 is converted to (-2, 800000000).
```

<a id="sym-1896689"></a>

## _PyTime_FromSeconds

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 123 · prototype

```
_PyTime_t _PyTime_FromSeconds(int seconds)
```

Комментарий исходника

```
Create a timestamp from a number of seconds.
```

<a id="sym-1896690"></a>

## _PyTime_FromNanoseconds

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 131 · prototype

```
_PyTime_t _PyTime_FromNanoseconds(_PyTime_t ns)
```

Комментарий исходника

```
Create a timestamp from a number of nanoseconds.
```

<a id="sym-1896691"></a>

## _PyTime_FromNanosecondsObject

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 134 · prototype

```
int _PyTime_FromNanosecondsObject(_PyTime_t * t,PyObject * obj)
```

Комментарий исходника

```
Create a timestamp from nanoseconds (Python int).
```

<a id="sym-1896692"></a>

## _PyTime_FromSecondsObject

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 139 · prototype

```
int _PyTime_FromSecondsObject(_PyTime_t * t,PyObject * obj,_PyTime_round_t round)
```

Комментарий исходника

```
Convert a number of seconds (Python float or int) to a timestamp.
Raise an exception and return -1 on error, return 0 on success.
```

<a id="sym-1896693"></a>

## _PyTime_FromMillisecondsObject

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 145 · prototype

```
int _PyTime_FromMillisecondsObject(_PyTime_t * t,PyObject * obj,_PyTime_round_t round)
```

Комментарий исходника

```
Convert a number of milliseconds (Python float or int, 10^-3) to a timestamp.
Raise an exception and return -1 on error, return 0 on success.
```

<a id="sym-1896694"></a>

## _PyTime_AsSecondsDouble

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 150 · prototype

```
double _PyTime_AsSecondsDouble(_PyTime_t t)
```

Комментарий исходника

```
Convert a timestamp to a number of seconds as a C double.
```

<a id="sym-1896695"></a>

## _PyTime_AsMilliseconds

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 153 · prototype

```
_PyTime_t _PyTime_AsMilliseconds(_PyTime_t t,_PyTime_round_t round)
```

Комментарий исходника

```
Convert timestamp to a number of milliseconds (10^-3 seconds).
```

<a id="sym-1896696"></a>

## _PyTime_AsMicroseconds

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 157 · prototype

```
_PyTime_t _PyTime_AsMicroseconds(_PyTime_t t,_PyTime_round_t round)
```

Комментарий исходника

```
Convert timestamp to a number of microseconds (10^-6 seconds).
```

<a id="sym-1896697"></a>

## _PyTime_AsNanoseconds

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 161 · prototype

```
_PyTime_t _PyTime_AsNanoseconds(_PyTime_t t)
```

Комментарий исходника

```
Convert timestamp to a number of nanoseconds (10^-9 seconds).
```

<a id="sym-1896698"></a>

## _PyTime_As100Nanoseconds

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 165 · prototype

```
_PyTime_t _PyTime_As100Nanoseconds(_PyTime_t t,_PyTime_round_t round)
```

Комментарий исходника

```
Convert timestamp to a number of 100 nanoseconds (10^-7 seconds).
```

<a id="sym-1896699"></a>

## _PyTime_AsNanosecondsObject

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 171 · prototype

```
PyObject * _PyTime_AsNanosecondsObject(_PyTime_t t)
```

Комментарий исходника

```
Convert timestamp to a number of nanoseconds (10^-9 seconds) as a Python int
object.
```

<a id="sym-1896700"></a>

## _PyTime_FromTimeval

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 176 · prototype

```
int _PyTime_FromTimeval(_PyTime_t * tp,struct timeval * tv)
```

Комментарий исходника

```
Create a timestamp from a timeval structure.
Raise an exception and return -1 on overflow, return 0 on success.
```

<a id="sym-1896701"></a>

## _PyTime_AsTimeval

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 183 · prototype

```
int _PyTime_AsTimeval(_PyTime_t t,struct timeval * tv,_PyTime_round_t round)
```

Комментарий исходника

```
Convert a timestamp to a timeval structure (microsecond resolution).
tv_usec is always positive.
Raise an exception and return -1 if the conversion overflowed,
return 0 on success.
```

<a id="sym-1896702"></a>

## _PyTime_AsTimeval_clamp

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 189 · prototype

```
void _PyTime_AsTimeval_clamp(_PyTime_t t,struct timeval * tv,_PyTime_round_t round)
```

Комментарий исходника

```
Similar to _PyTime_AsTimeval() but don't raise an exception on overflow.
On overflow, clamp tv_sec to _PyTime_t min/max.
```

<a id="sym-1896703"></a>

## _PyTime_AsTimevalTime_t

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 199 · prototype

```
int _PyTime_AsTimevalTime_t(_PyTime_t t,time_t * secs,int * us,_PyTime_round_t round)
```

Комментарий исходника

```
Convert a timestamp to a number of seconds (secs) and microseconds (us).
us is always positive. This function is similar to _PyTime_AsTimeval()
except that secs is always a time_t type, whereas the timeval structure
uses a C long for tv_sec on Windows.
Raise an exception and return -1 if the conversion overflowed,
return 0 on success.
```

<a id="sym-1896704"></a>

## _PyTime_FromTimespec

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 208 · prototype

```
int _PyTime_FromTimespec(_PyTime_t * tp,struct timespec * ts)
```

Комментарий исходника

```
Create a timestamp from a timespec structure.
Raise an exception and return -1 on overflow, return 0 on success.
```

<a id="sym-1896705"></a>

## _PyTime_AsTimespec

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 213 · prototype

```
int _PyTime_AsTimespec(_PyTime_t t,struct timespec * ts)
```

Комментарий исходника

```
Convert a timestamp to a timespec structure (nanosecond resolution).
tv_nsec is always positive.
Raise an exception and return -1 on error, return 0 on success.
```

<a id="sym-1896706"></a>

## _PyTime_AsTimespec_clamp

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 217 · prototype

```
void _PyTime_AsTimespec_clamp(_PyTime_t t,struct timespec * ts)
```

Комментарий исходника

```
Similar to _PyTime_AsTimespec() but don't raise an exception on overflow.
On overflow, clamp tv_sec to _PyTime_t min/max.
```

<a id="sym-1896707"></a>

## _PyTime_Add

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 222 · prototype

```
_PyTime_t _PyTime_Add(_PyTime_t t1,_PyTime_t t2)
```

Комментарий исходника

```
Compute t1 + t2. Clamp to [_PyTime_MIN; _PyTime_MAX] on overflow.
```

<a id="sym-1896708"></a>

## _PyTime_MulDiv

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 227 · prototype

```
_PyTime_t _PyTime_MulDiv(_PyTime_t ticks,_PyTime_t mul,_PyTime_t div)
```

Комментарий исходника

```
Compute ticks * mul / div.
Clamp to [_PyTime_MIN; _PyTime_MAX] on overflow.
The caller must ensure that ((div - 1) * mul) cannot overflow.
```

<a id="sym-1896709"></a>

## _PyTime_GetSystemClock

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 246 · prototype

```
_PyTime_t _PyTime_GetSystemClock(void)
```

Комментарий исходника

```
Get the current time from the system clock.

If the internal clock fails, silently ignore the error and return 0.
On integer overflow, silently ignore the overflow and clamp the clock to
[_PyTime_MIN; _PyTime_MAX].

Use _PyTime_GetSystemClockWithInfo() to check for failure.
```

<a id="sym-1896710"></a>

## _PyTime_GetSystemClockWithInfo

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 252 · prototype

```
int _PyTime_GetSystemClockWithInfo(_PyTime_t * t,_Py_clock_info_t * info)
```

Комментарий исходника

```
Get the current time from the system clock.
On success, set *t and *info (if not NULL), and return 0.
On error, raise an exception and return -1.
```

<a id="sym-1896711"></a>

## _PyTime_GetMonotonicClock

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 266 · prototype

```
_PyTime_t _PyTime_GetMonotonicClock(void)
```

Комментарий исходника

```
Get the time of a monotonic clock, i.e. a clock that cannot go backwards.
The clock is not affected by system clock updates. The reference point of
the returned value is undefined, so that only the difference between the
results of consecutive calls is valid.

If the internal clock fails, silently ignore the error and return 0.
On integer overflow, silently ignore the overflow and clamp the clock to
[_PyTime_MIN; _PyTime_MAX].

Use _PyTime_GetMonotonicClockWithInfo() to check for failure.
```

<a id="sym-1896712"></a>

## _PyTime_GetMonotonicClockWithInfo

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 276 · prototype

```
int _PyTime_GetMonotonicClockWithInfo(_PyTime_t * t,_Py_clock_info_t * info)
```

Комментарий исходника

```
Get the time of a monotonic clock, i.e. a clock that cannot go backwards.
The clock is not affected by system clock updates. The reference point of
the returned value is undefined, so that only the difference between the
results of consecutive calls is valid.

Fill info (if set) with information of the function used to get the time.

Return 0 on success, raise an exception and return -1 on error.
```

<a id="sym-1896713"></a>

## _PyTime_localtime

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 283 · prototype

```
int _PyTime_localtime(time_t t,struct tm * tm)
```

Комментарий исходника

```
Converts a timestamp to the Gregorian time, using the local time zone.
Return 0 on success, raise an exception and return -1 on error.
```

<a id="sym-1896714"></a>

## _PyTime_gmtime

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 287 · prototype

```
int _PyTime_gmtime(time_t t,struct tm * tm)
```

Комментарий исходника

```
Converts a timestamp to the Gregorian time, assuming UTC.
Return 0 on success, raise an exception and return -1 on error.
```

<a id="sym-1896715"></a>

## _PyTime_GetPerfCounter

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 297 · prototype

```
_PyTime_t _PyTime_GetPerfCounter(void)
```

Комментарий исходника

```
Get the performance counter: clock with the highest available resolution to
measure a short duration.

If the internal clock fails, silently ignore the error and return 0.
On integer overflow, silently ignore the overflow and clamp the clock to
[_PyTime_MIN; _PyTime_MAX].

Use _PyTime_GetPerfCounterWithInfo() to check for failure.
```

<a id="sym-1896716"></a>

## _PyTime_GetPerfCounterWithInfo

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 305 · prototype

```
int _PyTime_GetPerfCounterWithInfo(_PyTime_t * t,_Py_clock_info_t * info)
```

Комментарий исходника

```
Get the performance counter: clock with the highest available resolution to
measure a short duration.

Fill info (if set) with information of the function used to get the time.

Return 0 on success, raise an exception and return -1 on error.
```

<a id="sym-1896717"></a>

## _PyDeadline_Init

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 312 · prototype

```
_PyTime_t _PyDeadline_Init(_PyTime_t timeout)
```

Комментарий исходника

```
Create a deadline.
Pseudo code: _PyTime_GetMonotonicClock() + timeout.
```

<a id="sym-1896718"></a>

## _PyDeadline_Get

Source/ThirdParty/Python3/Win64/include/cpython/pytime.h, строка 316 · prototype

```
_PyTime_t _PyDeadline_Get(_PyTime_t deadline)
```

Комментарий исходника

```
Get remaining time from a deadline.
Pseudo code: deadline - _PyTime_GetMonotonicClock().
```

<a id="sym-1896719"></a>

## _PySet_NextEntry

Source/ThirdParty/Python3/Win64/include/cpython/setobject.h, строка 66 · prototype

```
int _PySet_NextEntry(PyObject * set,Py_ssize_t * pos,PyObject ** key,Py_hash_t * hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896720"></a>

## _PySet_Update

Source/ThirdParty/Python3/Win64/include/cpython/setobject.h, строка 67 · prototype

```
int _PySet_Update(PyObject * set,PyObject * iterable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896721"></a>

## _PySys_GetAttr

Source/ThirdParty/Python3/Win64/include/cpython/sysmodule.h, строка 5 · prototype

```
PyObject * _PySys_GetAttr(PyThreadState * tstate,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896722"></a>

## _PySys_GetSizeOf

Source/ThirdParty/Python3/Win64/include/cpython/sysmodule.h, строка 8 · prototype

```
size_t _PySys_GetSizeOf(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896723"></a>

## PySys_Audit

Source/ThirdParty/Python3/Win64/include/cpython/sysmodule.h, строка 12 · prototype

```
int PySys_Audit(const char * event,const char * argFormat,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896724"></a>

## PySys_AddAuditHook

Source/ThirdParty/Python3/Win64/include/cpython/sysmodule.h, строка 16 · prototype

```
int PySys_AddAuditHook(Py_AuditHookFunction,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896725"></a>

## _Py_DisplaySourceLine

Source/ThirdParty/Python3/Win64/include/cpython/traceback.h, строка 15 · prototype

```
int _Py_DisplaySourceLine(PyObject *,PyObject *,int,int,int *,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896726"></a>

## _PyTraceback_Add

Source/ThirdParty/Python3/Win64/include/cpython/traceback.h, строка 16 · prototype

```
void _PyTraceback_Add(const char *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896727"></a>

## _PyTuple_Resize

Source/ThirdParty/Python3/Win64/include/cpython/tupleobject.h, строка 13 · prototype

```
int _PyTuple_Resize(PyObject **,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896728"></a>

## _PyTuple_MaybeUntrack

Source/ThirdParty/Python3/Win64/include/cpython/tupleobject.h, строка 14 · prototype

```
void _PyTuple_MaybeUntrack(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896729"></a>

## PyTuple_GET_SIZE

Source/ThirdParty/Python3/Win64/include/cpython/tupleobject.h, строка 22 · function

```
Py_ssize_t PyTuple_GET_SIZE(PyObject * op)
```

AST · строки 22–25

```
23 Объявляет — PyTupleObject *tuple = _PyTuple_CAST(op);
24 Возвращает Py_SIZE(tuple)
```

<a id="sym-1896730"></a>

## PyTuple_SET_ITEM

Source/ThirdParty/Python3/Win64/include/cpython/tupleobject.h, строка 34 · function

```
void PyTuple_SET_ITEM(PyObject * op,Py_ssize_t index,PyObject * value)
```

AST · строки 34–37

```
35 Объявляет — PyTupleObject *tuple = _PyTuple_CAST(op);
36 Записывает в tuple->ob_item[index] значение value
```

<a id="sym-1896731"></a>

## _PyTuple_DebugMallocStats

Source/ThirdParty/Python3/Win64/include/cpython/tupleobject.h, строка 43 · prototype

```
void _PyTuple_DebugMallocStats(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896732"></a>

## _PyUnicode_CheckConsistency

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 233 · prototype

```
int _PyUnicode_CheckConsistency(PyObject * op,int check_content)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896733"></a>

## PyUnicode_CHECK_INTERNED

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 259 · function

```
unsigned int PyUnicode_CHECK_INTERNED(PyObject * op)
```

AST · строки 259–261

```
260 Возвращает _PyASCIIObject_CAST(op)->state.interned
```

<a id="sym-1896734"></a>

## PyUnicode_IS_READY

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 268 · function

```
unsigned int PyUnicode_IS_READY(PyObject * op)
```

AST · строки 268–270

```
269 Возвращает _PyASCIIObject_CAST(op)->state.ready
```

<a id="sym-1896735"></a>

## PyUnicode_IS_ASCII

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 278 · function

```
unsigned int PyUnicode_IS_ASCII(PyObject * op)
```

AST · строки 278–281

```
279 Вызывает assert(PyUnicode_IS_READY(op))
280 Возвращает _PyASCIIObject_CAST(op)->state.ascii
```

<a id="sym-1896736"></a>

## PyUnicode_IS_COMPACT

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 288 · function

```
unsigned int PyUnicode_IS_COMPACT(PyObject * op)
```

AST · строки 288–290

```
289 Возвращает _PyASCIIObject_CAST(op)->state.compact
```

<a id="sym-1896737"></a>

## PyUnicode_IS_COMPACT_ASCII

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 297 · function

```
int PyUnicode_IS_COMPACT_ASCII(PyObject * op)
```

AST · строки 297–299

```
298 Возвращает (_PyASCIIObject_CAST(op)->state.ascii && PyUnicode_IS_COMPACT(op))
```

<a id="sym-1896738"></a>

## _PyUnicode_COMPACT_DATA

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 321 · function

```
void * _PyUnicode_COMPACT_DATA(PyObject * op)
```

AST с фрагментами · строки 321–326

```
322 Если (PyUnicode_IS_ASCII(op))
323   Возвращает _Py_STATIC_CAST(void*, (_PyASCIIObject_CAST(op) + 1))
325 Возвращает _Py_STATIC_CAST(void*, (_PyCompactUnicodeObject_CAST(op) + 1))
```

<a id="sym-1896739"></a>

## _PyUnicode_NONCOMPACT_DATA

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 328 · function

```
void * _PyUnicode_NONCOMPACT_DATA(PyObject * op)
```

AST · строки 328–334

```
329 Объявляет — void *data;
330 Вызывает assert(!PyUnicode_IS_COMPACT(op))
331 Записывает в data значение _PyUnicodeObject_CAST(op)->data.any
332 Вызывает assert(data != NULL)
333 Возвращает data
```

<a id="sym-1896740"></a>

## PyUnicode_DATA

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 336 · function

```
void * PyUnicode_DATA(PyObject * op)
```

AST · строки 336–341

```
337 Если (PyUnicode_IS_COMPACT(op))
338   Возвращает _PyUnicode_COMPACT_DATA(op)
340 Возвращает _PyUnicode_NONCOMPACT_DATA(op)
```

<a id="sym-1896741"></a>

## PyUnicode_GET_LENGTH

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 358 · function

```
Py_ssize_t PyUnicode_GET_LENGTH(PyObject * op)
```

AST · строки 358–361

```
359 Вызывает assert(PyUnicode_IS_READY(op))
360 Возвращает _PyASCIIObject_CAST(op)->length
```

<a id="sym-1896742"></a>

## PyUnicode_WRITE

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 371 · function

```
void PyUnicode_WRITE(int kind,void * data,Py_ssize_t index,Py_UCS4 value)
```

AST с фрагментами · строки 371–387

```
374 Если (kind == PyUnicode_1BYTE_KIND)
375   Вызывает assert(value <= 0xffU)
376   Фрагмент с неоднозначным синтаксисом — _Py_STATIC_CAST(Py_UCS1*, data)[index] =
376   Вызывает _Py_STATIC_CAST(Py_UCS1, value)
378 Иначе
378   Если (kind == PyUnicode_2BYTE_KIND)
379     Вызывает assert(value <= 0xffffU)
380     Фрагмент с неоднозначным синтаксисом — _Py_STATIC_CAST(Py_UCS2*, data)[index] =
380     Вызывает _Py_STATIC_CAST(Py_UCS2, value)
382   Иначе
383     Вызывает assert(kind == PyUnicode_4BYTE_KIND)
384     Вызывает assert(value <= 0x10ffffU)
385     Фрагмент с неоднозначным синтаксисом — _Py_STATIC_CAST(Py_UCS4*, data)[index] =
385     Операция — value
```

<a id="sym-1896743"></a>

## PyUnicode_READ

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 396 · function

```
Py_UCS4 PyUnicode_READ(int kind,const void * data,Py_ssize_t index)
```

AST с фрагментами · строки 396–407

```
399 Если (kind == PyUnicode_1BYTE_KIND)
400   Возвращает _Py_STATIC_CAST(const Py_UCS1*, data)[index]
402 Если (kind == PyUnicode_2BYTE_KIND)
403   Возвращает _Py_STATIC_CAST(const Py_UCS2*, data)[index]
405 Вызывает assert(kind == PyUnicode_4BYTE_KIND)
406 Возвращает _Py_STATIC_CAST(const Py_UCS4*, data)[index]
```

<a id="sym-1896744"></a>

## PyUnicode_READ_CHAR

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 419 · function

```
Py_UCS4 PyUnicode_READ_CHAR(PyObject * unicode,Py_ssize_t index)
```

AST · строки 419–432

```
421 Объявляет — int kind;
422 Вызывает assert(PyUnicode_IS_READY(unicode))
423 Записывает в kind значение PyUnicode_KIND(unicode)
424 Если (kind == PyUnicode_1BYTE_KIND)
425   Возвращает PyUnicode_1BYTE_DATA(unicode)[index]
427 Если (kind == PyUnicode_2BYTE_KIND)
428   Возвращает PyUnicode_2BYTE_DATA(unicode)[index]
430 Вызывает assert(kind == PyUnicode_4BYTE_KIND)
431 Возвращает PyUnicode_4BYTE_DATA(unicode)[index]
```

<a id="sym-1896745"></a>

## PyUnicode_MAX_CHAR_VALUE

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 441 · function

```
Py_UCS4 PyUnicode_MAX_CHAR_VALUE(PyObject * op)
```

AST · строки 441–459

```
443 Объявляет — int kind;
445 Вызывает assert(PyUnicode_IS_READY(op))
446 Если (PyUnicode_IS_ASCII(op))
447   Возвращает 0x7fU
450 Записывает в kind значение PyUnicode_KIND(op)
451 Если (kind == PyUnicode_1BYTE_KIND)
452   Возвращает 0xffU
454 Если (kind == PyUnicode_2BYTE_KIND)
455   Возвращает 0xffffU
457 Вызывает assert(kind == PyUnicode_4BYTE_KIND)
458 Возвращает 0x10ffffU
```

<a id="sym-1896746"></a>

## PyUnicode_New

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 472 · prototype

```
PyObject * PyUnicode_New(Py_ssize_t size,Py_UCS4 maxchar)
```

Комментарий исходника

```
With PEP 393, this is the recommended way to allocate a new unicode object.
This function will allocate the object and its buffer in a single memory
block.  Objects created using this function are not resizable.
```

<a id="sym-1896747"></a>

## _PyUnicode_Ready

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 484 · prototype

```
int _PyUnicode_Ready(PyObject * unicode)
```

Комментарий исходника

```
Initializes the canonical string representation from the deprecated
wstr/Py_UNICODE representation. This function is used to convert Unicode
objects which were created using the old API to the new flexible format
introduced with PEP 393.

Don't call this function directly, use the public PyUnicode_READY() function
instead.
```

<a id="sym-1896748"></a>

## PyUnicode_READY

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 492 · function

```
int PyUnicode_READY(PyObject * op)
```

AST · строки 492–498

```
494 Если (PyUnicode_IS_READY(op))
495   Возвращает 0
497 Возвращает _PyUnicode_Ready(op)
```

<a id="sym-1896749"></a>

## _PyUnicode_Copy

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 504 · prototype

```
PyObject * _PyUnicode_Copy(PyObject * unicode)
```

Комментарий исходника

```
Get a copy of a Unicode string.
```

<a id="sym-1896750"></a>

## PyUnicode_CopyCharacters

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 526 · prototype

```
Py_ssize_t PyUnicode_CopyCharacters(PyObject * to,Py_ssize_t to_start,PyObject * from,Py_ssize_t from_start,Py_ssize_t how_many)
```

Комментарий исходника

```
Copy character from one unicode object into another, this function performs
character conversion when necessary and falls back to memcpy() if possible.

Fail if to is too small (smaller than *how_many* or smaller than
len(from)-from_start), or if kind(from[from_start:from_start+how_many]) >
kind(to), or if *to* has more than 1 reference.

Return the number of written character, or return -1 and raise an exception
on error.

Pseudo-code:

how_many = min(how_many, len(from) - from_start)
to[to_start:to_start+how_many] = from[from_start:from_start+how_many]
return how_many

Note: The function doesn't write a terminating null character.
```

<a id="sym-1896751"></a>

## _PyUnicode_FastCopyCharacters

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 537 · prototype

```
void _PyUnicode_FastCopyCharacters(PyObject * to,Py_ssize_t to_start,PyObject * from,Py_ssize_t from_start,Py_ssize_t how_many)
```

Комментарий исходника

```
Unsafe version of PyUnicode_CopyCharacters(): don't check arguments and so
may crash if parameters are invalid (e.g. if the output string
is too short).
```

<a id="sym-1896752"></a>

## PyUnicode_Fill

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 553 · prototype

```
Py_ssize_t PyUnicode_Fill(PyObject * unicode,Py_ssize_t start,Py_ssize_t length,Py_UCS4 fill_char)
```

Комментарий исходника

```
Fill a string with a character: write fill_char into
unicode[start:start+length].

Fail if fill_char is bigger than the string maximum character, or if the
string has more than 1 reference.

Return the number of written character, or return -1 and raise an exception
on error.
```

<a id="sym-1896753"></a>

## _PyUnicode_FastFill

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 562 · prototype

```
void _PyUnicode_FastFill(PyObject * unicode,Py_ssize_t start,Py_ssize_t length,Py_UCS4 fill_char)
```

Комментарий исходника

```
Unsafe version of PyUnicode_Fill(): don't check arguments and so may crash
if parameters are invalid (e.g. if length is longer than the string).
```

<a id="sym-1896754"></a>

## PyUnicode_FromKindAndData

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 571 · prototype

```
PyObject * PyUnicode_FromKindAndData(int kind,const void * buffer,Py_ssize_t size)
```

Комментарий исходника

```
Create a new string from a buffer of Py_UCS1, Py_UCS2 or Py_UCS4 characters.
Scan the string to find the maximum character.
```

<a id="sym-1896755"></a>

## _PyUnicode_FromASCII

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 578 · prototype

```
PyObject * _PyUnicode_FromASCII(const char * buffer,Py_ssize_t size)
```

Комментарий исходника

```
Create a new string from a buffer of ASCII characters.
WARNING: Don't check if the string contains any non-ASCII character.
```

<a id="sym-1896756"></a>

## _PyUnicode_FindMaxChar

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 584 · prototype

```
Py_UCS4 _PyUnicode_FindMaxChar(PyObject * unicode,Py_ssize_t start,Py_ssize_t end)
```

Комментарий исходника

```
Compute the maximum character of the substring unicode[start:end].
Return 127 for an empty string.
```

<a id="sym-1896757"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 600 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Create a Unicode Object from the Py_UNICODE buffer u of the given
size.

u may be NULL which causes the contents to be undefined. It is the
user's responsibility to fill in the needed data afterwards. Note
that modifying the Unicode object contents after construction is
only allowed if u was set to NULL.

The buffer is copied into the new object.
```

<a id="sym-1896758"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 609 · prototype

```
PyAPI_FUNC(Py_UNICODE *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Return a read-only pointer to the Unicode object's internal
Py_UNICODE buffer.
If the wchar_t/Py_UNICODE representation is not yet available, this
function will calculate it.
```

<a id="sym-1896759"></a>

## _PyUnicode_AsUnicode

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 615 · prototype

```
const Py_UNICODE * _PyUnicode_AsUnicode(PyObject * unicode)
```

Комментарий исходника

```
Similar to PyUnicode_AsUnicode(), but raises a ValueError if the string
contains null characters.
```

<a id="sym-1896760"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 624 · prototype

```
PyAPI_FUNC(Py_UNICODE *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896761"></a>

## PyUnicode_WSTR_LENGTH

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 633 · function

```
PyUnicode_WSTR_LENGTH(PyObject * op)
```

AST · строки 633–641

```
635 Если (PyUnicode_IS_COMPACT_ASCII(op))
636   Возвращает _PyASCIIObject_CAST(op)->length
638 Иначе
639   Возвращает _PyCompactUnicodeObject_CAST(op)->wstr_length
```

<a id="sym-1896762"></a>

## PyUnicode_GET_SIZE

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 652 · function

```
PyUnicode_GET_SIZE(PyObject * op)
```

AST с фрагментами · строки 652–662

```
654 Объявляет — _Py_COMP_DIAG_PUSH _Py_COMP_DIAG_IGNORE_DEPR_DECLS if (_PyASCIIObject_CAST(op)->wstr == _Py_NULL)
657 Операция — (void)PyUnicode_AsUnicode(op)
658 Вызывает assert(_PyASCIIObject_CAST(op)->wstr != _Py_NULL)
660 Возвращает PyUnicode_WSTR_LENGTH(op)
661 Операция — _Py_COMP_DIAG_POP
```

<a id="sym-1896763"></a>

## PyUnicode_GET_DATA_SIZE

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 668 · function

```
PyUnicode_GET_DATA_SIZE(PyObject * op)
```

AST с фрагментами · строки 668–674

```
670 Объявляет — _Py_COMP_DIAG_PUSH _Py_COMP_DIAG_IGNORE_DEPR_DECLS return PyUnicode_GET_SIZE(op) * Py_UNICODE_SIZE;
673 Операция — _Py_COMP_DIAG_POP
```

<a id="sym-1896764"></a>

## PyUnicode_AS_UNICODE

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 685 · function

```
PyUnicode_AS_UNICODE(PyObject * op)
```

AST с фрагментами · строки 685–696

```
687 Объявляет — wchar_t *wstr = _PyASCIIObject_CAST(op)->wstr;
688 Если (wstr != _Py_NULL)
689   Возвращает wstr
692 Объявляет — _Py_COMP_DIAG_PUSH _Py_COMP_DIAG_IGNORE_DEPR_DECLS return PyUnicode_AsUnicode(op);
695 Операция — _Py_COMP_DIAG_POP
```

<a id="sym-1896765"></a>

## PyUnicode_AS_DATA

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 702 · function

```
Py_DEPRECATED (3.3)const char * PyUnicode_AS_DATA(PyObject * op)
```

AST с фрагментами · строки 702–710

```
704 Объявляет — _Py_COMP_DIAG_PUSH _Py_COMP_DIAG_IGNORE_DEPR_DECLS Py_UNICODE *data = PyUnicode_AS_UNICODE(op);
708 Возвращает _Py_STATIC_CAST(const char*, _Py_STATIC_CAST(const void*, data))
709 Операция — _Py_COMP_DIAG_POP
```

<a id="sym-1896766"></a>

## _PyUnicodeWriter_Init

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 746 · prototype

```
void _PyUnicodeWriter_Init(_PyUnicodeWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896767"></a>

## _PyUnicodeWriter_PrepareInternal

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 763 · prototype

```
int _PyUnicodeWriter_PrepareInternal(_PyUnicodeWriter * writer,Py_ssize_t length,Py_UCS4 maxchar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896768"></a>

## _PyUnicodeWriter_PrepareKindInternal

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 780 · prototype

```
int _PyUnicodeWriter_PrepareKindInternal(_PyUnicodeWriter * writer,enum PyUnicode_Kind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896769"></a>

## _PyUnicodeWriter_WriteChar

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 786 · prototype

```
int _PyUnicodeWriter_WriteChar(_PyUnicodeWriter * writer,Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896770"></a>

## _PyUnicodeWriter_WriteStr

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 793 · prototype

```
int _PyUnicodeWriter_WriteStr(_PyUnicodeWriter * writer,PyObject * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896771"></a>

## _PyUnicodeWriter_WriteSubstring

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 800 · prototype

```
int _PyUnicodeWriter_WriteSubstring(_PyUnicodeWriter * writer,PyObject * str,Py_ssize_t start,Py_ssize_t end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896772"></a>

## _PyUnicodeWriter_WriteASCIIString

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 809 · prototype

```
int _PyUnicodeWriter_WriteASCIIString(_PyUnicodeWriter * writer,const char * str,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896773"></a>

## _PyUnicodeWriter_WriteLatin1String

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 817 · prototype

```
int _PyUnicodeWriter_WriteLatin1String(_PyUnicodeWriter * writer,const char * str,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896774"></a>

## _PyUnicodeWriter_Finish

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 826 · prototype

```
PyObject * _PyUnicodeWriter_Finish(_PyUnicodeWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896775"></a>

## _PyUnicodeWriter_Dealloc

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 830 · prototype

```
void _PyUnicodeWriter_Dealloc(_PyUnicodeWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896776"></a>

## _PyUnicode_FormatAdvancedWriter

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 835 · prototype

```
int _PyUnicode_FormatAdvancedWriter(_PyUnicodeWriter * writer,PyObject * obj,PyObject * format_spec,Py_ssize_t start,Py_ssize_t end)
```

Комментарий исходника

```
Format the object based on the format_spec, as defined in PEP 3101
(Advanced String Formatting).
```

<a id="sym-1896777"></a>

## PyUnicode_AsUTF8

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 857 · prototype

```
const char * PyUnicode_AsUTF8(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896778"></a>

## _PyUnicode_EncodeUTF7

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 863 · prototype

```
PyObject * _PyUnicode_EncodeUTF7(PyObject * unicode,int base64SetO,int base64WhiteSpace,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896779"></a>

## _PyUnicode_AsUTF8String

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 872 · prototype

```
PyObject * _PyUnicode_AsUTF8String(PyObject * unicode,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896780"></a>

## _PyUnicode_EncodeUTF32

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 878 · prototype

```
PyObject * _PyUnicode_EncodeUTF32(PyObject * object,const char * errors,int byteorder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896781"></a>

## _PyUnicode_EncodeUTF16

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 900 · prototype

```
PyObject * _PyUnicode_EncodeUTF16(PyObject * unicode,const char * errors,int byteorder)
```

Комментарий исходника

```
Returns a Python string object holding the UTF-16 encoded value of
the Unicode data.

If byteorder is not 0, output is written according to the following
byte order:

byteorder == -1: little endian
byteorder == 0:  native byte order (writes a BOM mark)
byteorder == 1:  big endian

If byteorder is 0, the output string will always start with the
Unicode BOM mark (U+FEFF). In the other two modes, no BOM mark is
prepended.
```

<a id="sym-1896782"></a>

## _PyUnicode_DecodeUnicodeEscapeStateful

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 909 · prototype

```
PyObject * _PyUnicode_DecodeUnicodeEscapeStateful(const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed)
```

Комментарий исходника

```
Variant of PyUnicode_DecodeUnicodeEscape that supports partial decoding.
```

<a id="sym-1896783"></a>

## _PyUnicode_DecodeUnicodeEscapeInternal

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 917 · prototype

```
PyObject * _PyUnicode_DecodeUnicodeEscapeInternal(const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed,const char ** first_invalid_escape)
```

Комментарий исходника

```
Helper for PyUnicode_DecodeUnicodeEscape that detects invalid escape
chars.
```

<a id="sym-1896784"></a>

## _PyUnicode_DecodeRawUnicodeEscapeStateful

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 930 · prototype

```
PyObject * _PyUnicode_DecodeRawUnicodeEscapeStateful(const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed)
```

Комментарий исходника

```
Variant of PyUnicode_DecodeRawUnicodeEscape that supports partial decoding.
```

<a id="sym-1896785"></a>

## _PyUnicode_AsLatin1String

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 939 · prototype

```
PyObject * _PyUnicode_AsLatin1String(PyObject * unicode,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896786"></a>

## _PyUnicode_AsASCIIString

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 945 · prototype

```
PyObject * _PyUnicode_AsASCIIString(PyObject * unicode,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896787"></a>

## _PyUnicode_EncodeCharmap

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 961 · prototype

```
PyObject * _PyUnicode_EncodeCharmap(PyObject * unicode,PyObject * mapping,const char * errors)
```

Комментарий исходника

```
Translate an Unicode object by applying a character mapping table to
it and return the resulting Unicode object.

The mapping table must map Unicode ordinal integers to Unicode strings,
Unicode ordinal integers or None (causing deletion of the character).

Mapping tables may be dictionaries or sequences. Unmapped character
ordinals (ones which cause a LookupError) are left untouched and
are copied as-is.
```

<a id="sym-1896788"></a>

## _PyUnicode_TransformDecimalAndSpaceToASCII

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 976 · prototype

```
PyObject * _PyUnicode_TransformDecimalAndSpaceToASCII(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896789"></a>

## _PyUnicode_JoinArray

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 982 · prototype

```
PyObject * _PyUnicode_JoinArray(PyObject * separator,PyObject * const * items,Py_ssize_t seqlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896790"></a>

## _PyUnicode_EqualToASCIIId

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 991 · prototype

```
int _PyUnicode_EqualToASCIIId(PyObject * left,_Py_Identifier * right)
```

Комментарий исходника

```
Test whether a unicode is equal to ASCII identifier.  Return 1 if true,
0 otherwise.  The right argument must be ASCII identifier.
Any error occurs inside will be cleared before return.
```

<a id="sym-1896791"></a>

## _PyUnicode_EqualToASCIIString

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 999 · prototype

```
int _PyUnicode_EqualToASCIIString(PyObject * left,const char * right)
```

Комментарий исходника

```
Test whether a unicode is equal to ASCII string.  Return 1 if true,
0 otherwise.  The right argument must be ASCII-encoded string.
Any error occurs inside will be cleared before return.
```

<a id="sym-1896792"></a>

## _PyUnicode_XStrip

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1005 · prototype

```
PyObject * _PyUnicode_XStrip(PyObject * self,int striptype,PyObject * sepobj)
```

Комментарий исходника

```
Externally visible for str.strip(unicode)
```

<a id="sym-1896793"></a>

## _PyUnicode_InsertThousandsGrouping

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1014 · prototype

```
Py_ssize_t _PyUnicode_InsertThousandsGrouping(_PyUnicodeWriter * writer,Py_ssize_t n_buffer,PyObject * digits,Py_ssize_t d_pos,Py_ssize_t n_digits,Py_ssize_t min_width,const char * grouping,PyObject * thousands_sep,Py_UCS4 * maxchar)
```

Комментарий исходника

```
Using explicit passed-in values, insert the thousands grouping
into the string pointed to by buffer.  For the argument descriptions,
see Objects/stringlib/localeutil.h
```

<a id="sym-1896794"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1029 · prototype

```
PyAPI_DATA(const unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1896795"></a>

## _PyUnicode_IsLowercase

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1038 · prototype

```
int _PyUnicode_IsLowercase(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896796"></a>

## _PyUnicode_IsUppercase

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1042 · prototype

```
int _PyUnicode_IsUppercase(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896797"></a>

## _PyUnicode_IsTitlecase

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1046 · prototype

```
int _PyUnicode_IsTitlecase(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896798"></a>

## _PyUnicode_IsXidStart

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1050 · prototype

```
int _PyUnicode_IsXidStart(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896799"></a>

## _PyUnicode_IsXidContinue

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1054 · prototype

```
int _PyUnicode_IsXidContinue(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896800"></a>

## _PyUnicode_IsWhitespace

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1058 · prototype

```
int _PyUnicode_IsWhitespace(const Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896801"></a>

## _PyUnicode_IsLinebreak

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1062 · prototype

```
int _PyUnicode_IsLinebreak(const Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896802"></a>

## _PyUnicode_ToLowercase

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1066 · prototype

```
Py_UCS4 _PyUnicode_ToLowercase(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896803"></a>

## _PyUnicode_ToUppercase

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1070 · prototype

```
Py_UCS4 _PyUnicode_ToUppercase(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896804"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1074 · prototype

```
PyAPI_FUNC(Py_UCS4)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1896805"></a>

## _PyUnicode_ToLowerFull

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1078 · prototype

```
int _PyUnicode_ToLowerFull(Py_UCS4 ch,Py_UCS4 * res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896806"></a>

## _PyUnicode_ToTitleFull

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1083 · prototype

```
int _PyUnicode_ToTitleFull(Py_UCS4 ch,Py_UCS4 * res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896807"></a>

## _PyUnicode_ToUpperFull

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1088 · prototype

```
int _PyUnicode_ToUpperFull(Py_UCS4 ch,Py_UCS4 * res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896808"></a>

## _PyUnicode_ToFoldedFull

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1093 · prototype

```
int _PyUnicode_ToFoldedFull(Py_UCS4 ch,Py_UCS4 * res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896809"></a>

## _PyUnicode_IsCaseIgnorable

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1098 · prototype

```
int _PyUnicode_IsCaseIgnorable(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896810"></a>

## _PyUnicode_IsCased

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1102 · prototype

```
int _PyUnicode_IsCased(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896811"></a>

## _PyUnicode_ToDecimalDigit

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1106 · prototype

```
int _PyUnicode_ToDecimalDigit(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896812"></a>

## _PyUnicode_ToDigit

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1110 · prototype

```
int _PyUnicode_ToDigit(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896813"></a>

## _PyUnicode_ToNumeric

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1114 · prototype

```
double _PyUnicode_ToNumeric(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896814"></a>

## _PyUnicode_IsDecimalDigit

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1118 · prototype

```
int _PyUnicode_IsDecimalDigit(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896815"></a>

## _PyUnicode_IsDigit

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1122 · prototype

```
int _PyUnicode_IsDigit(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896816"></a>

## _PyUnicode_IsNumeric

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1126 · prototype

```
int _PyUnicode_IsNumeric(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896817"></a>

## _PyUnicode_IsPrintable

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1130 · prototype

```
int _PyUnicode_IsPrintable(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896818"></a>

## _PyUnicode_IsAlpha

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1134 · prototype

```
int _PyUnicode_IsAlpha(Py_UCS4 ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896819"></a>

## _PyUnicode_FormatLong

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1138 · prototype

```
PyObject * _PyUnicode_FormatLong(PyObject *,int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896820"></a>

## _PyUnicode_FromId

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1141 · prototype

```
PyObject * _PyUnicode_FromId(_Py_Identifier *)
```

Комментарий исходника

```
Return an interned Unicode object for an Identifier; may fail if there is no memory.
```

<a id="sym-1896821"></a>

## _PyUnicode_EQ

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1145 · prototype

```
int _PyUnicode_EQ(PyObject *,PyObject *)
```

Комментарий исходника

```
Fast equality check when the inputs are known to be exact unicode types
and where the hash values are equal (i.e. a very probable match)
```

<a id="sym-1896822"></a>

## _PyUnicode_Equal

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1148 · prototype

```
int _PyUnicode_Equal(PyObject *,PyObject *)
```

Комментарий исходника

```
Equality check. Returns -1 on failure.
```

<a id="sym-1896823"></a>

## _PyUnicode_WideCharString_Converter

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1150 · prototype

```
int _PyUnicode_WideCharString_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896824"></a>

## _PyUnicode_WideCharString_Opt_Converter

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1151 · prototype

```
int _PyUnicode_WideCharString_Opt_Converter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896825"></a>

## _PyUnicode_ScanIdentifier

Source/ThirdParty/Python3/Win64/include/cpython/unicodeobject.h, строка 1153 · prototype

```
Py_ssize_t _PyUnicode_ScanIdentifier(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896826"></a>

## PyErr_WarnExplicitObject

Source/ThirdParty/Python3/Win64/include/cpython/warnings.h, строка 5 · prototype

```
int PyErr_WarnExplicitObject(PyObject * category,PyObject * message,PyObject * filename,int lineno,PyObject * module,PyObject * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896827"></a>

## PyErr_WarnExplicitFormat

Source/ThirdParty/Python3/Win64/include/cpython/warnings.h, строка 13 · prototype

```
int PyErr_WarnExplicitFormat(PyObject * category,const char * filename,int lineno,const char * module,PyObject * registry,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896828"></a>

## _PyWeakref_GetWeakrefCount

Source/ThirdParty/Python3/Win64/include/cpython/weakrefobject.h, строка 35 · prototype

```
Py_ssize_t _PyWeakref_GetWeakrefCount(PyWeakReference * head)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896829"></a>

## _PyWeakref_ClearRef

Source/ThirdParty/Python3/Win64/include/cpython/weakrefobject.h, строка 37 · prototype

```
void _PyWeakref_ClearRef(PyWeakReference * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896830"></a>

## PyWeakref_GET_OBJECT

Source/ThirdParty/Python3/Win64/include/cpython/weakrefobject.h, строка 39 · function

```
PyObject * PyWeakref_GET_OBJECT(PyObject * ref_obj)
```

AST с фрагментами · строки 39–55

```
40 Объявляет — PyWeakReference *ref;
41 Объявляет — PyObject *obj;
42 Вызывает assert(PyWeakref_Check(ref_obj))
43 Записывает в ref значение _Py_CAST(PyWeakReference*, ref_obj)
44 Записывает в obj значение ref->wr_object
51 Если (Py_REFCNT(obj) > 0)
52   Возвращает obj
54 Возвращает Py_None
```

<a id="sym-1896831"></a>

## PyDescr_NewMethod

Source/ThirdParty/Python3/Win64/include/descrobject.h, строка 27 · prototype

```
PyObject * PyDescr_NewMethod(PyTypeObject *,PyMethodDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896832"></a>

## PyDescr_NewClassMethod

Source/ThirdParty/Python3/Win64/include/descrobject.h, строка 28 · prototype

```
PyObject * PyDescr_NewClassMethod(PyTypeObject *,PyMethodDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896833"></a>

## PyDescr_NewMember

Source/ThirdParty/Python3/Win64/include/descrobject.h, строка 29 · prototype

```
PyObject * PyDescr_NewMember(PyTypeObject *,PyMemberDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896834"></a>

## PyDescr_NewGetSet

Source/ThirdParty/Python3/Win64/include/descrobject.h, строка 30 · prototype

```
PyObject * PyDescr_NewGetSet(PyTypeObject *,PyGetSetDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896835"></a>

## PyDictProxy_New

Source/ThirdParty/Python3/Win64/include/descrobject.h, строка 32 · prototype

```
PyObject * PyDictProxy_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896836"></a>

## PyWrapper_New

Source/ThirdParty/Python3/Win64/include/descrobject.h, строка 33 · prototype

```
PyObject * PyWrapper_New(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896837"></a>

## PyDict_New

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 21 · prototype

```
PyObject * PyDict_New(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896838"></a>

## PyDict_GetItem

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 22 · prototype

```
PyObject * PyDict_GetItem(PyObject * mp,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896839"></a>

## PyDict_GetItemWithError

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 23 · prototype

```
PyObject * PyDict_GetItemWithError(PyObject * mp,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896840"></a>

## PyDict_SetItem

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 24 · prototype

```
int PyDict_SetItem(PyObject * mp,PyObject * key,PyObject * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896841"></a>

## PyDict_DelItem

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 25 · prototype

```
int PyDict_DelItem(PyObject * mp,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896842"></a>

## PyDict_Clear

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 26 · prototype

```
void PyDict_Clear(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896843"></a>

## PyDict_Next

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 27 · prototype

```
int PyDict_Next(PyObject * mp,Py_ssize_t * pos,PyObject ** key,PyObject ** value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896844"></a>

## PyDict_Keys

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 29 · prototype

```
PyObject * PyDict_Keys(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896845"></a>

## PyDict_Values

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 30 · prototype

```
PyObject * PyDict_Values(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896846"></a>

## PyDict_Items

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 31 · prototype

```
PyObject * PyDict_Items(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896847"></a>

## PyDict_Size

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 32 · prototype

```
Py_ssize_t PyDict_Size(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896848"></a>

## PyDict_Copy

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 33 · prototype

```
PyObject * PyDict_Copy(PyObject * mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896849"></a>

## PyDict_Contains

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 34 · prototype

```
int PyDict_Contains(PyObject * mp,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896850"></a>

## PyDict_Update

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 37 · prototype

```
int PyDict_Update(PyObject * mp,PyObject * other)
```

Комментарий исходника

```
PyDict_Update(mp, other) is equivalent to PyDict_Merge(mp, other, 1).
```

<a id="sym-1896851"></a>

## PyDict_Merge

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 44 · prototype

```
int PyDict_Merge(PyObject * mp,PyObject * other,int override)
```

Комментарий исходника

```
PyDict_Merge updates/merges from a mapping object (an object that
supports PyMapping_Keys() and PyObject_GetItem()).  If override is true,
the last occurrence of a key wins, else the first.  The Python
dict.update(other) is equivalent to PyDict_Merge(dict, other, 1).
```

<a id="sym-1896852"></a>

## PyDict_MergeFromSeq2

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 53 · prototype

```
int PyDict_MergeFromSeq2(PyObject * d,PyObject * seq2,int override)
```

Комментарий исходника

```
PyDict_MergeFromSeq2 updates/merges from an iterable object producing
iterable objects of length 2.  If override is true, the last occurrence
of a key wins, else the first.  The Python dict constructor dict(seq2)
is equivalent to dict={}; PyDict_MergeFromSeq(dict, seq2, 1).
```

<a id="sym-1896853"></a>

## PyDict_GetItemString

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 57 · prototype

```
PyObject * PyDict_GetItemString(PyObject * dp,const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896854"></a>

## PyDict_SetItemString

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 58 · prototype

```
int PyDict_SetItemString(PyObject * dp,const char * key,PyObject * item)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896855"></a>

## PyDict_DelItemString

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 59 · prototype

```
int PyDict_DelItemString(PyObject * dp,const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896856"></a>

## PyObject_GenericGetDict

Source/ThirdParty/Python3/Win64/include/dictobject.h, строка 61 · prototype

```
PyObject * PyObject_GenericGetDict(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896857"></a>

## AnnotateRWLockCreate

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 375 · prototype

```
void AnnotateRWLockCreate(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896858"></a>

## AnnotateRWLockDestroy

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 377 · prototype

```
void AnnotateRWLockDestroy(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896859"></a>

## AnnotateRWLockAcquired

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 379 · prototype

```
void AnnotateRWLockAcquired(const char * file,int line,const volatile void * lock,long is_w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896860"></a>

## AnnotateRWLockReleased

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 381 · prototype

```
void AnnotateRWLockReleased(const char * file,int line,const volatile void * lock,long is_w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896861"></a>

## AnnotateBarrierInit

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 383 · prototype

```
void AnnotateBarrierInit(const char * file,int line,const volatile void * barrier,long count,long reinitialization_allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896862"></a>

## AnnotateBarrierWaitBefore

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 386 · prototype

```
void AnnotateBarrierWaitBefore(const char * file,int line,const volatile void * barrier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896863"></a>

## AnnotateBarrierWaitAfter

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 388 · prototype

```
void AnnotateBarrierWaitAfter(const char * file,int line,const volatile void * barrier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896864"></a>

## AnnotateBarrierDestroy

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 390 · prototype

```
void AnnotateBarrierDestroy(const char * file,int line,const volatile void * barrier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896865"></a>

## AnnotateCondVarWait

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 392 · prototype

```
void AnnotateCondVarWait(const char * file,int line,const volatile void * cv,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896866"></a>

## AnnotateCondVarSignal

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 395 · prototype

```
void AnnotateCondVarSignal(const char * file,int line,const volatile void * cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896867"></a>

## AnnotateCondVarSignalAll

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 397 · prototype

```
void AnnotateCondVarSignalAll(const char * file,int line,const volatile void * cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896868"></a>

## AnnotatePublishMemoryRange

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 399 · prototype

```
void AnnotatePublishMemoryRange(const char * file,int line,const volatile void * address,long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896869"></a>

## AnnotateUnpublishMemoryRange

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 402 · prototype

```
void AnnotateUnpublishMemoryRange(const char * file,int line,const volatile void * address,long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896870"></a>

## AnnotatePCQCreate

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 405 · prototype

```
void AnnotatePCQCreate(const char * file,int line,const volatile void * pcq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896871"></a>

## AnnotatePCQDestroy

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 407 · prototype

```
void AnnotatePCQDestroy(const char * file,int line,const volatile void * pcq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896872"></a>

## AnnotatePCQPut

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 409 · prototype

```
void AnnotatePCQPut(const char * file,int line,const volatile void * pcq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896873"></a>

## AnnotatePCQGet

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 411 · prototype

```
void AnnotatePCQGet(const char * file,int line,const volatile void * pcq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896874"></a>

## AnnotateNewMemory

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 413 · prototype

```
void AnnotateNewMemory(const char * file,int line,const volatile void * address,long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896875"></a>

## AnnotateExpectRace

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 416 · prototype

```
void AnnotateExpectRace(const char * file,int line,const volatile void * address,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896876"></a>

## AnnotateBenignRace

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 419 · prototype

```
void AnnotateBenignRace(const char * file,int line,const volatile void * address,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896877"></a>

## AnnotateBenignRaceSized

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 422 · prototype

```
void AnnotateBenignRaceSized(const char * file,int line,const volatile void * address,long size,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896878"></a>

## AnnotateMutexIsUsedAsCondVar

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 426 · prototype

```
void AnnotateMutexIsUsedAsCondVar(const char * file,int line,const volatile void * mu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896879"></a>

## AnnotateTraceMemory

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 428 · prototype

```
void AnnotateTraceMemory(const char * file,int line,const volatile void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896880"></a>

## AnnotateThreadName

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 430 · prototype

```
void AnnotateThreadName(const char * file,int line,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896881"></a>

## AnnotateIgnoreReadsBegin

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 432 · prototype

```
void AnnotateIgnoreReadsBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896882"></a>

## AnnotateIgnoreReadsEnd

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 433 · prototype

```
void AnnotateIgnoreReadsEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896883"></a>

## AnnotateIgnoreWritesBegin

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 434 · prototype

```
void AnnotateIgnoreWritesBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896884"></a>

## AnnotateIgnoreWritesEnd

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 435 · prototype

```
void AnnotateIgnoreWritesEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896885"></a>

## AnnotateEnableRaceDetection

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 436 · prototype

```
void AnnotateEnableRaceDetection(const char * file,int line,int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896886"></a>

## AnnotateNoOp

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 437 · prototype

```
void AnnotateNoOp(const char * file,int line,const volatile void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896887"></a>

## AnnotateFlushState

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 439 · prototype

```
void AnnotateFlushState(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896888"></a>

## RunningOnValgrind

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 456 · prototype

```
int RunningOnValgrind(void)
```

Комментарий исходника

```
Return non-zero value if running under valgrind.

If "valgrind.h" is included into dynamic_annotations.c,
the regular valgrind mechanism will be used.
See http://valgrind.org/docs/manual/manual-core-adv.html about
RUNNING_ON_VALGRIND and other valgrind "client requests".
The file "valgrind.h" may be obtained by doing
svn co svn://svn.valgrind.org/valgrind/trunk/include

If for some reason you can't use "valgrind.h" or want to fake valgrind,
there are two ways to make this function return non-zero:
- Use environment variable: export RUNNING_ON_VALGRIND=1
- Make your tool intercept the function RunningOnValgrind() and
change its return value.
```

<a id="sym-1896889"></a>

## _Py_ANNOTATE_UNPROTECTED_READ

Source/ThirdParty/Python3/Win64/include/dynamic_annotations.h, строка 473 · function

```
T _Py_ANNOTATE_UNPROTECTED_READ(const volatile T & x)
```

AST · строки 473–478

```
474 Вызывает _Py_ANNOTATE_IGNORE_READS_BEGIN()
475 Объявляет — T res = x;
476 Вызывает _Py_ANNOTATE_IGNORE_READS_END()
477 Возвращает res
```

<a id="sym-1896890"></a>

## PyFile_FromFd

Source/ThirdParty/Python3/Win64/include/fileobject.h, строка 11 · prototype

```
PyObject * PyFile_FromFd(int,const char *,const char *,int,const char *,const char *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896891"></a>

## PyFile_GetLine

Source/ThirdParty/Python3/Win64/include/fileobject.h, строка 14 · prototype

```
PyObject * PyFile_GetLine(PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896892"></a>

## PyFile_WriteObject

Source/ThirdParty/Python3/Win64/include/fileobject.h, строка 15 · prototype

```
int PyFile_WriteObject(PyObject *,PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896893"></a>

## PyFile_WriteString

Source/ThirdParty/Python3/Win64/include/fileobject.h, строка 16 · prototype

```
int PyFile_WriteString(const char *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896894"></a>

## PyObject_AsFileDescriptor

Source/ThirdParty/Python3/Win64/include/fileobject.h, строка 17 · prototype

```
int PyObject_AsFileDescriptor(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896895"></a>

## Py_DecodeLocale

Source/ThirdParty/Python3/Win64/include/fileutils.h, строка 8 · prototype

```
wchar_t * Py_DecodeLocale(const char * arg,size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896896"></a>

## Py_EncodeLocale

Source/ThirdParty/Python3/Win64/include/fileutils.h, строка 12 · prototype

```
char * Py_EncodeLocale(const wchar_t * text,size_t * error_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896897"></a>

## PyFloat_GetMax

Source/ThirdParty/Python3/Win64/include/floatobject.h, строка 31 · prototype

```
double PyFloat_GetMax(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896898"></a>

## PyFloat_GetMin

Source/ThirdParty/Python3/Win64/include/floatobject.h, строка 32 · prototype

```
double PyFloat_GetMin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896899"></a>

## PyFloat_GetInfo

Source/ThirdParty/Python3/Win64/include/floatobject.h, строка 33 · prototype

```
PyObject * PyFloat_GetInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896900"></a>

## PyFloat_FromString

Source/ThirdParty/Python3/Win64/include/floatobject.h, строка 36 · prototype

```
PyObject * PyFloat_FromString(PyObject *)
```

Комментарий исходника

```
Return Python float from string PyObject.
```

<a id="sym-1896901"></a>

## PyFloat_FromDouble

Source/ThirdParty/Python3/Win64/include/floatobject.h, строка 39 · prototype

```
PyObject * PyFloat_FromDouble(double)
```

Комментарий исходника

```
Return Python float from C double.
```

<a id="sym-1896902"></a>

## PyFloat_AsDouble

Source/ThirdParty/Python3/Win64/include/floatobject.h, строка 43 · prototype

```
double PyFloat_AsDouble(PyObject *)
```

Комментарий исходника

```
Extract C double from Python float.  The macro version trades safety for
speed.
```

<a id="sym-1896903"></a>

## Py_GenericAlias

Source/ThirdParty/Python3/Win64/include/genericaliasobject.h, строка 8 · prototype

```
PyObject * Py_GenericAlias(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896904"></a>

## PyImport_GetMagicNumber

Source/ThirdParty/Python3/Win64/include/import.h, строка 9 · prototype

```
long PyImport_GetMagicNumber(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896905"></a>

## PyImport_GetMagicTag

Source/ThirdParty/Python3/Win64/include/import.h, строка 10 · prototype

```
const char * PyImport_GetMagicTag(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896906"></a>

## PyImport_ExecCodeModule

Source/ThirdParty/Python3/Win64/include/import.h, строка 11 · prototype

```
PyObject * PyImport_ExecCodeModule(const char * name,PyObject * co)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896907"></a>

## PyImport_ExecCodeModuleEx

Source/ThirdParty/Python3/Win64/include/import.h, строка 15 · prototype

```
PyObject * PyImport_ExecCodeModuleEx(const char * name,PyObject * co,const char * pathname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896908"></a>

## PyImport_ExecCodeModuleWithPathnames

Source/ThirdParty/Python3/Win64/include/import.h, строка 20 · prototype

```
PyObject * PyImport_ExecCodeModuleWithPathnames(const char * name,PyObject * co,const char * pathname,const char * cpathname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896909"></a>

## PyImport_ExecCodeModuleObject

Source/ThirdParty/Python3/Win64/include/import.h, строка 27 · prototype

```
PyObject * PyImport_ExecCodeModuleObject(PyObject * name,PyObject * co,PyObject * pathname,PyObject * cpathname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896910"></a>

## PyImport_GetModuleDict

Source/ThirdParty/Python3/Win64/include/import.h, строка 34 · prototype

```
PyObject * PyImport_GetModuleDict(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896911"></a>

## PyImport_GetModule

Source/ThirdParty/Python3/Win64/include/import.h, строка 36 · prototype

```
PyObject * PyImport_GetModule(PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896912"></a>

## PyImport_AddModuleObject

Source/ThirdParty/Python3/Win64/include/import.h, строка 39 · prototype

```
PyObject * PyImport_AddModuleObject(PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896913"></a>

## PyImport_AddModule

Source/ThirdParty/Python3/Win64/include/import.h, строка 43 · prototype

```
PyObject * PyImport_AddModule(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896914"></a>

## PyImport_ImportModule

Source/ThirdParty/Python3/Win64/include/import.h, строка 46 · prototype

```
PyObject * PyImport_ImportModule(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896915"></a>

## PyImport_ImportModuleNoBlock

Source/ThirdParty/Python3/Win64/include/import.h, строка 49 · prototype

```
PyObject * PyImport_ImportModuleNoBlock(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896916"></a>

## PyImport_ImportModuleLevel

Source/ThirdParty/Python3/Win64/include/import.h, строка 52 · prototype

```
PyObject * PyImport_ImportModuleLevel(const char * name,PyObject * globals,PyObject * locals,PyObject * fromlist,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896917"></a>

## PyImport_ImportModuleLevelObject

Source/ThirdParty/Python3/Win64/include/import.h, строка 60 · prototype

```
PyObject * PyImport_ImportModuleLevelObject(PyObject * name,PyObject * globals,PyObject * locals,PyObject * fromlist,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896918"></a>

## PyImport_GetImporter

Source/ThirdParty/Python3/Win64/include/import.h, строка 72 · prototype

```
PyObject * PyImport_GetImporter(PyObject * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896919"></a>

## PyImport_Import

Source/ThirdParty/Python3/Win64/include/import.h, строка 73 · prototype

```
PyObject * PyImport_Import(PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896920"></a>

## PyImport_ReloadModule

Source/ThirdParty/Python3/Win64/include/import.h, строка 74 · prototype

```
PyObject * PyImport_ReloadModule(PyObject * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896921"></a>

## PyImport_ImportFrozenModuleObject

Source/ThirdParty/Python3/Win64/include/import.h, строка 76 · prototype

```
int PyImport_ImportFrozenModuleObject(PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896922"></a>

## PyImport_ImportFrozenModule

Source/ThirdParty/Python3/Win64/include/import.h, строка 80 · prototype

```
int PyImport_ImportFrozenModule(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896923"></a>

## PyImport_AppendInittab

Source/ThirdParty/Python3/Win64/include/import.h, строка 84 · prototype

```
int PyImport_AppendInittab(const char * name,PyObject * (* initfunc)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1896924"></a>

## _PyIndex_Check

Source/ThirdParty/Python3/Win64/include/internal/pycore_abstract.h, строка 13 · function

```
int _PyIndex_Check(PyObject * obj)
```

AST · строки 13–17

```
15 Объявляет — PyNumberMethods *tp_as_number = Py_TYPE(obj)->tp_as_number;
16 Возвращает (tp_as_number != NULL && tp_as_number->nb_index != NULL)
```

<a id="sym-1896925"></a>

## _PyNumber_PowerNoMod

Source/ThirdParty/Python3/Win64/include/internal/pycore_abstract.h, строка 19 · prototype

```
PyObject * _PyNumber_PowerNoMod(PyObject * lhs,PyObject * rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896926"></a>

## _PyNumber_InPlacePowerNoMod

Source/ThirdParty/Python3/Win64/include/internal/pycore_abstract.h, строка 20 · prototype

```
PyObject * _PyNumber_InPlacePowerNoMod(PyObject * lhs,PyObject * rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896927"></a>

## _PyAccu_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_accu.h, строка 29 · prototype

```
int _PyAccu_Init(_PyAccu * acc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896928"></a>

## _PyAccu_Accumulate

Source/ThirdParty/Python3/Win64/include/internal/pycore_accu.h, строка 30 · prototype

```
int _PyAccu_Accumulate(_PyAccu * acc,PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896929"></a>

## _PyAccu_FinishAsList

Source/ThirdParty/Python3/Win64/include/internal/pycore_accu.h, строка 31 · prototype

```
PyObject * _PyAccu_FinishAsList(_PyAccu * acc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896930"></a>

## _PyAccu_Finish

Source/ThirdParty/Python3/Win64/include/internal/pycore_accu.h, строка 32 · prototype

```
PyObject * _PyAccu_Finish(_PyAccu * acc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896931"></a>

## _PyAccu_Destroy

Source/ThirdParty/Python3/Win64/include/internal/pycore_accu.h, строка 33 · prototype

```
void _PyAccu_Destroy(_PyAccu * acc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896932"></a>

## _Py_asdl_generic_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_asdl.h, строка 47 · prototype

```
asdl_generic_seq * _Py_asdl_generic_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896933"></a>

## _Py_asdl_identifier_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_asdl.h, строка 48 · prototype

```
asdl_identifier_seq * _Py_asdl_identifier_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896934"></a>

## _Py_asdl_int_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_asdl.h, строка 49 · prototype

```
asdl_int_seq * _Py_asdl_int_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896935"></a>

## _Py_asdl_mod_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 60 · prototype

```
asdl_mod_seq * _Py_asdl_mod_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896936"></a>

## _Py_asdl_stmt_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 67 · prototype

```
asdl_stmt_seq * _Py_asdl_stmt_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896937"></a>

## _Py_asdl_expr_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 74 · prototype

```
asdl_expr_seq * _Py_asdl_expr_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896938"></a>

## _Py_asdl_comprehension_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 81 · prototype

```
asdl_comprehension_seq * _Py_asdl_comprehension_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896939"></a>

## _Py_asdl_excepthandler_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 89 · prototype

```
asdl_excepthandler_seq * _Py_asdl_excepthandler_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896940"></a>

## _Py_asdl_arguments_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 97 · prototype

```
asdl_arguments_seq * _Py_asdl_arguments_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896941"></a>

## _Py_asdl_arg_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 104 · prototype

```
asdl_arg_seq * _Py_asdl_arg_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896942"></a>

## _Py_asdl_keyword_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 111 · prototype

```
asdl_keyword_seq * _Py_asdl_keyword_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896943"></a>

## _Py_asdl_alias_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 118 · prototype

```
asdl_alias_seq * _Py_asdl_alias_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896944"></a>

## _Py_asdl_withitem_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 125 · prototype

```
asdl_withitem_seq * _Py_asdl_withitem_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896945"></a>

## _Py_asdl_match_case_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 132 · prototype

```
asdl_match_case_seq * _Py_asdl_match_case_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896946"></a>

## _Py_asdl_pattern_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 140 · prototype

```
asdl_pattern_seq * _Py_asdl_pattern_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896947"></a>

## _Py_asdl_type_ignore_seq_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 147 · prototype

```
asdl_type_ignore_seq * _Py_asdl_type_ignore_seq_new(Py_ssize_t size,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896948"></a>

## _PyAST_Module

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 635 · prototype

```
mod_ty _PyAST_Module(asdl_stmt_seq * body,asdl_type_ignore_seq * type_ignores,PyArena * arena)
```

Комментарий исходника

```
Note: these macros affect function definitions, not only call sites.
```

<a id="sym-1896949"></a>

## _PyAST_Interactive

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 637 · prototype

```
mod_ty _PyAST_Interactive(asdl_stmt_seq * body,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896950"></a>

## _PyAST_Expression

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 638 · prototype

```
mod_ty _PyAST_Expression(expr_ty body,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896951"></a>

## _PyAST_FunctionType

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 639 · prototype

```
mod_ty _PyAST_FunctionType(asdl_expr_seq * argtypes,expr_ty returns,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896952"></a>

## _PyAST_FunctionDef

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 641 · prototype

```
stmt_ty _PyAST_FunctionDef(identifier name,arguments_ty args,asdl_stmt_seq * body,asdl_expr_seq * decorator_list,expr_ty returns,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896953"></a>

## _PyAST_AsyncFunctionDef

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 646 · prototype

```
stmt_ty _PyAST_AsyncFunctionDef(identifier name,arguments_ty args,asdl_stmt_seq * body,asdl_expr_seq * decorator_list,expr_ty returns,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896954"></a>

## _PyAST_ClassDef

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 651 · prototype

```
stmt_ty _PyAST_ClassDef(identifier name,asdl_expr_seq * bases,asdl_keyword_seq * keywords,asdl_stmt_seq * body,asdl_expr_seq * decorator_list,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896955"></a>

## _PyAST_Return

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 656 · prototype

```
stmt_ty _PyAST_Return(expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896956"></a>

## _PyAST_Delete

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 658 · prototype

```
stmt_ty _PyAST_Delete(asdl_expr_seq * targets,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896957"></a>

## _PyAST_Assign

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 660 · prototype

```
stmt_ty _PyAST_Assign(asdl_expr_seq * targets,expr_ty value,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896958"></a>

## _PyAST_AugAssign

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 663 · prototype

```
stmt_ty _PyAST_AugAssign(expr_ty target,operator_ty op,expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896959"></a>

## _PyAST_AnnAssign

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 666 · prototype

```
stmt_ty _PyAST_AnnAssign(expr_ty target,expr_ty annotation,expr_ty value,int simple,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896960"></a>

## _PyAST_For

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 669 · prototype

```
stmt_ty _PyAST_For(expr_ty target,expr_ty iter,asdl_stmt_seq * body,asdl_stmt_seq * orelse,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896961"></a>

## _PyAST_AsyncFor

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 673 · prototype

```
stmt_ty _PyAST_AsyncFor(expr_ty target,expr_ty iter,asdl_stmt_seq * body,asdl_stmt_seq * orelse,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896962"></a>

## _PyAST_While

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 677 · prototype

```
stmt_ty _PyAST_While(expr_ty test,asdl_stmt_seq * body,asdl_stmt_seq * orelse,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896963"></a>

## _PyAST_If

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 680 · prototype

```
stmt_ty _PyAST_If(expr_ty test,asdl_stmt_seq * body,asdl_stmt_seq * orelse,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896964"></a>

## _PyAST_With

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 683 · prototype

```
stmt_ty _PyAST_With(asdl_withitem_seq * items,asdl_stmt_seq * body,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896965"></a>

## _PyAST_AsyncWith

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 686 · prototype

```
stmt_ty _PyAST_AsyncWith(asdl_withitem_seq * items,asdl_stmt_seq * body,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896966"></a>

## _PyAST_Match

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 689 · prototype

```
stmt_ty _PyAST_Match(expr_ty subject,asdl_match_case_seq * cases,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896967"></a>

## _PyAST_Raise

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 692 · prototype

```
stmt_ty _PyAST_Raise(expr_ty exc,expr_ty cause,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896968"></a>

## _PyAST_Try

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 694 · prototype

```
stmt_ty _PyAST_Try(asdl_stmt_seq * body,asdl_excepthandler_seq * handlers,asdl_stmt_seq * orelse,asdl_stmt_seq * finalbody,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896969"></a>

## _PyAST_TryStar

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 698 · prototype

```
stmt_ty _PyAST_TryStar(asdl_stmt_seq * body,asdl_excepthandler_seq * handlers,asdl_stmt_seq * orelse,asdl_stmt_seq * finalbody,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896970"></a>

## _PyAST_Assert

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 702 · prototype

```
stmt_ty _PyAST_Assert(expr_ty test,expr_ty msg,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896971"></a>

## _PyAST_Import

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 704 · prototype

```
stmt_ty _PyAST_Import(asdl_alias_seq * names,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896972"></a>

## _PyAST_ImportFrom

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 706 · prototype

```
stmt_ty _PyAST_ImportFrom(identifier module,asdl_alias_seq * names,int level,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896973"></a>

## _PyAST_Global

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 709 · prototype

```
stmt_ty _PyAST_Global(asdl_identifier_seq * names,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896974"></a>

## _PyAST_Nonlocal

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 711 · prototype

```
stmt_ty _PyAST_Nonlocal(asdl_identifier_seq * names,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896975"></a>

## _PyAST_Expr

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 714 · prototype

```
stmt_ty _PyAST_Expr(expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896976"></a>

## _PyAST_Pass

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 716 · prototype

```
stmt_ty _PyAST_Pass(int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896977"></a>

## _PyAST_Break

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 718 · prototype

```
stmt_ty _PyAST_Break(int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896978"></a>

## _PyAST_Continue

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 720 · prototype

```
stmt_ty _PyAST_Continue(int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896979"></a>

## _PyAST_BoolOp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 722 · prototype

```
expr_ty _PyAST_BoolOp(boolop_ty op,asdl_expr_seq * values,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896980"></a>

## _PyAST_NamedExpr

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 725 · prototype

```
expr_ty _PyAST_NamedExpr(expr_ty target,expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896981"></a>

## _PyAST_BinOp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 728 · prototype

```
expr_ty _PyAST_BinOp(expr_ty left,operator_ty op,expr_ty right,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896982"></a>

## _PyAST_UnaryOp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 731 · prototype

```
expr_ty _PyAST_UnaryOp(unaryop_ty op,expr_ty operand,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896983"></a>

## _PyAST_Lambda

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 734 · prototype

```
expr_ty _PyAST_Lambda(arguments_ty args,expr_ty body,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896984"></a>

## _PyAST_IfExp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 737 · prototype

```
expr_ty _PyAST_IfExp(expr_ty test,expr_ty body,expr_ty orelse,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896985"></a>

## _PyAST_Dict

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 740 · prototype

```
expr_ty _PyAST_Dict(asdl_expr_seq * keys,asdl_expr_seq * values,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896986"></a>

## _PyAST_Set

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 743 · prototype

```
expr_ty _PyAST_Set(asdl_expr_seq * elts,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896987"></a>

## _PyAST_ListComp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 745 · prototype

```
expr_ty _PyAST_ListComp(expr_ty elt,asdl_comprehension_seq * generators,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896988"></a>

## _PyAST_SetComp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 748 · prototype

```
expr_ty _PyAST_SetComp(expr_ty elt,asdl_comprehension_seq * generators,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896989"></a>

## _PyAST_DictComp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 751 · prototype

```
expr_ty _PyAST_DictComp(expr_ty key,expr_ty value,asdl_comprehension_seq * generators,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896990"></a>

## _PyAST_GeneratorExp

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 754 · prototype

```
expr_ty _PyAST_GeneratorExp(expr_ty elt,asdl_comprehension_seq * generators,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896991"></a>

## _PyAST_Await

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 757 · prototype

```
expr_ty _PyAST_Await(expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896992"></a>

## _PyAST_Yield

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 759 · prototype

```
expr_ty _PyAST_Yield(expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896993"></a>

## _PyAST_YieldFrom

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 761 · prototype

```
expr_ty _PyAST_YieldFrom(expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896994"></a>

## _PyAST_Compare

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 763 · prototype

```
expr_ty _PyAST_Compare(expr_ty left,asdl_int_seq * ops,asdl_expr_seq * comparators,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896995"></a>

## _PyAST_Call

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 766 · prototype

```
expr_ty _PyAST_Call(expr_ty func,asdl_expr_seq * args,asdl_keyword_seq * keywords,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896996"></a>

## _PyAST_FormattedValue

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 769 · prototype

```
expr_ty _PyAST_FormattedValue(expr_ty value,int conversion,expr_ty format_spec,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896997"></a>

## _PyAST_JoinedStr

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 772 · prototype

```
expr_ty _PyAST_JoinedStr(asdl_expr_seq * values,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896998"></a>

## _PyAST_Constant

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 774 · prototype

```
expr_ty _PyAST_Constant(constant value,string kind,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1896999"></a>

## _PyAST_Attribute

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 777 · prototype

```
expr_ty _PyAST_Attribute(expr_ty value,identifier attr,expr_context_ty ctx,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897000"></a>

## _PyAST_Subscript

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 780 · prototype

```
expr_ty _PyAST_Subscript(expr_ty value,expr_ty slice,expr_context_ty ctx,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

