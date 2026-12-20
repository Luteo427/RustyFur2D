# Записи 1890001–1891000

[По модулям](README.md) · [Предыдущий том](symbols-1890.md) · [Следующий том](symbols-1892.md)

<a id="sym-1890001"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 176 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetInt32(Field f,Msg & msg,int32_t x)
```

AST · строки 176–183

```
177 Вызывает RecordAsSeen(f, msg)
178 Если (f->is_repeated())
179   Вызывает msg.msg_->GetReflection()->AddInt32(msg.msg_, f, x)
180 Иначе
181   Вызывает msg.msg_->GetReflection()->SetInt32(msg.msg_, f, x)
```

<a id="sym-1890002"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 185 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetUInt32(Field f,Msg & msg,uint32_t x)
```

AST · строки 185–192

```
186 Вызывает RecordAsSeen(f, msg)
187 Если (f->is_repeated())
188   Вызывает msg.msg_->GetReflection()->AddUInt32(msg.msg_, f, x)
189 Иначе
190   Вызывает msg.msg_->GetReflection()->SetUInt32(msg.msg_, f, x)
```

<a id="sym-1890003"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 194 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetBool(Field f,Msg & msg,bool x)
```

AST · строки 194–201

```
195 Вызывает RecordAsSeen(f, msg)
196 Если (f->is_repeated())
197   Вызывает msg.msg_->GetReflection()->AddBool(msg.msg_, f, x)
198 Иначе
199   Вызывает msg.msg_->GetReflection()->SetBool(msg.msg_, f, x)
```

<a id="sym-1890004"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 203 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetString(Field f,Msg & msg,absl::string_view x)
```

AST · строки 203–210

```
204 Вызывает RecordAsSeen(f, msg)
205 Если (f->is_repeated())
206   Вызывает msg.msg_->GetReflection()->AddString(msg.msg_, f, std::string(x))
207 Иначе
208   Вызывает msg.msg_->GetReflection()->SetString(msg.msg_, f, std::string(x))
```

<a id="sym-1890005"></a>

## google::protobuf::json_internal::ParseProto2Descriptor::SetEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 212 · function

```
void google::protobuf::json_internal::ParseProto2Descriptor::SetEnum(Field f,Msg & msg,int32_t x)
```

AST · строки 212–219

```
213 Вызывает RecordAsSeen(f, msg)
214 Если (f->is_repeated())
215   Вызывает msg.msg_->GetReflection()->AddEnumValue(msg.msg_, f, x)
216 Иначе
217   Вызывает msg.msg_->GetReflection()->SetEnumValue(msg.msg_, f, x)
```

<a id="sym-1890006"></a>

## google::protobuf::json_internal::ParseProto3Type::Msg::Msg

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 231 · function

```
google::protobuf::json_internal::ParseProto3Type::Msg::Msg(io::ZeroCopyOutputStream * stream)
```

AST · строки 231–231

```
231 Инициализирует — : stream_(stream)
231 Пустое тело функции.
```

<a id="sym-1890007"></a>

## google::protobuf::json_internal::ParseProto3Type::HasParsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 240 · function

```
bool google::protobuf::json_internal::ParseProto3Type::HasParsed(Field f,const Msg & msg,bool allow_repeated_non_oneof)
```

AST · строки 240–249

```
242 Если (f->proto().oneof_index() != 0)
243   Возвращает msg.parsed_oneofs_indices_.contains(f->proto().oneof_index())
245 Если (allow_repeated_non_oneof)
246   Возвращает false
248 Возвращает msg.parsed_fields_.contains(f->proto().number())
```

<a id="sym-1890008"></a>

## google::protobuf::json_internal::ParseProto3Type::RecordAsSeen

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 253 · function

```
void google::protobuf::json_internal::ParseProto3Type::RecordAsSeen(Field f,Msg & msg)
```

AST · строки 253–258

```
254 Вызывает msg.parsed_fields_.insert(f->proto().number())
255 Если (f->proto().oneof_index() != 0)
256   Вызывает msg.parsed_oneofs_indices_.insert(f->proto().oneof_index())
```

<a id="sym-1890009"></a>

## google::protobuf::json_internal::ParseProto3Type::NewMsg

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 261 · function

```
absl::Status google::protobuf::json_internal::ParseProto3Type::NewMsg(Field f,Msg & msg,F body)
```

AST · строки 261–263

```
262 Возвращает NewDynamic(f, f->proto().type_url(), msg, body)
```

<a id="sym-1890010"></a>

## google::protobuf::json_internal::ParseProto3Type::NewDynamic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 266 · function

```
absl::Status google::protobuf::json_internal::ParseProto3Type::NewDynamic(Field f,const std::string & type_url,Msg & msg,F body)
```

AST · строки 266–291

```
268 Вызывает RecordAsSeen(f, msg)
269 Возвращает WithDynamicType( f->parent(), type_url, [&](const Desc& desc) -> absl::Status { if (f->proto().kind() == google::protobuf::Field::TYPE_GROUP) { msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_START_GROUP); RETURN_IF_ERROR(body(desc, msg)); msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_END_GROUP); return absl::OkStatus(); } std::string out; io::StringOutputStream stream(&out); Msg new_msg(&stream); RETURN_IF_ERROR(body(desc, new_msg)); new_msg.stream_.Trim(); // Should probably be called "Flush()". absl::string_view written( out.data(), static_cast<size_t>(new_msg.stream_.ByteCount())); SetString(f, msg, written); return absl::OkStatus(); })
```

<a id="sym-1890011"></a>

## google::protobuf::json_internal::ParseProto3Type::NewDynamic::__anon2b0e1cdc0202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 270 · function

```
absl::Status google::protobuf::json_internal::ParseProto3Type::NewDynamic::__anon2b0e1cdc0202(const Desc& desc)
```

Лямбда AST · строки 270–290

```
270 Захват лямбды — [&]
271 Если (f->proto().kind() == google::protobuf::Field::TYPE_GROUP)
272   Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_START_GROUP)
274   Вызывает RETURN_IF_ERROR(body(desc, msg))
275   Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_END_GROUP)
277   Возвращает absl::OkStatus()
280 Объявляет — std::string out;
281 Объявляет — io::StringOutputStream stream(&out);
282 Объявляет — Msg new_msg(&stream);
283 Вызывает RETURN_IF_ERROR(body(desc, new_msg))
285 Вызывает new_msg.stream_.Trim()
286 Объявляет — absl::string_view written( out.data(), static_cast<size_t>(new_msg.stream_.ByteCount()));
288 Вызывает SetString(f, msg, written)
289 Возвращает absl::OkStatus()
```

<a id="sym-1890012"></a>

## google::protobuf::json_internal::ParseProto3Type::SetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 293 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetFloat(Field f,Msg & msg,float x)
```

AST · строки 293–298

```
294 Вызывает RecordAsSeen(f, msg)
295 Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_FIXED32)
297 Вызывает msg.stream_.WriteLittleEndian32(absl::bit_cast<uint32_t>(x))
```

<a id="sym-1890013"></a>

## google::protobuf::json_internal::ParseProto3Type::SetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 300 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetDouble(Field f,Msg & msg,double x)
```

AST · строки 300–305

```
301 Вызывает RecordAsSeen(f, msg)
302 Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_FIXED64)
304 Вызывает msg.stream_.WriteLittleEndian64(absl::bit_cast<uint64_t>(x))
```

<a id="sym-1890014"></a>

## google::protobuf::json_internal::ParseProto3Type::SetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 307 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetInt64(Field f,Msg & msg,int64_t x)
```

AST · строки 307–311

```
308 Вызывает SetInt<int64_t, google::protobuf::Field::TYPE_INT64, google::protobuf::Field::TYPE_SFIXED64, google::protobuf::Field::TYPE_SINT64>(f, msg, x)
```

<a id="sym-1890015"></a>

## google::protobuf::json_internal::ParseProto3Type::SetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 313 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetUInt64(Field f,Msg & msg,uint64_t x)
```

AST · строки 313–317

```
314 Вызывает SetInt<uint64_t, google::protobuf::Field::TYPE_UINT64, google::protobuf::Field::TYPE_FIXED64, google::protobuf::Field::TYPE_UNKNOWN>(f, msg, x)
```

<a id="sym-1890016"></a>

## google::protobuf::json_internal::ParseProto3Type::SetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 319 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetInt32(Field f,Msg & msg,int32_t x)
```

AST · строки 319–323

```
320 Вызывает SetInt<int32_t, google::protobuf::Field::TYPE_INT32, google::protobuf::Field::TYPE_SFIXED32, google::protobuf::Field::TYPE_SINT32>(f, msg, x)
```

<a id="sym-1890017"></a>

## google::protobuf::json_internal::ParseProto3Type::SetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 325 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetUInt32(Field f,Msg & msg,uint32_t x)
```

AST · строки 325–329

```
326 Вызывает SetInt<uint32_t, google::protobuf::Field::TYPE_UINT32, google::protobuf::Field::TYPE_FIXED32, google::protobuf::Field::TYPE_UNKNOWN>(f, msg, x)
```

<a id="sym-1890018"></a>

## google::protobuf::json_internal::ParseProto3Type::SetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 331 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetBool(Field f,Msg & msg,bool x)
```

AST · строки 331–336

```
332 Вызывает RecordAsSeen(f, msg)
333 Вызывает msg.stream_.WriteTag(f->proto().number() << 3)
334 Объявляет — char b = x ? 0x01 : 0x00;
335 Вызывает msg.stream_.WriteRaw(&b, 1)
```

<a id="sym-1890019"></a>

## google::protobuf::json_internal::ParseProto3Type::SetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 338 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetString(Field f,Msg & msg,absl::string_view x)
```

AST · строки 338–344

```
339 Вызывает RecordAsSeen(f, msg)
340 Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_LENGTH_DELIMITED)
342 Вызывает msg.stream_.WriteVarint64(static_cast<uint64_t>(x.size()))
343 Вызывает msg.stream_.WriteRaw(x.data(), x.size())
```

<a id="sym-1890020"></a>

## google::protobuf::json_internal::ParseProto3Type::SetEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 346 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetEnum(Field f,Msg & msg,int32_t x)
```

AST · строки 346–351

```
347 Вызывает RecordAsSeen(f, msg)
348 Вызывает msg.stream_.WriteTag(f->proto().number() << 3)
350 Вызывает msg.stream_.WriteVarint32(x)
```

<a id="sym-1890021"></a>

## google::protobuf::json_internal::ParseProto3Type::SetInt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/parser_traits.h, строка 359 · function

```
void google::protobuf::json_internal::ParseProto3Type::SetInt(Field f,Msg & msg,Int x)
```

AST · строки 359–393

```
360 Вызывает RecordAsSeen(f, msg)
361 Выбор ветви — switch (f->proto().kind())
362   Ветка zigzag
366     Записывает в x значение static_cast<Int>( internal::WireFormatLite::ZigZagEncode64(static_cast<int64_t>(x)))
368     Операция — ABSL_FALLTHROUGH_INTENDED
369   Ветка varint
370     Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_VARINT)
372     Если (sizeof(Int) == 4)
373       Вызывает msg.stream_.WriteVarint32(static_cast<uint32_t>(x))
374     Иначе
375       Вызывает msg.stream_.WriteVarint64(static_cast<uint64_t>(x))
377     Выходит из ближайшего цикла или switch — break;
378   Ветка fixed
379     Если (sizeof(Int) == 4)
380       Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_FIXED32)
382       Вызывает msg.stream_.WriteLittleEndian32(static_cast<uint32_t>(x))
383     Иначе
384       Вызывает msg.stream_.WriteTag(f->proto().number() << 3 | WireFormatLite::WIRETYPE_FIXED64)
386       Вызывает msg.stream_.WriteLittleEndian64(static_cast<uint64_t>(x))
388     Выходит из ближайшего цикла или switch — break;
390   Ветка default
```

<a id="sym-1890022"></a>

## google::protobuf::json_internal::MessageToJsonString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser.h, строка 23 · prototype

```
absl::Status google::protobuf::json_internal::MessageToJsonString(const Message & message,std::string * output,json_internal::WriterOptions options)
```

Комментарий исходника

```
Internal version of google::protobuf::util::MessageToJsonString; see json_util.h for
details.
```

<a id="sym-1890023"></a>

## google::protobuf::json_internal::BinaryToJsonStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser.h, строка 27 · prototype

```
absl::Status google::protobuf::json_internal::BinaryToJsonStream(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * binary_input,io::ZeroCopyOutputStream * json_output,json_internal::WriterOptions options)
```

Комментарий исходника

```
Internal version of google::protobuf::util::BinaryToJsonStream; see json_util.h for
details.
```

<a id="sym-1890024"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetDesc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 54 · function

```
const Desc & google::protobuf::json_internal::UnparseProto2Descriptor::GetDesc(const Msg & msg)
```

Границы Ctags · строки 54–54

```
54 Возвращает *msg.GetDescriptor()
```

<a id="sym-1890025"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::FindAndAppendExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 57 · function

```
void google::protobuf::json_internal::UnparseProto2Descriptor::FindAndAppendExtensions(const Msg & msg,std::vector<Field> & fields)
```

AST · строки 57–71

```
63 Объявляет — std::vector<Field> all_fields;
64 Вызывает msg.GetReflection()->ListFields(msg, &all_fields)
66 Перебор — for (Field field : all_fields)
67   Если (field->is_extension())
68     Вызывает fields.push_back(field)
```

<a id="sym-1890026"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 73 · function

```
size_t google::protobuf::json_internal::UnparseProto2Descriptor::GetSize(Field f,const Msg & msg)
```

AST · строки 73–79

```
74 Если (f->is_repeated())
75   Возвращает msg.GetReflection()->FieldSize(msg, f)
76 Иначе
77   Возвращает msg.GetReflection()->HasField(msg, f) ? 1 : 0
```

<a id="sym-1890027"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 81 · function

```
absl::StatusOr<float> google::protobuf::json_internal::UnparseProto2Descriptor::GetFloat(Field f)
```

Возвращает результат f->default_value_float без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает f->default_value_float()
```

<a id="sym-1890028"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 85 · function

```
absl::StatusOr<double> google::protobuf::json_internal::UnparseProto2Descriptor::GetDouble(Field f)
```

Возвращает результат f->default_value_double без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает f->default_value_double()
```

<a id="sym-1890029"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 89 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetInt32(Field f)
```

Возвращает результат f->default_value_int32 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает f->default_value_int32()
```

<a id="sym-1890030"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 93 · function

```
absl::StatusOr<uint32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt32(Field f)
```

Возвращает результат f->default_value_uint32 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает f->default_value_uint32()
```

<a id="sym-1890031"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 97 · function

```
absl::StatusOr<int64_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetInt64(Field f)
```

Возвращает результат f->default_value_int64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает f->default_value_int64()
```

<a id="sym-1890032"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 101 · function

```
absl::StatusOr<uint64_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt64(Field f)
```

Возвращает результат f->default_value_uint64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает f->default_value_uint64()
```

<a id="sym-1890033"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 105 · function

```
absl::StatusOr<bool> google::protobuf::json_internal::UnparseProto2Descriptor::GetBool(Field f)
```

Возвращает результат f->default_value_bool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает f->default_value_bool()
```

<a id="sym-1890034"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 109 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetEnumValue(Field f)
```

AST · строки 109–111

```
110 Возвращает f->default_value_enum()->number()
```

<a id="sym-1890035"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 113 · function

```
absl::StatusOr<absl::string_view> google::protobuf::json_internal::UnparseProto2Descriptor::GetString(Field f,std::string & scratch)
```

Возвращает результат f->default_value_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает f->default_value_string()
```

<a id="sym-1890036"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 118 · function

```
absl::StatusOr<const Msg * > google::protobuf::json_internal::UnparseProto2Descriptor::GetMessage(Field f)
```

Возвращает результат absl::InternalError с аргументами "message fields cannot have defaults". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает absl::InternalError("message fields cannot have defaults")
```

<a id="sym-1890037"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 122 · function

```
absl::StatusOr<float> google::protobuf::json_internal::UnparseProto2Descriptor::GetFloat(Field f,const Msg & msg)
```

AST · строки 122–124

```
123 Возвращает msg.GetReflection()->GetFloat(msg, f)
```

<a id="sym-1890038"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 126 · function

```
absl::StatusOr<double> google::protobuf::json_internal::UnparseProto2Descriptor::GetDouble(Field f,const Msg & msg)
```

AST · строки 126–128

```
127 Возвращает msg.GetReflection()->GetDouble(msg, f)
```

<a id="sym-1890039"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 130 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetInt32(Field f,const Msg & msg)
```

AST · строки 130–132

```
131 Возвращает msg.GetReflection()->GetInt32(msg, f)
```

<a id="sym-1890040"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 134 · function

```
absl::StatusOr<uint32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt32(Field f,const Msg & msg)
```

AST · строки 134–136

```
135 Возвращает msg.GetReflection()->GetUInt32(msg, f)
```

<a id="sym-1890041"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 138 · function

```
absl::StatusOr<int64_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetInt64(Field f,const Msg & msg)
```

AST · строки 138–140

```
139 Возвращает msg.GetReflection()->GetInt64(msg, f)
```

<a id="sym-1890042"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 142 · function

```
absl::StatusOr<uint64_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt64(Field f,const Msg & msg)
```

AST · строки 142–144

```
143 Возвращает msg.GetReflection()->GetUInt64(msg, f)
```

<a id="sym-1890043"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 146 · function

```
absl::StatusOr<bool> google::protobuf::json_internal::UnparseProto2Descriptor::GetBool(Field f,const Msg & msg)
```

AST · строки 146–148

```
147 Возвращает msg.GetReflection()->GetBool(msg, f)
```

<a id="sym-1890044"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 150 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetEnumValue(Field f,const Msg & msg)
```

AST · строки 150–152

```
151 Возвращает msg.GetReflection()->GetEnumValue(msg, f)
```

<a id="sym-1890045"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 154 · function

```
absl::StatusOr<absl::string_view> google::protobuf::json_internal::UnparseProto2Descriptor::GetString(Field f,std::string & scratch,const Msg & msg)
```

AST · строки 154–158

```
157 Возвращает msg.GetReflection()->GetStringReference(msg, f, &scratch)
```

<a id="sym-1890046"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 160 · function

```
absl::StatusOr<const Msg * > google::protobuf::json_internal::UnparseProto2Descriptor::GetMessage(Field f,const Msg & msg)
```

AST · строки 160–162

```
161 Возвращает &msg.GetReflection()->GetMessage(msg, f)
```

<a id="sym-1890047"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 164 · function

```
absl::StatusOr<float> google::protobuf::json_internal::UnparseProto2Descriptor::GetFloat(Field f,const Msg & msg,size_t idx)
```

AST · строки 164–166

```
165 Возвращает msg.GetReflection()->GetRepeatedFloat(msg, f, idx)
```

<a id="sym-1890048"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 168 · function

```
absl::StatusOr<double> google::protobuf::json_internal::UnparseProto2Descriptor::GetDouble(Field f,const Msg & msg,size_t idx)
```

AST · строки 168–170

```
169 Возвращает msg.GetReflection()->GetRepeatedDouble(msg, f, idx)
```

<a id="sym-1890049"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 172 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetInt32(Field f,const Msg & msg,size_t idx)
```

AST · строки 172–174

```
173 Возвращает msg.GetReflection()->GetRepeatedInt32(msg, f, idx)
```

<a id="sym-1890050"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 176 · function

```
absl::StatusOr<uint32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt32(Field f,const Msg & msg,size_t idx)
```

AST · строки 176–179

```
178 Возвращает msg.GetReflection()->GetRepeatedUInt32(msg, f, idx)
```

<a id="sym-1890051"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 181 · function

```
absl::StatusOr<int64_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetInt64(Field f,const Msg & msg,size_t idx)
```

AST · строки 181–183

```
182 Возвращает msg.GetReflection()->GetRepeatedInt64(msg, f, idx)
```

<a id="sym-1890052"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 185 · function

```
absl::StatusOr<uint64_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetUInt64(Field f,const Msg & msg,size_t idx)
```

AST · строки 185–188

```
187 Возвращает msg.GetReflection()->GetRepeatedUInt64(msg, f, idx)
```

<a id="sym-1890053"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 190 · function

```
absl::StatusOr<bool> google::protobuf::json_internal::UnparseProto2Descriptor::GetBool(Field f,const Msg & msg,size_t idx)
```

AST · строки 190–192

```
191 Возвращает msg.GetReflection()->GetRepeatedBool(msg, f, idx)
```

<a id="sym-1890054"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 194 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto2Descriptor::GetEnumValue(Field f,const Msg & msg,size_t idx)
```

AST · строки 194–197

```
196 Возвращает msg.GetReflection()->GetRepeatedEnumValue(msg, f, idx)
```

<a id="sym-1890055"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 199 · function

```
absl::StatusOr<absl::string_view> google::protobuf::json_internal::UnparseProto2Descriptor::GetString(Field f,std::string & scratch,const Msg & msg,size_t idx)
```

AST · строки 199–205

```
203 Возвращает msg.GetReflection()->GetRepeatedStringReference(msg, f, idx, &scratch)
```

<a id="sym-1890056"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 207 · function

```
absl::StatusOr<const Msg * > google::protobuf::json_internal::UnparseProto2Descriptor::GetMessage(Field f,const Msg & msg,size_t idx)
```

AST · строки 207–210

```
209 Возвращает &msg.GetReflection()->GetRepeatedMessage(msg, f, idx)
```

<a id="sym-1890057"></a>

## google::protobuf::json_internal::UnparseProto2Descriptor::WithDecodedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 213 · function

```
absl::Status google::protobuf::json_internal::UnparseProto2Descriptor::WithDecodedMessage(const Desc & desc,absl::string_view data,F body)
```

AST · строки 213–223

```
215 Объявляет — DynamicMessageFactory factory;
216 Объявляет — std::unique_ptr<Message> unerased(factory.GetPrototype(&desc)->New());
217 Вызывает unerased->ParsePartialFromString(data)
221 Объявляет — const Msg& ref = *unerased;
222 Возвращает body(ref)
```

<a id="sym-1890058"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetDesc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 229 · function

```
const Desc & google::protobuf::json_internal::UnparseProto3Type::GetDesc(const Msg & msg)
```

Возвращает результат msg.desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–229

```
229 Возвращает msg.desc()
```

<a id="sym-1890059"></a>

## google::protobuf::json_internal::UnparseProto3Type::FindAndAppendExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 231 · function

```
void google::protobuf::json_internal::UnparseProto3Type::FindAndAppendExtensions(const Msg &,std::vector<Field> &)
```

AST · строки 231–233

```
231 Пустое тело функции.
```

<a id="sym-1890060"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 235 · function

```
size_t google::protobuf::json_internal::UnparseProto3Type::GetSize(Field f,const Msg & msg)
```

AST · строки 235–237

```
236 Возвращает msg.Count(f->proto().number())
```

<a id="sym-1890061"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 239 · function

```
absl::StatusOr<float> google::protobuf::json_internal::UnparseProto3Type::GetFloat(Field f)
```

AST · строки 239–249

```
240 Если (f->proto().default_value().empty())
241   Возвращает 0.0
243 Объявляет — float x;
244 Если (!absl::SimpleAtof(f->proto().default_value(), &x))
245   Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
248 Возвращает x
```

<a id="sym-1890062"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 251 · function

```
absl::StatusOr<double> google::protobuf::json_internal::UnparseProto3Type::GetDouble(Field f)
```

AST · строки 251–261

```
252 Если (f->proto().default_value().empty())
253   Возвращает 0.0
255 Объявляет — double x;
256 Если (!absl::SimpleAtod(f->proto().default_value(), &x))
257   Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
260 Возвращает x
```

<a id="sym-1890063"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 263 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto3Type::GetInt32(Field f)
```

AST · строки 263–273

```
264 Если (f->proto().default_value().empty())
265   Возвращает 0
267 Объявляет — int32_t x;
268 Если (!absl::SimpleAtoi(f->proto().default_value(), &x))
269   Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
272 Возвращает x
```

<a id="sym-1890064"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 275 · function

```
absl::StatusOr<uint32_t> google::protobuf::json_internal::UnparseProto3Type::GetUInt32(Field f)
```

AST · строки 275–285

```
276 Если (f->proto().default_value().empty())
277   Возвращает 0
279 Объявляет — uint32_t x;
280 Если (!absl::SimpleAtoi(f->proto().default_value(), &x))
281   Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
284 Возвращает x
```

<a id="sym-1890065"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 287 · function

```
absl::StatusOr<int64_t> google::protobuf::json_internal::UnparseProto3Type::GetInt64(Field f)
```

AST · строки 287–297

```
288 Если (f->proto().default_value().empty())
289   Возвращает 0
291 Объявляет — int64_t x;
292 Если (!absl::SimpleAtoi(f->proto().default_value(), &x))
293   Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
296 Возвращает x
```

<a id="sym-1890066"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 299 · function

```
absl::StatusOr<uint64_t> google::protobuf::json_internal::UnparseProto3Type::GetUInt64(Field f)
```

AST · строки 299–309

```
300 Если (f->proto().default_value().empty())
301   Возвращает 0
303 Объявляет — uint64_t x;
304 Если (!absl::SimpleAtoi(f->proto().default_value(), &x))
305   Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
308 Возвращает x
```

<a id="sym-1890067"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 311 · function

```
absl::StatusOr<bool> google::protobuf::json_internal::UnparseProto3Type::GetBool(Field f)
```

AST · строки 311–322

```
312 Если (f->proto().default_value().empty())
313   Возвращает false
314 Иначе
314   Если (f->proto().default_value() == "false")
315     Возвращает false
316   Иначе
316     Если (f->proto().default_value() == "true")
317       Возвращает true
318     Иначе
319       Возвращает absl::InternalError(absl::StrCat( "bad default value in type.proto: ", f->parent().proto().name()))
```

<a id="sym-1890068"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 324 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto3Type::GetEnumValue(Field f)
```

AST · строки 324–333

```
325 Если (f->proto().default_value().empty())
326   Объявляет — auto e = f->EnumType();
327   Вызывает RETURN_IF_ERROR(e.status())
329   Возвращает (**e).proto().enumvalue(0).number()
331 Возвращает EnumNumberByName(f, f->proto().default_value(), /*case_insensitive=*/false)
```

<a id="sym-1890069"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 335 · function

```
absl::StatusOr<absl::string_view> google::protobuf::json_internal::UnparseProto3Type::GetString(Field f,std::string & scratch)
```

AST · строки 335–339

```
337 Вызывает absl::CUnescape(f->proto().default_value(), &scratch)
338 Возвращает scratch
```

<a id="sym-1890070"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 341 · function

```
absl::StatusOr<const Msg * > google::protobuf::json_internal::UnparseProto3Type::GetMessage(Field f)
```

Возвращает результат absl::InternalError с аргументами "message fields cannot have defaults". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–343

```
342 Возвращает absl::InternalError("message fields cannot have defaults")
```

<a id="sym-1890071"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 345 · function

```
absl::StatusOr<float> google::protobuf::json_internal::UnparseProto3Type::GetFloat(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 345–348

```
347 Возвращает msg.Get<float>(f->proto().number())[idx]
```

<a id="sym-1890072"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 350 · function

```
absl::StatusOr<double> google::protobuf::json_internal::UnparseProto3Type::GetDouble(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 350–353

```
352 Возвращает msg.Get<double>(f->proto().number())[idx]
```

<a id="sym-1890073"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 355 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto3Type::GetInt32(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 355–358

```
357 Возвращает msg.Get<int32_t>(f->proto().number())[idx]
```

<a id="sym-1890074"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 360 · function

```
absl::StatusOr<uint32_t> google::protobuf::json_internal::UnparseProto3Type::GetUInt32(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 360–363

```
362 Возвращает msg.Get<uint32_t>(f->proto().number())[idx]
```

<a id="sym-1890075"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 365 · function

```
absl::StatusOr<int64_t> google::protobuf::json_internal::UnparseProto3Type::GetInt64(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 365–368

```
367 Возвращает msg.Get<int64_t>(f->proto().number())[idx]
```

<a id="sym-1890076"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 370 · function

```
absl::StatusOr<uint64_t> google::protobuf::json_internal::UnparseProto3Type::GetUInt64(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 370–373

```
372 Возвращает msg.Get<uint64_t>(f->proto().number())[idx]
```

<a id="sym-1890077"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 375 · function

```
absl::StatusOr<bool> google::protobuf::json_internal::UnparseProto3Type::GetBool(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 375–377

```
376 Возвращает msg.Get<Msg::Bool>(f->proto().number())[idx] == Msg::kTrue
```

<a id="sym-1890078"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 379 · function

```
absl::StatusOr<int32_t> google::protobuf::json_internal::UnparseProto3Type::GetEnumValue(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 379–382

```
381 Возвращает msg.Get<int32_t>(f->proto().number())[idx]
```

<a id="sym-1890079"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 384 · function

```
absl::StatusOr<absl::string_view> google::protobuf::json_internal::UnparseProto3Type::GetString(Field f,std::string & scratch,const Msg & msg,size_t idx=0)
```

AST · строки 384–389

```
388 Возвращает msg.Get<std::string>(f->proto().number())[idx]
```

<a id="sym-1890080"></a>

## google::protobuf::json_internal::UnparseProto3Type::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 391 · function

```
absl::StatusOr<const Msg * > google::protobuf::json_internal::UnparseProto3Type::GetMessage(Field f,const Msg & msg,size_t idx=0)
```

AST · строки 391–394

```
393 Возвращает &msg.Get<Msg>(f->proto().number())[idx]
```

<a id="sym-1890081"></a>

## google::protobuf::json_internal::UnparseProto3Type::WithDecodedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/unparser_traits.h, строка 397 · function

```
absl::Status google::protobuf::json_internal::UnparseProto3Type::WithDecodedMessage(const Desc & desc,absl::string_view data,F body)
```

AST · строки 397–408

```
399 Объявляет — io::CodedInputStream stream(reinterpret_cast<const uint8_t*>(data.data()), data.size());
401 Объявляет — auto unerased = Msg::ParseFromStream(&desc, stream);
402 Вызывает RETURN_IF_ERROR(unerased.status())
406 Объявляет — const Msg& ref = *unerased;
407 Возвращает body(ref)
```

<a id="sym-1890082"></a>

## google::protobuf::json_internal::SizeVisitor::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 44 · function

```
size_t google::protobuf::json_internal::SizeVisitor::operator ()(const std::vector<T> & x)
```

Возвращает результат x.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает x.size()
```

<a id="sym-1890083"></a>

## google::protobuf::json_internal::SizeVisitor::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 49 · function

```
size_t google::protobuf::json_internal::SizeVisitor::operator ()(const T & x)
```

AST · строки 49–51

```
50 Возвращает 1
```

<a id="sym-1890084"></a>

## google::protobuf::json_internal::ResolverPool::Field::Field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 63 · prototype

```
google::protobuf::json_internal::ResolverPool::Field::Field(const Field &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890085"></a>

## google::protobuf::json_internal::ResolverPool::Field::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 64 · prototype

```
Field & google::protobuf::json_internal::ResolverPool::Field::operator =(const Field &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890086"></a>

## google::protobuf::json_internal::ResolverPool::Field::MessageType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 66 · prototype

```
absl::StatusOr<const Message * > google::protobuf::json_internal::ResolverPool::Field::MessageType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890087"></a>

## google::protobuf::json_internal::ResolverPool::Field::EnumType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 67 · prototype

```
absl::StatusOr<const Enum * > google::protobuf::json_internal::ResolverPool::Field::EnumType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890088"></a>

## google::protobuf::json_internal::ResolverPool::Field::parent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 69 · function

```
const Message & google::protobuf::json_internal::ResolverPool::Field::parent() const
```

Границы Ctags · строки 69–69

```
69 Возвращает *parent_
```

<a id="sym-1890089"></a>

## google::protobuf::json_internal::ResolverPool::Field::proto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 70 · function

```
const google::protobuf::Field & google::protobuf::json_internal::ResolverPool::Field::proto() const
```

Границы Ctags · строки 70–70

```
70 Возвращает *raw_
```

<a id="sym-1890090"></a>

## google::protobuf::json_internal::ResolverPool::Field::Field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 75 · prototype

```
google::protobuf::json_internal::ResolverPool::Field::Field()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890091"></a>

## google::protobuf::json_internal::ResolverPool::Message::Message

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 85 · prototype

```
google::protobuf::json_internal::ResolverPool::Message::Message(const Message &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890092"></a>

## google::protobuf::json_internal::ResolverPool::Message::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 86 · prototype

```
Message & google::protobuf::json_internal::ResolverPool::Message::operator =(const Message &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890093"></a>

## google::protobuf::json_internal::ResolverPool::Message::FieldsByIndex

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 88 · prototype

```
absl::Span<const Field> google::protobuf::json_internal::ResolverPool::Message::FieldsByIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890094"></a>

## google::protobuf::json_internal::ResolverPool::Message::FindField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 89 · prototype

```
const Field * google::protobuf::json_internal::ResolverPool::Message::FindField(absl::string_view name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890095"></a>

## google::protobuf::json_internal::ResolverPool::Message::FindField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 90 · prototype

```
const Field * google::protobuf::json_internal::ResolverPool::Message::FindField(int32_t number) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890096"></a>

## google::protobuf::json_internal::ResolverPool::Message::proto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 92 · function

```
const google::protobuf::Type & google::protobuf::json_internal::ResolverPool::Message::proto() const
```

Границы Ctags · строки 92–92

```
92 Возвращает raw_
```

<a id="sym-1890097"></a>

## google::protobuf::json_internal::ResolverPool::Message::pool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 93 · function

```
ResolverPool * google::protobuf::json_internal::ResolverPool::Message::pool() const
```

AST · строки 93–93

```
93 Возвращает pool_
```

<a id="sym-1890098"></a>

## google::protobuf::json_internal::ResolverPool::Message::Message

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 98 · function

```
google::protobuf::json_internal::ResolverPool::Message::Message(ResolverPool * pool)
```

AST · строки 98–98

```
98 Инициализирует — : pool_(pool)
98 Пустое тело функции.
```

<a id="sym-1890099"></a>

## google::protobuf::json_internal::ResolverPool::Enum::Enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 110 · prototype

```
google::protobuf::json_internal::ResolverPool::Enum::Enum(const Enum &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890100"></a>

## google::protobuf::json_internal::ResolverPool::Enum::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 111 · prototype

```
Enum & google::protobuf::json_internal::ResolverPool::Enum::operator =(const Enum &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890101"></a>

## google::protobuf::json_internal::ResolverPool::Enum::proto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 113 · function

```
const google::protobuf::Enum & google::protobuf::json_internal::ResolverPool::Enum::proto() const
```

Границы Ctags · строки 113–113

```
113 Возвращает raw_
```

<a id="sym-1890102"></a>

## google::protobuf::json_internal::ResolverPool::Enum::pool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 114 · function

```
ResolverPool * google::protobuf::json_internal::ResolverPool::Enum::pool() const
```

AST · строки 114–114

```
114 Возвращает pool_
```

<a id="sym-1890103"></a>

## google::protobuf::json_internal::ResolverPool::Enum::Enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 119 · function

```
google::protobuf::json_internal::ResolverPool::Enum::Enum(ResolverPool * pool)
```

AST · строки 119–119

```
119 Инициализирует — : pool_(pool)
119 Пустое тело функции.
```

<a id="sym-1890104"></a>

## google::protobuf::json_internal::ResolverPool::ResolverPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 127 · function

```
google::protobuf::json_internal::ResolverPool::ResolverPool(google::protobuf::util::TypeResolver * resolver)
```

AST · строки 127–128

```
128 Инициализирует — : resolver_(resolver)
128 Пустое тело функции.
```

<a id="sym-1890105"></a>

## google::protobuf::json_internal::ResolverPool::ResolverPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 130 · prototype

```
google::protobuf::json_internal::ResolverPool::ResolverPool(const ResolverPool &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890106"></a>

## google::protobuf::json_internal::ResolverPool::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 131 · prototype

```
ResolverPool & google::protobuf::json_internal::ResolverPool::operator =(const ResolverPool &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890107"></a>

## google::protobuf::json_internal::ResolverPool::FindMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 133 · prototype

```
absl::StatusOr<const Message * > google::protobuf::json_internal::ResolverPool::FindMessage(absl::string_view url)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890108"></a>

## google::protobuf::json_internal::ResolverPool::FindEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 134 · prototype

```
absl::StatusOr<const Enum * > google::protobuf::json_internal::ResolverPool::FindEnum(absl::string_view url)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890109"></a>

## google::protobuf::json_internal::UntypedMessage::UntypedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 158 · prototype

```
google::protobuf::json_internal::UntypedMessage::UntypedMessage(const UntypedMessage &)
```

Явное объявление · строки 158–158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890110"></a>

## google::protobuf::json_internal::UntypedMessage::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 159 · prototype

```
UntypedMessage & google::protobuf::json_internal::UntypedMessage::operator =(const UntypedMessage &)
```

Явное объявление · строки 159–159

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890111"></a>

## google::protobuf::json_internal::UntypedMessage::UntypedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 160 · prototype

```
google::protobuf::json_internal::UntypedMessage::UntypedMessage(UntypedMessage &&)
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890112"></a>

## google::protobuf::json_internal::UntypedMessage::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 161 · prototype

```
UntypedMessage & google::protobuf::json_internal::UntypedMessage::operator =(UntypedMessage &&)
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1890113"></a>

## google::protobuf::json_internal::UntypedMessage::ParseFromStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 164 · function

```
absl::StatusOr<UntypedMessage> google::protobuf::json_internal::UntypedMessage::ParseFromStream(const ResolverPool::Message * desc,io::CodedInputStream & stream)
```

AST · строки 164–169

```
166 Объявляет — UntypedMessage msg(std::move(desc));
167 Вызывает RETURN_IF_ERROR(msg.Decode(stream))
168 Возвращает std::move(msg)
```

<a id="sym-1890114"></a>

## google::protobuf::json_internal::UntypedMessage::Count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 174 · function

```
size_t google::protobuf::json_internal::UntypedMessage::Count(int32_t field_number) const
```

AST · строки 174–181

```
175 Объявляет — auto it = fields_.find(field_number);
176 Если (it == fields_.end())
177   Возвращает 0
180 Возвращает absl::visit(SizeVisitor{}, it->second)
```

<a id="sym-1890115"></a>

## google::protobuf::json_internal::UntypedMessage::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 190 · function

```
absl::Span<const T> google::protobuf::json_internal::UntypedMessage::Get(int32_t field_number) const
```

AST · строки 190–205

```
191 Объявляет — auto it = fields_.find(field_number);
192 Если (it == fields_.end())
193   Возвращает {}
196 Если (auto* val = absl::get_if<T>(&it->second))
197   Возвращает absl::Span<const T>(val, 1)
198 Иначе
198   Если (auto* vec = absl::get_if<std::vector<T>>(&it->second))
199     Возвращает *vec
200   Иначе
201     Операция — ABSL_CHECK(false) << "wrong type for UntypedMessage::Get(" << field_number << ")"
203     Возвращает {}
```

<a id="sym-1890116"></a>

## google::protobuf::json_internal::UntypedMessage::desc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 207 · function

```
const ResolverPool::Message & google::protobuf::json_internal::UntypedMessage::desc() const
```

Границы Ctags · строки 207–207

```
207 Возвращает *desc_
```

<a id="sym-1890117"></a>

## google::protobuf::json_internal::UntypedMessage::UntypedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 212 · function

```
google::protobuf::json_internal::UntypedMessage::UntypedMessage(const ResolverPool::Message * desc)
```

AST · строки 212–212

```
212 Инициализирует — : desc_(desc)
212 Пустое тело функции.
```

<a id="sym-1890118"></a>

## google::protobuf::json_internal::UntypedMessage::Decode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 214 · prototype

```
absl::Status google::protobuf::json_internal::UntypedMessage::Decode(io::CodedInputStream & stream,absl::optional<int32_t> current_group=absl::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890119"></a>

## google::protobuf::json_internal::UntypedMessage::DecodeVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 217 · prototype

```
absl::Status google::protobuf::json_internal::UntypedMessage::DecodeVarint(io::CodedInputStream & stream,const ResolverPool::Field & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890120"></a>

## google::protobuf::json_internal::UntypedMessage::Decode64Bit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 219 · prototype

```
absl::Status google::protobuf::json_internal::UntypedMessage::Decode64Bit(io::CodedInputStream & stream,const ResolverPool::Field & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890121"></a>

## google::protobuf::json_internal::UntypedMessage::Decode32Bit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 221 · prototype

```
absl::Status google::protobuf::json_internal::UntypedMessage::Decode32Bit(io::CodedInputStream & stream,const ResolverPool::Field & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890122"></a>

## google::protobuf::json_internal::UntypedMessage::DecodeDelimited

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 223 · prototype

```
absl::Status google::protobuf::json_internal::UntypedMessage::DecodeDelimited(io::CodedInputStream & stream,const ResolverPool::Field & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890123"></a>

## google::protobuf::json_internal::UntypedMessage::InsertField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/untyped_message.h, строка 227 · prototype

```
absl::Status google::protobuf::json_internal::UntypedMessage::InsertField(const ResolverPool::Field & field,T && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890124"></a>

## google::protobuf::json_internal::EachInner

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 62 · function

```
void google::protobuf::json_internal::EachInner(const Tuple & value,F f,std::index_sequence<i...>)
```

AST · строки 62–66

```
63 Объявляет — int ignored[] = { (f(std::get<i>(value)), 0)...};
65 Операция — (void)ignored
```

<a id="sym-1890125"></a>

## google::protobuf::json_internal::Each

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 70 · function

```
void google::protobuf::json_internal::Each(const Tuple & value,F f)
```

AST · строки 70–73

```
71 Вызывает EachInner(value, f, std::make_index_sequence<std::tuple_size<Tuple>::value>())
```

<a id="sym-1890126"></a>

## google::protobuf::json_internal::MakeQuoted

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 83 · function

```
Quoted<T...> google::protobuf::json_internal::MakeQuoted(T...t)
```

AST · строки 83–85

```
84 Возвращает Quoted<T...>{std::make_tuple(t...)}
```

<a id="sym-1890127"></a>

## google::protobuf::json_internal::JsonWriter::JsonWriter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 89 · function

```
google::protobuf::json_internal::JsonWriter::JsonWriter(io::ZeroCopyOutputStream * out,WriterOptions options)
```

AST · строки 89–90

```
90 Инициализирует — : sink_(out), options_(options)
90 Пустое тело функции.
```

<a id="sym-1890128"></a>

## google::protobuf::json_internal::JsonWriter::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 92 · function

```
const WriterOptions & google::protobuf::json_internal::JsonWriter::options() const
```

Границы Ctags · строки 92–92

```
92 Возвращает options_
```

<a id="sym-1890129"></a>

## google::protobuf::json_internal::JsonWriter::Push

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 94 · function

```
void google::protobuf::json_internal::JsonWriter::Push()
```

AST · строки 94–94

```
94 Операция — ++indent_
```

<a id="sym-1890130"></a>

## google::protobuf::json_internal::JsonWriter::Pop

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 95 · function

```
void google::protobuf::json_internal::JsonWriter::Pop()
```

AST · строки 95–95

```
95 Операция — --indent_
```

<a id="sym-1890131"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 104 · function

```
void google::protobuf::json_internal::JsonWriter::Write(absl::string_view str)
```

AST · строки 104–104

```
104 Вызывает sink_.Append(str.data(), str.size())
```

<a id="sym-1890132"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 106 · function

```
void google::protobuf::json_internal::JsonWriter::Write(char c)
```

Передаёт управление sink_.Append с аргументами &c, 1. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает sink_.Append(&c, 1)
```

<a id="sym-1890133"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 110 · function

```
void google::protobuf::json_internal::JsonWriter::Write(double val)
```

AST · строки 110–114

```
111 Если (!MaybeWriteSpecialFp(val))
112   Вызывает Write(io::SimpleDtoa(val))
```

<a id="sym-1890134"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 116 · function

```
void google::protobuf::json_internal::JsonWriter::Write(float val)
```

AST · строки 116–120

```
117 Если (!MaybeWriteSpecialFp(val))
118   Вызывает Write(io::SimpleFtoa(val))
```

<a id="sym-1890135"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 122 · function

```
void google::protobuf::json_internal::JsonWriter::Write(int32_t val)
```

AST · строки 122–127

```
123 Объявляет — char buf[22];
124 Объявляет — int len = absl::SNPrintF(buf, sizeof(buf), "%d", val);
125 Объявляет — absl::string_view view(buf, static_cast<size_t>(len));
126 Вызывает Write(view)
```

<a id="sym-1890136"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 129 · function

```
void google::protobuf::json_internal::JsonWriter::Write(uint32_t val)
```

AST · строки 129–134

```
130 Объявляет — char buf[22];
131 Объявляет — int len = absl::SNPrintF(buf, sizeof(buf), "%d", val);
132 Объявляет — absl::string_view view(buf, static_cast<size_t>(len));
133 Вызывает Write(view)
```

<a id="sym-1890137"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 136 · function

```
void google::protobuf::json_internal::JsonWriter::Write(int64_t val)
```

AST · строки 136–141

```
137 Объявляет — char buf[22];
138 Объявляет — int len = absl::SNPrintF(buf, sizeof(buf), "%d", val);
139 Объявляет — absl::string_view view(buf, static_cast<size_t>(len));
140 Вызывает Write(view)
```

<a id="sym-1890138"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 143 · function

```
void google::protobuf::json_internal::JsonWriter::Write(uint64_t val)
```

AST · строки 143–148

```
144 Объявляет — char buf[22];
145 Объявляет — int len = absl::SNPrintF(buf, sizeof(buf), "%d", val);
146 Объявляет — absl::string_view view(buf, static_cast<size_t>(len));
147 Вызывает Write(view)
```

<a id="sym-1890139"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 151 · function

```
void google::protobuf::json_internal::JsonWriter::Write(Quoted<Ts...> val)
```

AST · строки 151–155

```
152 Вызывает Write('"')
153 Вызывает Each(val.value, [this](auto x) { this->WriteQuoted(x); })
154 Вызывает Write('"')
```

<a id="sym-1890140"></a>

## google::protobuf::json_internal::JsonWriter::Write::__anondb478e560102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 153 · function

```
google::protobuf::json_internal::JsonWriter::Write::__anondb478e560102(auto x)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Вызывает this->WriteQuoted(x)
```

<a id="sym-1890141"></a>

## google::protobuf::json_internal::JsonWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 158 · function

```
std::enable_if<sizeof...(Ts)!=1,void>::type google::protobuf::json_internal::JsonWriter::Write(Ts...args)
```

AST · строки 158–163

```
162 Вызывает Each(std::make_tuple(args...), [this](auto x) { this->Write(x); })
```

<a id="sym-1890142"></a>

## google::protobuf::json_internal::JsonWriter::Write::__anondb478e560202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 162 · function

```
google::protobuf::json_internal::JsonWriter::Write::__anondb478e560202(auto x)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [this]
162 Вызывает this->Write(x)
```

<a id="sym-1890143"></a>

## google::protobuf::json_internal::JsonWriter::Whitespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 165 · function

```
void google::protobuf::json_internal::JsonWriter::Whitespace(absl::string_view ws)
```

AST · строки 165–169

```
166 Если (options_.add_whitespace)
167   Вызывает Write(ws)
```

<a id="sym-1890144"></a>

## google::protobuf::json_internal::JsonWriter::NewLine

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 171 · function

```
void google::protobuf::json_internal::JsonWriter::NewLine()
```

AST · строки 171–176

```
172 Вызывает Whitespace("\n")
173 Цикл — for (int i = 0; i < indent_; ++i)
174   Вызывает Whitespace(" ")
```

<a id="sym-1890145"></a>

## google::protobuf::json_internal::JsonWriter::WriteComma

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 178 · function

```
void google::protobuf::json_internal::JsonWriter::WriteComma(bool & is_first)
```

AST · строки 178–184

```
179 Если (is_first)
180   Записывает в is_first значение false
181   Завершает вызов без значения
183 Вызывает Write(",")
```

<a id="sym-1890146"></a>

## google::protobuf::json_internal::JsonWriter::WriteBase64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 186 · prototype

```
void google::protobuf::json_internal::JsonWriter::WriteBase64(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890147"></a>

## google::protobuf::json_internal::JsonWriter::ScratchBuf

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 190 · function

```
std::string & google::protobuf::json_internal::JsonWriter::ScratchBuf()
```

Границы Ctags · строки 190–190

```
190 Возвращает scratch_buf_
```

<a id="sym-1890148"></a>

## google::protobuf::json_internal::JsonWriter::WriteQuoted

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 194 · function

```
void google::protobuf::json_internal::JsonWriter::WriteQuoted(T val)
```

Передаёт управление Write с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 194–196

```
195 Вызывает Write(val)
```

<a id="sym-1890149"></a>

## google::protobuf::json_internal::JsonWriter::WriteQuoted

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 198 · function

```
void google::protobuf::json_internal::JsonWriter::WriteQuoted(absl::string_view val)
```

Передаёт управление WriteEscapedUtf8 с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает WriteEscapedUtf8(val)
```

<a id="sym-1890150"></a>

## google::protobuf::json_internal::JsonWriter::MaybeWriteSpecialFp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 202 · prototype

```
bool google::protobuf::json_internal::JsonWriter::MaybeWriteSpecialFp(double val)
```

Комментарий исходника

```
Tries to write a non-finite double if necessary; returns false if
nothing was written.
```

<a id="sym-1890151"></a>

## google::protobuf::json_internal::JsonWriter::WriteEscapedUtf8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 204 · prototype

```
void google::protobuf::json_internal::JsonWriter::WriteEscapedUtf8(absl::string_view str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 198](symbols-1891.md#sym-1890149)

<a id="sym-1890152"></a>

## google::protobuf::json_internal::JsonWriter::WriteUEscape

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/writer.h, строка 205 · prototype

```
void google::protobuf::json_internal::JsonWriter::WriteUEscape(uint16_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890153"></a>

## google::protobuf::json_internal::BufferingGuard::BufferingGuard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 43 · prototype

```
google::protobuf::json_internal::BufferingGuard::BufferingGuard(ZeroCopyBufferedStream * owner=nullptr)
```

[Разбор связанной реализации](symbols-1891.md#sym-1890182)

<a id="sym-1890154"></a>

## google::protobuf::json_internal::BufferingGuard::~BufferingGuard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 44 · prototype

```
google::protobuf::json_internal::BufferingGuard::~BufferingGuard()
```

[Разбор связанной реализации](symbols-1891.md#sym-1890183)

<a id="sym-1890155"></a>

## google::protobuf::json_internal::BufferingGuard::BufferingGuard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 46 · function

```
google::protobuf::json_internal::BufferingGuard::BufferingGuard(const BufferingGuard & other)
```

AST · строки 46–46

```
46 Инициализирует — : BufferingGuard(other.owner_)
46 Пустое тело функции.
```

<a id="sym-1890156"></a>

## google::protobuf::json_internal::BufferingGuard::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 47 · function

```
BufferingGuard & google::protobuf::json_internal::BufferingGuard::operator =(const BufferingGuard & other)
```

Границы Ctags · строки 47–51

```
48 Вызывает this->~BufferingGuard()
49 Операция — new (this) BufferingGuard(other)
50 Возвращает *this
```

<a id="sym-1890157"></a>

## google::protobuf::json_internal::MaybeOwnedString::MaybeOwnedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 66 · function

```
google::protobuf::json_internal::MaybeOwnedString::MaybeOwnedString(std::string value)
```

AST · строки 66–66

```
66 Инициализирует — : data_(std::move(value))
66 Пустое тело функции.
```

<a id="sym-1890158"></a>

## google::protobuf::json_internal::MaybeOwnedString::MaybeOwnedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 67 · function

```
google::protobuf::json_internal::MaybeOwnedString::MaybeOwnedString(ZeroCopyBufferedStream * stream,size_t start,size_t len,BufferingGuard token)
```

AST · строки 67–69

```
69 Инициализирует — : data_(StreamOwned{stream, start, len}), token_(token)
69 Пустое тело функции.
```

<a id="sym-1890159"></a>

## google::protobuf::json_internal::MaybeOwnedString::AsView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 72 · function

```
absl::string_view google::protobuf::json_internal::MaybeOwnedString::AsView() const
```

AST · строки 72–78

```
73 Если (auto* unowned = absl::get_if<StreamOwned>(&data_))
74   Возвращает unowned->AsView()
77 Возвращает absl::get<std::string>(data_)
```

<a id="sym-1890160"></a>

## google::protobuf::json_internal::MaybeOwnedString::operator absl::string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 80 · function

```
google::protobuf::json_internal::MaybeOwnedString::operator absl::string_view() const
```

Возвращает результат AsView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает AsView()
```

<a id="sym-1890161"></a>

## google::protobuf::json_internal::MaybeOwnedString::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 84 · function

```
std::string & google::protobuf::json_internal::MaybeOwnedString::ToString()
```

Границы Ctags · строки 84–91

```
85 Если (auto* unowned = absl::get_if<StreamOwned>(&data_))
86   Записывает в data_ значение std::string(unowned->AsView())
87   Записывает в token_ значение BufferingGuard{}
90 Возвращает absl::get<std::string>(data_)
```

<a id="sym-1890162"></a>

## google::protobuf::json_internal::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 94 · function

```
bool google::protobuf::json_internal::operator ==(const MaybeOwnedString & lhs,const String & rhs)
```

AST · строки 94–96

```
95 Возвращает lhs.AsView() == rhs
```

<a id="sym-1890163"></a>

## google::protobuf::json_internal::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 98 · function

```
bool google::protobuf::json_internal::operator !=(const MaybeOwnedString & lhs,const String & rhs)
```

AST · строки 98–100

```
99 Возвращает !(lhs == rhs)
```

<a id="sym-1890164"></a>

## google::protobuf::json_internal::MaybeOwnedString::StreamOwned::AsView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 106 · prototype

```
absl::string_view google::protobuf::json_internal::MaybeOwnedString::StreamOwned::AsView() const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890184)

<a id="sym-1890165"></a>

## google::protobuf::json_internal::Mark::UpToUnread

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 117 · prototype

```
MaybeOwnedString google::protobuf::json_internal::Mark::UpToUnread(size_t clip=0) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890185)

Комментарий исходника

```
Returns a maybe-owned string up to the unread bytes boundary, except for
the last `clip` bytes.
```

<a id="sym-1890166"></a>

## google::protobuf::json_internal::Mark::Discard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 120 · function

```
void google::protobuf::json_internal::Mark::Discard()
```

AST · строки 120–120

```
120 Записывает в guard_ значение BufferingGuard()
```

<a id="sym-1890167"></a>

## google::protobuf::json_internal::Mark::Mark

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 124 · function

```
google::protobuf::json_internal::Mark::Mark(size_t offset,BufferingGuard guard)
```

AST · строки 124–124

```
124 Инициализирует — : offset_(offset), guard_(guard)
124 Пустое тело функции.
```

<a id="sym-1890168"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::ZeroCopyBufferedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 135 · function

```
google::protobuf::json_internal::ZeroCopyBufferedStream::ZeroCopyBufferedStream(io::ZeroCopyInputStream * stream)
```

AST · строки 135–136

```
136 Инициализирует — : stream_(stream)
136 Пустое тело функции.
```

<a id="sym-1890169"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::AtEof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 142 · function

```
bool google::protobuf::json_internal::ZeroCopyBufferedStream::AtEof()
```

AST · строки 142–145

```
143 Операция — (void)BufferAtLeast(1)
144 Возвращает eof_
```

<a id="sym-1890170"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::Take

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 148 · function

```
absl::StatusOr<MaybeOwnedString> google::protobuf::json_internal::ZeroCopyBufferedStream::Take(size_t len)
```

AST · строки 148–155

```
149 Объявляет — auto buffering = BufferAtLeast(len);
150 Вызывает RETURN_IF_ERROR(buffering.status())
152 Объявляет — size_t start = cursor_;
153 Вызывает RETURN_IF_ERROR(Advance(len))
154 Возвращает MaybeOwnedString(this, start, len, *buffering)
```

<a id="sym-1890171"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::TakeWhile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 163 · prototype

```
absl::StatusOr<MaybeOwnedString> google::protobuf::json_internal::ZeroCopyBufferedStream::TakeWhile(Pred p)
```

[Разбор связанной реализации](symbols-1891.md#sym-1890186)

Комментарий исходника

```
Takes characters to form a string, according to the given predicate. Stops
early if an EOF is hit.

The predicate must have type `(int, char) -> bool`; the first argument
is the index of the character.
```

<a id="sym-1890172"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::BeginMark

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 172 · function

```
Mark google::protobuf::json_internal::ZeroCopyBufferedStream::BeginMark()
```

AST · строки 172–172

```
172 Возвращает Mark(cursor_, BufferingGuard(this))
```

<a id="sym-1890173"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::PeekChar

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 179 · function

```
char google::protobuf::json_internal::ZeroCopyBufferedStream::PeekChar()
```

AST · строки 179–182

```
180 Вызывает ABSL_DCHECK(!Unread().empty())
181 Возвращает Unread()[0]
```

<a id="sym-1890174"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::Advance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 185 · prototype

```
absl::Status google::protobuf::json_internal::ZeroCopyBufferedStream::Advance(size_t bytes)
```

Комментарий исходника

```
Advances the cursor by the given number of bytes.
```

<a id="sym-1890175"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::RawBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 192 · prototype

```
absl::string_view google::protobuf::json_internal::ZeroCopyBufferedStream::RawBuffer(size_t start,size_t len=absl::string_view::npos) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890187)

Комментарий исходника

```
Returns a view of the current buffer, which may be either the owned
`buf_` or the stream-owned `last_chunk_`.

The returned view is unstable: calling any function may invalidate it,
because there will not be a `BufferingGuard` to guard it.
```

<a id="sym-1890176"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::Unread

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 197 · function

```
absl::string_view google::protobuf::json_internal::ZeroCopyBufferedStream::Unread() const
```

Возвращает результат RawBuffer с аргументами cursor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает RawBuffer(cursor_)
```

<a id="sym-1890177"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::IsBuffering

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 199 · function

```
bool google::protobuf::json_internal::ZeroCopyBufferedStream::IsBuffering() const
```

AST · строки 199–199

```
199 Возвращает using_buf_
```

<a id="sym-1890178"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::BufferAtLeast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 205 · prototype

```
absl::StatusOr<BufferingGuard> google::protobuf::json_internal::ZeroCopyBufferedStream::BufferAtLeast(size_t bytes)
```

Комментарий исходника

```
Buffers at least `bytes` bytes ahead of the current cursor position,
possibly enabling buffering.

Returns an error if that many bytes could not be RawBuffer.
```

<a id="sym-1890179"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::UpRefBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 214 · function

```
void google::protobuf::json_internal::ZeroCopyBufferedStream::UpRefBuffer()
```

AST · строки 214–218

```
215 Если (outstanding_buffer_borrows_++ == 0)
216   Записывает в buffer_start_ значение cursor_
```

<a id="sym-1890180"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::DownRefBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 225 · prototype

```
void google::protobuf::json_internal::ZeroCopyBufferedStream::DownRefBuffer()
```

Комментарий исходника

```
Decrements the buffering refcount; calling this function if the refcount is
zero is undefined behavior.

This function should not be called directly; it is called automatically
by the destructor of `BufferingGuard`.
```

<a id="sym-1890181"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::ReadChunk

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 229 · prototype

```
bool google::protobuf::json_internal::ZeroCopyBufferedStream::ReadChunk()
```

Комментарий исходника

```
Obtains a new chunk from the underlying stream; returns whether there is
still more data to read.
```

<a id="sym-1890182"></a>

## google::protobuf::json_internal::BufferingGuard::BufferingGuard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 262 · function

```
google::protobuf::json_internal::BufferingGuard::BufferingGuard(ZeroCopyBufferedStream * owner)
```

AST · строки 262–267

```
263 Инициализирует — : owner_(owner)
264 Если (owner_ != nullptr)
265   Вызывает owner_->UpRefBuffer()
```

<a id="sym-1890183"></a>

## google::protobuf::json_internal::BufferingGuard::~BufferingGuard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 269 · function

```
google::protobuf::json_internal::BufferingGuard::~BufferingGuard()
```

AST · строки 269–274

```
270 Если (owner_ != nullptr)
271   Вызывает owner_->DownRefBuffer()
272   Записывает в owner_ значение nullptr
```

<a id="sym-1890184"></a>

## google::protobuf::json_internal::MaybeOwnedString::StreamOwned::AsView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 276 · function

```
absl::string_view google::protobuf::json_internal::MaybeOwnedString::StreamOwned::AsView() const
```

Возвращает результат stream->RawBuffer с аргументами start, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–278

```
277 Возвращает stream->RawBuffer(start, len)
```

<a id="sym-1890185"></a>

## google::protobuf::json_internal::Mark::UpToUnread

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 280 · function

```
MaybeOwnedString google::protobuf::json_internal::Mark::UpToUnread(size_t clip) const
```

Возвращает результат MaybeOwnedString с аргументами guard_.owner_, offset_, guard_.owner_->cursor_ - offset_ - clip, guard_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
281 Возвращает MaybeOwnedString(guard_.owner_, offset_, guard_.owner_->cursor_ - offset_ - clip, guard_)
```

<a id="sym-1890186"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::TakeWhile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 286 · function

```
absl::StatusOr<MaybeOwnedString> google::protobuf::json_internal::ZeroCopyBufferedStream::TakeWhile(Pred p)
```

AST · строки 286–301

```
287 Объявляет — size_t start = cursor_;
288 Объявляет — BufferingGuard guard(this);
289 Цикл с условием — while (true)
290   Если (!BufferAtLeast(1).ok())
292     Выходит из ближайшего цикла или switch — break;
294   Если (!p(cursor_ - start, PeekChar()))
295     Выходит из ближайшего цикла или switch — break;
297   Вызывает RETURN_IF_ERROR(Advance(1))
300 Возвращает MaybeOwnedString(this, start, cursor_ - start, guard)
```

<a id="sym-1890187"></a>

## google::protobuf::json_internal::ZeroCopyBufferedStream::RawBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/internal/zero_copy_buffered_stream.h, строка 303 · function

```
absl::string_view google::protobuf::json_internal::ZeroCopyBufferedStream::RawBuffer(size_t start,size_t len) const
```

AST · строки 303–326

```
305 Объявляет — absl::string_view view = last_chunk_;
306 Если (using_buf_)
307   Вызывает ABSL_DCHECK_LE(buffer_start_, start)
308   Обновляет start операцией -= с buffer_start_
309   Записывает в view значение absl::string_view(buf_.data(), buf_.size())
311 Ветка препроцессора — #if 0
314   Операция — ABSL_LOG(INFO) << absl::StreamFormat("%s(\"%s\")[%d:%d]/%d:%d @ %p", using_buf_ ? "buf_" : "last_chunk_", view, start, static_cast<int>(len), buffer_start_, cursor_, this)
319 Вызывает ABSL_DCHECK_LE(start, view.size())
320 Если (len == absl::string_view::npos)
321   Возвращает view.substr(start)
324 Вызывает ABSL_DCHECK_LE(start + len, view.size())
325 Возвращает view.substr(start, len)
```

<a id="sym-1890188"></a>

## google::protobuf::json::MessageToJsonString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 63 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::MessageToJsonString(const Message & message,std::string * output,const PrintOptions & options)
```

Комментарий исходника

```
Converts from protobuf message to JSON and appends it to |output|. This is a
simple wrapper of BinaryToJsonString(). It will use the DescriptorPool of the
passed-in message to resolve Any types.

Please note that non-OK statuses are not a stable output of this API and
subject to change without notice.
```

<a id="sym-1890189"></a>

## google::protobuf::json::MessageToJsonString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 67 · function

```
absl::Status google::protobuf::json::MessageToJsonString(const Message & message,std::string * output)
```

AST · строки 67–70

```
69 Возвращает MessageToJsonString(message, output, PrintOptions())
```

<a id="sym-1890190"></a>

## google::protobuf::json::JsonStringToMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 78 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::JsonStringToMessage(absl::string_view input,Message * message,const ParseOptions & options)
```

Комментарий исходника

```
Converts from JSON string to protobuf message. This works equivalently to
JsonToBinaryStream(). It will use the DescriptorPool of the passed-in
message to resolve Any types.

Please note that non-OK statuses are not a stable output of this API and
subject to change without notice.
```

<a id="sym-1890191"></a>

## google::protobuf::json::JsonStringToMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 82 · function

```
absl::Status google::protobuf::json::JsonStringToMessage(absl::string_view input,Message * message)
```

AST · строки 82–85

```
84 Возвращает JsonStringToMessage(input, message, ParseOptions())
```

<a id="sym-1890192"></a>

## google::protobuf::json::JsonStreamToMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 92 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::JsonStreamToMessage(io::ZeroCopyInputStream * input,Message * message,const ParseOptions & options)
```

Комментарий исходника

```
Converts from JSON stream to protobuf message. Similar to JsonStringToMessage
but with input stream.

Please note that non-OK statuses are not a stable output of this API and
subject to change without notice.
```

<a id="sym-1890193"></a>

## google::protobuf::json::JsonStreamToMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 96 · function

```
absl::Status google::protobuf::json::JsonStreamToMessage(io::ZeroCopyInputStream * input,Message * message)
```

AST · строки 96–99

```
98 Возвращает JsonStreamToMessage(input, message, ParseOptions())
```

<a id="sym-1890194"></a>

## google::protobuf::json::BinaryToJsonStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 110 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::BinaryToJsonStream(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * binary_input,io::ZeroCopyOutputStream * json_output,const PrintOptions & options)
```

Комментарий исходника

```
Converts protobuf binary data to JSON.
The conversion will fail if:
1. TypeResolver fails to resolve a type.
2. input is not valid protobuf wire format, or conflicts with the type
information returned by TypeResolver.
Note that unknown fields will be discarded silently.

Please note that non-OK statuses are not a stable output of this API and
subject to change without notice.
```

<a id="sym-1890195"></a>

## google::protobuf::json::BinaryToJsonStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 115 · function

```
absl::Status google::protobuf::json::BinaryToJsonStream(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * binary_input,io::ZeroCopyOutputStream * json_output)
```

AST · строки 115–121

```
119 Возвращает BinaryToJsonStream(resolver, type_url, binary_input, json_output, PrintOptions())
```

<a id="sym-1890196"></a>

## google::protobuf::json::BinaryToJsonString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 123 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::BinaryToJsonString(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,const std::string & binary_input,std::string * json_output,const PrintOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890197"></a>

## google::protobuf::json::BinaryToJsonString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 128 · function

```
absl::Status google::protobuf::json::BinaryToJsonString(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,const std::string & binary_input,std::string * json_output)
```

AST · строки 128–134

```
132 Возвращает BinaryToJsonString(resolver, type_url, binary_input, json_output, PrintOptions())
```

<a id="sym-1890198"></a>

## google::protobuf::json::JsonToBinaryStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 144 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::JsonToBinaryStream(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * json_input,io::ZeroCopyOutputStream * binary_output,const ParseOptions & options)
```

Комментарий исходника

```
Converts JSON data to protobuf binary format.
The conversion will fail if:
1. TypeResolver fails to resolve a type.
2. input is not valid JSON format, or conflicts with the type
information returned by TypeResolver.

Please note that non-OK statuses are not a stable output of this API and
subject to change without notice.
```

<a id="sym-1890199"></a>

## google::protobuf::json::JsonToBinaryStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 149 · function

```
absl::Status google::protobuf::json::JsonToBinaryStream(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,io::ZeroCopyInputStream * json_input,io::ZeroCopyOutputStream * binary_output)
```

AST · строки 149–155

```
153 Возвращает JsonToBinaryStream(resolver, type_url, json_input, binary_output, ParseOptions())
```

<a id="sym-1890200"></a>

## google::protobuf::json::JsonToBinaryString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 157 · prototype

```
PROTOBUF_EXPORT absl::Status google::protobuf::json::JsonToBinaryString(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,absl::string_view json_input,std::string * binary_output,const ParseOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890201"></a>

## google::protobuf::json::JsonToBinaryString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/json/json.h, строка 162 · function

```
absl::Status google::protobuf::json::JsonToBinaryString(google::protobuf::util::TypeResolver * resolver,const std::string & type_url,absl::string_view json_input,std::string * binary_output)
```

AST · строки 162–168

```
166 Возвращает JsonToBinaryString(resolver, type_url, json_input, binary_output, ParseOptions())
```

<a id="sym-1890202"></a>

## google::protobuf::internal::TransparentSupport::ToView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 131 · function

```
key_type google::protobuf::internal::TransparentSupport::ToView(key_type v)
```

AST · строки 131–131

```
131 Возвращает v
```

<a id="sym-1890203"></a>

## google::protobuf::internal::TransparentSupport::ImplicitConvert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 141 · function

```
absl::string_view google::protobuf::internal::TransparentSupport::ImplicitConvert(T && str)
```

AST · строки 141–151

```
142 Если (std::is_convertible<T, absl::string_view>::value)
143   Объявляет — absl::string_view res = str;
144   Возвращает res
145 Иначе
145   Если (std::is_convertible<T, const std::string&>::value)
146     Объявляет — const std::string& ref = str;
147     Возвращает ref
148   Иначе
149     Возвращает {str.data(), str.size()}
```

<a id="sym-1890204"></a>

## google::protobuf::internal::TransparentSupport::ToView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 158 · function

```
ViewType google::protobuf::internal::TransparentSupport::ToView(const T & v)
```

Возвращает результат ImplicitConvert с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает ImplicitConvert(v)
```

<a id="sym-1890205"></a>

## google::protobuf::internal::NodeBase::GetVoidKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 169 · function

```
void * google::protobuf::internal::NodeBase::GetVoidKey()
```

AST · строки 169–169

```
169 Возвращает this + 1
```

<a id="sym-1890206"></a>

## google::protobuf::internal::NodeBase::GetVoidKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 170 · function

```
const void * google::protobuf::internal::NodeBase::GetVoidKey() const
```

AST · строки 170–170

```
170 Возвращает this + 1
```

<a id="sym-1890207"></a>

## google::protobuf::internal::UntypedMapIterator::Equals

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 194 · function

```
bool google::protobuf::internal::UntypedMapIterator::Equals(const UntypedMapIterator & other) const
```

Результат определяет оператор == для левого операнда node_ и правого операнда other.node_.

AST · строки 194–196

```
195 Возвращает node_ == other.node_
```

<a id="sym-1890208"></a>

## google::protobuf::internal::UntypedMapIterator::PlusPlus

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 200 · prototype

```
void google::protobuf::internal::UntypedMapIterator::PlusPlus()
```

[Разбор связанной реализации](symbols-1891.md#sym-1890258)

Комментарий исходника

```
The definition of operator++ is handled in the derived type. We would not
be able to return the right type from here.
```

<a id="sym-1890209"></a>

## google::protobuf::internal::UntypedMapIterator::FromTyped

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 204 · function

```
UntypedMapIterator google::protobuf::internal::UntypedMapIterator::FromTyped(Iter it)
```

AST с фрагментами · строки 204–215

```
205 Фрагмент с неоднозначным синтаксисом — static_assert(
206 Ветка препроцессора — #if defined(__cpp_lib_is_layout_compatible) && \
208   Операция — std::is_layout_compatible_v<Iter, UntypedMapIterator>, #else sizeof(it) == sizeof(UntypedMapIterator), #endif "Map iterator must not have extra state that the base class" "does not define."
214   Возвращает static_cast<UntypedMapIterator>(it)
```

<a id="sym-1890210"></a>

## google::protobuf::internal::UntypedMapIterator::ToTyped

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 218 · function

```
Iter google::protobuf::internal::UntypedMapIterator::ToTyped() const
```

Возвращает результат Iter с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–220

```
219 Возвращает Iter(*this)
```

<a id="sym-1890211"></a>

## google::protobuf::internal::offsetof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 235 · prototype

```
static_assert (==0,"node_ must be the first field of UntypedMapIterator.") google::protobuf::internal::offsetof(UntypedMapIterator,node_)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-1890212"></a>

## google::protobuf::internal::UntypedMapBase::StaticTypeKind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 268 · function

```
TypeKind google::protobuf::internal::UntypedMapBase::StaticTypeKind()
```

AST · строки 268–290

```
269 Если (std::is_same_v<T, bool>)
270   Возвращает TypeKind::kBool
271 Иначе
271   Если (std::is_same_v<T, int32_t> || std::is_same_v<T, uint32_t> || std::is_enum_v<T>)
273     Операция — static_assert(sizeof(T) == 4, "Only enums with the right underlying type are supported.");
275     Возвращает TypeKind::kU32
276   Иначе
276     Если (std::is_same_v<T, int64_t> || std::is_same_v<T, uint64_t>)
278       Возвращает TypeKind::kU64
279     Иначе
279       Если (std::is_same_v<T, float>)
280         Возвращает TypeKind::kFloat
281       Иначе
281         Если (std::is_same_v<T, double>)
282           Возвращает TypeKind::kDouble
283         Иначе
283           Если (std::is_same_v<T, std::string>)
284             Возвращает TypeKind::kString
285           Иначе
285             Если (std::is_base_of_v<MessageLite, T>)
286               Возвращает TypeKind::kMessage
287             Иначе
288               Операция — static_assert(false && sizeof(T));
```

<a id="sym-1890213"></a>

## google::protobuf::internal::UntypedMapBase::TypeInfo::key_type_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 300 · function

```
TypeKind google::protobuf::internal::UntypedMapBase::TypeInfo::key_type_kind() const
```

AST · строки 300–300

```
300 Возвращает static_cast<TypeKind>(key_type)
```

<a id="sym-1890214"></a>

## google::protobuf::internal::UntypedMapBase::TypeInfo::value_type_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 301 · function

```
TypeKind google::protobuf::internal::UntypedMapBase::TypeInfo::value_type_kind() const
```

AST · строки 301–303

```
302 Возвращает static_cast<TypeKind>(value_type)
```

<a id="sym-1890215"></a>

## google::protobuf::internal::UntypedMapBase::GetTypeInfoDynamic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 307 · prototype

```
TypeInfo google::protobuf::internal::UntypedMapBase::GetTypeInfoDynamic(TypeKind key_type,TypeKind value_type,const MessageLite * value_prototype_if_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890216"></a>

## google::protobuf::internal::UntypedMapBase::UntypedMapBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 311 · function

```
google::protobuf::internal::UntypedMapBase::UntypedMapBase(Arena * arena,TypeInfo type_info)
```

AST · строки 311–317

```
312 Инициализирует — : num_elements_(0), num_buckets_(internal::kGlobalEmptyTableSize), index_of_first_non_null_(internal::kGlobalEmptyTableSize), type_info_(type_info), table_(const_cast<NodeBase**>(internal::kGlobalEmptyTable)), arena_(arena)
317 Пустое тело функции.
```

<a id="sym-1890217"></a>

## google::protobuf::internal::UntypedMapBase::UntypedMapBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 319 · prototype

```
google::protobuf::internal::UntypedMapBase::UntypedMapBase(const UntypedMapBase &)
```

Явное объявление · строки 319–319

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890218"></a>

## google::protobuf::internal::UntypedMapBase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 320 · prototype

```
UntypedMapBase & google::protobuf::internal::UntypedMapBase::operator =(const UntypedMapBase &)
```

Явное объявление · строки 320–320

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890219"></a>

## google::protobuf::internal::UntypedMapBase::GetKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 323 · function

```
T * google::protobuf::internal::UntypedMapBase::GetKey(NodeBase * node) const
```

AST · строки 323–328

```
325 Вызывает ABSL_DCHECK_EQ(static_cast<int>(StaticTypeKind<T>()), static_cast<int>(type_info_.key_type))
327 Возвращает reinterpret_cast<T*>(node->GetVoidKey())
```

<a id="sym-1890220"></a>

## google::protobuf::internal::UntypedMapBase::GetVoidValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 330 · function

```
void * google::protobuf::internal::UntypedMapBase::GetVoidValue(NodeBase * node) const
```

AST · строки 330–332

```
331 Возвращает reinterpret_cast<char*>(node) + type_info_.value_offset
```

<a id="sym-1890221"></a>

## google::protobuf::internal::UntypedMapBase::GetValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 335 · function

```
T * google::protobuf::internal::UntypedMapBase::GetValue(NodeBase * node) const
```

AST · строки 335–340

```
337 Вызывает ABSL_DCHECK_EQ(static_cast<int>(StaticTypeKind<T>()), static_cast<int>(type_info_.value_type))
339 Возвращает reinterpret_cast<T*>(GetVoidValue(node))
```

<a id="sym-1890222"></a>

## google::protobuf::internal::UntypedMapBase::ClearTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 342 · function

```
void google::protobuf::internal::UntypedMapBase::ClearTable(bool reset)
```

AST · строки 342–345

```
343 Если (num_buckets_ == internal::kGlobalEmptyTableSize)
343   Завершает вызов без значения
344 Вызывает ClearTableImpl(reset)
```

<a id="sym-1890223"></a>

## google::protobuf::internal::UntypedMapBase::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 348 · prototype

```
size_t google::protobuf::internal::UntypedMapBase::SpaceUsedExcludingSelfLong() const
```

Комментарий исходника

```
Space used for the table and nodes.
```

<a id="sym-1890224"></a>

## google::protobuf::internal::UntypedMapBase::type_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 350 · function

```
TypeInfo google::protobuf::internal::UntypedMapBase::type_info() const
```

AST · строки 350–350

```
350 Возвращает type_info_
```

<a id="sym-1890225"></a>

## google::protobuf::internal::UntypedMapBase::arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 358 · function

```
Arena * google::protobuf::internal::UntypedMapBase::arena() const
```

AST · строки 358–358

```
358 Возвращает arena_
```

<a id="sym-1890226"></a>

## google::protobuf::internal::UntypedMapBase::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 360 · function

```
void google::protobuf::internal::UntypedMapBase::InternalSwap(UntypedMapBase * other)
```

AST · строки 360–367

```
361 Вызывает std::swap(num_elements_, other->num_elements_)
362 Вызывает std::swap(num_buckets_, other->num_buckets_)
363 Вызывает std::swap(index_of_first_non_null_, other->index_of_first_non_null_)
364 Вызывает std::swap(type_info_, other->type_info_)
365 Вызывает std::swap(table_, other->table_)
366 Вызывает std::swap(arena_, other->arena_)
```

<a id="sym-1890227"></a>

## google::protobuf::internal::UntypedMapBase::UntypedMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 369 · prototype

```
void google::protobuf::internal::UntypedMapBase::UntypedMergeFrom(const UntypedMapBase & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890228"></a>

## google::protobuf::internal::UntypedMapBase::UntypedSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 370 · prototype

```
void google::protobuf::internal::UntypedMapBase::UntypedSwap(UntypedMapBase & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890229"></a>

## google::protobuf::internal::UntypedMapBase::max_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 372 · function

```
size_type google::protobuf::internal::UntypedMapBase::max_size()
```

AST · строки 372–374

```
373 Возвращает std::numeric_limits<map_index_t>::max()
```

<a id="sym-1890230"></a>

## google::protobuf::internal::UntypedMapBase::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 375 · function

```
size_type google::protobuf::internal::UntypedMapBase::size() const
```

AST · строки 375–375

```
375 Возвращает num_elements_
```

<a id="sym-1890231"></a>

## google::protobuf::internal::UntypedMapBase::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 376 · function

```
bool google::protobuf::internal::UntypedMapBase::empty() const
```

AST · строки 376–376

```
376 Возвращает size() == 0
```

<a id="sym-1890232"></a>

## google::protobuf::internal::UntypedMapBase::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 377 · prototype

```
UntypedMapIterator google::protobuf::internal::UntypedMapBase::begin() const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890257)

<a id="sym-1890233"></a>

## google::protobuf::internal::UntypedMapBase::EndIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 381 · function

```
UntypedMapIterator google::protobuf::internal::UntypedMapBase::EndIterator()
```

AST · строки 381–381

```
381 Возвращает {nullptr, nullptr, 0}
```

<a id="sym-1890234"></a>

## google::protobuf::internal::UntypedMapBase::VisitKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 386 · prototype

```
auto google::protobuf::internal::UntypedMapBase::VisitKey(NodeBase * node,F f) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890253)

Комментарий исходника

```
Calls `f(k)` with the key of the node, where `k` is the appropriate type
according to the stored TypeInfo.
```

<a id="sym-1890235"></a>

## google::protobuf::internal::UntypedMapBase::VisitValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 392 · prototype

```
auto google::protobuf::internal::UntypedMapBase::VisitValue(NodeBase * node,F f) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890255)

Комментарий исходника

```
Calls `f(v)` with the value of the node, where `v` is the appropriate type
according to the stored TypeInfo.
Messages are visited as `MessageLite`, and enums are visited as int32.
```

<a id="sym-1890236"></a>

## google::protobuf::internal::UntypedMapBase::VisitAllNodes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 396 · prototype

```
void google::protobuf::internal::UntypedMapBase::VisitAllNodes(F f) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890250)

Комментарий исходника

```
As above, but calls `f(k, v)` for every node in the map.
```

<a id="sym-1890237"></a>

## google::protobuf::internal::UntypedMapBase::VisitKeyType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 410 · prototype

```
auto google::protobuf::internal::UntypedMapBase::VisitKeyType(F f) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890248)

Комментарий исходника

```
Calls `f(type_t)` where `type_t` is an unspecified type that has a `::type`
typedef in it representing the dynamic type of key/value of the node.
```

<a id="sym-1890238"></a>

## google::protobuf::internal::UntypedMapBase::VisitValueType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 412 · prototype

```
auto google::protobuf::internal::UntypedMapBase::VisitValueType(F f) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890249)

<a id="sym-1890239"></a>

## google::protobuf::internal::UntypedMapBase::ClearTableImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 419 · prototype

```
void google::protobuf::internal::UntypedMapBase::ClearTableImpl(bool reset)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 344](symbols-1891.md#sym-1890222)

<a id="sym-1890240"></a>

## google::protobuf::internal::UntypedMapBase::ShouldInsertAfterHead

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 425 · function

```
bool google::protobuf::internal::UntypedMapBase::ShouldInsertAfterHead(void * node)
```

AST · строки 425–433

```
426 Ветка препроцессора — #ifdef NDEBUG
427   Операция — (void)node
428   Возвращает false
429   Ветка препроцессора — #else
431     Возвращает absl::HashOf(node, table_) % 13 > 6
```

<a id="sym-1890241"></a>

## google::protobuf::internal::UntypedMapBase::AllocNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 436 · function

```
NodeBase * google::protobuf::internal::UntypedMapBase::AllocNode()
```

Возвращает результат AllocNode с аргументами type_info_.node_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает AllocNode(type_info_.node_size)
```

<a id="sym-1890242"></a>

## google::protobuf::internal::UntypedMapBase::AllocNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 438 · function

```
NodeBase * google::protobuf::internal::UntypedMapBase::AllocNode(size_t node_size)
```

AST · строки 438–442

```
439 Возвращает static_cast<NodeBase*>(arena_ == nullptr ? ::operator new(node_size) : arena_->AllocateAligned(node_size))
```

<a id="sym-1890243"></a>

## google::protobuf::internal::UntypedMapBase::DeallocNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 444 · function

```
void google::protobuf::internal::UntypedMapBase::DeallocNode(NodeBase * node)
```

Передаёт управление DeallocNode с аргументами node, type_info_.node_size. Сам вызов записан как отдельная инструкция.

AST · строки 444–444

```
444 Вызывает DeallocNode(node, type_info_.node_size)
```

<a id="sym-1890244"></a>

## google::protobuf::internal::UntypedMapBase::DeallocNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 446 · function

```
void google::protobuf::internal::UntypedMapBase::DeallocNode(NodeBase * node,size_t node_size)
```

AST · строки 446–449

```
447 Вызывает ABSL_DCHECK(arena_ == nullptr)
448 Вызывает internal::SizedDelete(node, node_size)
```

<a id="sym-1890245"></a>

## google::protobuf::internal::UntypedMapBase::DeleteTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 451 · function

```
void google::protobuf::internal::UntypedMapBase::DeleteTable(NodeBase ** table,map_index_t n)
```

AST · строки 451–457

```
452 Если (auto* a = arena())
453   Вызывает a->ReturnArrayMemory(table, n * sizeof(NodeBase*))
454 Иначе
455   Вызывает internal::SizedDelete(table, n * sizeof(NodeBase*))
```

<a id="sym-1890246"></a>

## google::protobuf::internal::UntypedMapBase::CreateEmptyTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 459 · function

```
NodeBase ** google::protobuf::internal::UntypedMapBase::CreateEmptyTable(map_index_t n)
```

AST · строки 459–468

```
460 Вызывает ABSL_DCHECK_GE(n, kMinTableSize)
461 Вызывает ABSL_DCHECK_EQ(n & (n - 1), 0u)
462 Объявляет — NodeBase** result = arena_ == nullptr ? static_cast<NodeBase**>(::operator new(n * sizeof(NodeBase*))) : Arena::CreateArray<NodeBase*>(arena_, n);
466 Вызывает memset(result, 0, n * sizeof(result[0]))
467 Возвращает result
```

<a id="sym-1890247"></a>

## google::protobuf::internal::UntypedMapBase::DeleteNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 470 · prototype

```
void google::protobuf::internal::UntypedMapBase::DeleteNode(NodeBase * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890248"></a>

## google::protobuf::internal::UntypedMapBase::VisitKeyType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 481 · function

```
auto google::protobuf::internal::UntypedMapBase::VisitKeyType(F f) const
```

AST · строки 481–498

```
482 Выбор ветви — switch (type_info_.key_type_kind())
483   Ветка TypeKind::kBool
484     Возвращает f(std::enable_if<true, bool>{})
485   Ветка TypeKind::kU32
486     Возвращает f(std::enable_if<true, uint32_t>{})
487   Ветка TypeKind::kU64
488     Возвращает f(std::enable_if<true, uint64_t>{})
489   Ветка TypeKind::kString
490     Возвращает f(std::enable_if<true, std::string>{})
492   Ветка TypeKind::kFloat
493   Ветка TypeKind::kDouble
494   Ветка TypeKind::kMessage
495   Ветка default
496     Вызывает Unreachable()
```

<a id="sym-1890249"></a>

## google::protobuf::internal::UntypedMapBase::VisitValueType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 501 · function

```
auto google::protobuf::internal::UntypedMapBase::VisitValueType(F f) const
```

AST · строки 501–521

```
502 Выбор ветви — switch (type_info_.value_type_kind())
503   Ветка TypeKind::kBool
504     Возвращает f(std::enable_if<true, bool>{})
505   Ветка TypeKind::kU32
506     Возвращает f(std::enable_if<true, uint32_t>{})
507   Ветка TypeKind::kU64
508     Возвращает f(std::enable_if<true, uint64_t>{})
509   Ветка TypeKind::kFloat
510     Возвращает f(std::enable_if<true, float>{})
511   Ветка TypeKind::kDouble
512     Возвращает f(std::enable_if<true, double>{})
513   Ветка TypeKind::kString
514     Возвращает f(std::enable_if<true, std::string>{})
515   Ветка TypeKind::kMessage
516     Возвращает f(std::enable_if<true, MessageLite>{})
518   Ветка default
519     Вызывает Unreachable()
```

<a id="sym-1890250"></a>

## google::protobuf::internal::UntypedMapBase::VisitAllNodes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 524 · function

```
void google::protobuf::internal::UntypedMapBase::VisitAllNodes(F f) const
```

AST · строки 524–533

```
525 Вызывает VisitKeyType([&](auto key_type) { VisitValueType([&](auto value_type) { for (auto it = begin(); !it.Equals(EndIterator()); it.PlusPlus()) { f(GetKey<typename decltype(key_type)::type>(it.node_), GetValue<typename decltype(value_type)::type>(it.node_)); } }); })
```

<a id="sym-1890251"></a>

## google::protobuf::internal::UntypedMapBase::VisitAllNodes::__anona2c960e20102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 525 · function

```
google::protobuf::internal::UntypedMapBase::VisitAllNodes::__anona2c960e20102(auto key_type)
```

Лямбда AST · строки 525–532

```
525 Захват лямбды — [&]
526 Вызывает VisitValueType([&](auto value_type) { for (auto it = begin(); !it.Equals(EndIterator()); it.PlusPlus()) { f(GetKey<typename decltype(key_type)::type>(it.node_), GetValue<typename decltype(value_type)::type>(it.node_)); } })
```

<a id="sym-1890252"></a>

## google::protobuf::internal::UntypedMapBase::VisitAllNodes::__anona2c960e20102::__anona2c960e20202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 526 · function

```
google::protobuf::internal::UntypedMapBase::VisitAllNodes::__anona2c960e20102::__anona2c960e20202(auto value_type)
```

Лямбда AST · строки 526–531

```
526 Захват лямбды — [&]
527 Цикл — for (auto it = begin(); !it.Equals(EndIterator()); it.PlusPlus())
528   Вызывает f(GetKey<typename decltype(key_type)::type>(it.node_), GetValue<typename decltype(value_type)::type>(it.node_))
```

<a id="sym-1890253"></a>

## google::protobuf::internal::UntypedMapBase::VisitKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 536 · function

```
auto google::protobuf::internal::UntypedMapBase::VisitKey(NodeBase * node,F f) const
```

AST · строки 536–540

```
537 Возвращает VisitKeyType([&](auto key_type) { return f(GetKey<typename decltype(key_type)::type>(node)); })
```

<a id="sym-1890254"></a>

## google::protobuf::internal::UntypedMapBase::VisitKey::__anona2c960e20302

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 537 · function

```
google::protobuf::internal::UntypedMapBase::VisitKey::__anona2c960e20302(auto key_type)
```

Лямбда AST · строки 537–539

```
537 Захват лямбды — [&]
538 Возвращает f(GetKey<typename decltype(key_type)::type>(node))
```

<a id="sym-1890255"></a>

## google::protobuf::internal::UntypedMapBase::VisitValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 543 · function

```
auto google::protobuf::internal::UntypedMapBase::VisitValue(NodeBase * node,F f) const
```

AST · строки 543–547

```
544 Возвращает VisitValueType([&](auto value_type) { return f(GetValue<typename decltype(value_type)::type>(node)); })
```

<a id="sym-1890256"></a>

## google::protobuf::internal::UntypedMapBase::VisitValue::__anona2c960e20402

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 544 · function

```
google::protobuf::internal::UntypedMapBase::VisitValue::__anona2c960e20402(auto value_type)
```

Лямбда AST · строки 544–546

```
544 Захват лямбды — [&]
545 Возвращает f(GetValue<typename decltype(value_type)::type>(node))
```

<a id="sym-1890257"></a>

## google::protobuf::internal::UntypedMapBase::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 549 · function

```
UntypedMapIterator google::protobuf::internal::UntypedMapBase::begin() const
```

AST · строки 549–561

```
550 Объявляет — map_index_t bucket_index;
551 Объявляет — NodeBase* node;
552 Если (index_of_first_non_null_ == num_buckets_)
553   Записывает в bucket_index значение 0
554   Записывает в node значение nullptr
555 Иначе
556   Записывает в bucket_index значение index_of_first_non_null_
557   Записывает в node значение table_[bucket_index]
558   Вызывает PROTOBUF_ASSUME(node != nullptr)
560 Возвращает UntypedMapIterator{node, this, bucket_index}
```

<a id="sym-1890258"></a>

## google::protobuf::internal::UntypedMapIterator::PlusPlus

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 563 · function

```
void google::protobuf::internal::UntypedMapIterator::PlusPlus()
```

AST · строки 563–579

```
564 Если (node_->next != nullptr)
565   Записывает в node_ значение node_->next
566   Завершает вызов без значения
569 Цикл — for (map_index_t i = bucket_index_ + 1; i < m_->num_buckets_; ++i)
570   Объявляет — NodeBase* node = m_->table_[i];
571   Если (node == nullptr)
571     Переходит к следующей итерации — continue;
572   Записывает в node_ значение node
573   Записывает в bucket_index_ значение i
574   Завершает вызов без значения
577 Записывает в node_ значение nullptr
578 Записывает в bucket_index_ значение 0
```

<a id="sym-1890259"></a>

## google::protobuf::internal::MapFieldBaseForParse::GetMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 586 · function

```
const UntypedMapBase & google::protobuf::internal::MapFieldBaseForParse::GetMap() const
```

Границы Ctags · строки 586–593

```
587 Объявляет — const auto p = payload_.load(std::memory_order_acquire);
589 Если (ABSL_PREDICT_FALSE(IsPayload(p)))
590   Вызывает sync_map_with_repeated.load(std::memory_order_relaxed)(*this, false)
592 Возвращает GetMapRaw()
```

<a id="sym-1890260"></a>

## google::protobuf::internal::MapFieldBaseForParse::MutableMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 595 · function

```
UntypedMapBase * google::protobuf::internal::MapFieldBaseForParse::MutableMap()
```

AST · строки 595–602

```
596 Объявляет — const auto p = payload_.load(std::memory_order_acquire);
598 Если (ABSL_PREDICT_FALSE(IsPayload(p)))
599   Вызывает sync_map_with_repeated.load(std::memory_order_relaxed)(*this, true)
601 Возвращает &GetMapRaw()
```

<a id="sym-1890261"></a>

## google::protobuf::internal::MapFieldBaseForParse::MapOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 605 · function

```
size_t google::protobuf::internal::MapFieldBaseForParse::MapOffset()
```

Возвращает результат sizeof с аргументами MapFieldBaseForParse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–605

```
605 Возвращает sizeof(MapFieldBaseForParse)
```

<a id="sym-1890262"></a>

## google::protobuf::internal::MapFieldBaseForParse::GetMapRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 608 · function

```
const UntypedMapBase & google::protobuf::internal::MapFieldBaseForParse::GetMapRaw() const
```

Границы Ctags · строки 608–611

```
609 Возвращает *reinterpret_cast<const UntypedMapBase*>( reinterpret_cast<const char*>(this) + MapOffset())
```

<a id="sym-1890263"></a>

## google::protobuf::internal::MapFieldBaseForParse::GetMapRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 612 · function

```
UntypedMapBase & google::protobuf::internal::MapFieldBaseForParse::GetMapRaw()
```

Границы Ctags · строки 612–615

```
613 Возвращает *reinterpret_cast<UntypedMapBase*>(reinterpret_cast<char*>(this) + MapOffset())
```

<a id="sym-1890264"></a>

## google::protobuf::internal::MapFieldBaseForParse::MapFieldBaseForParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 625 · function

```
google::protobuf::internal::MapFieldBaseForParse::MapFieldBaseForParse(const void * prototype_as_void)
```

AST · строки 625–626

```
626 Инициализирует — : prototype_as_void_(prototype_as_void)
626 Пустое тело функции.
```

<a id="sym-1890265"></a>

## google::protobuf::internal::MapFieldBaseForParse::MapFieldBaseForParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 629 · function

```
google::protobuf::internal::MapFieldBaseForParse::MapFieldBaseForParse(const Message * prototype,TaggedPtr ptr)
```

AST · строки 629–633

```
630 Инициализирует — : payload_(ptr), prototype_as_void_(prototype)
632 Вызывает ABSL_DCHECK(!IsPayload(ptr))
```

<a id="sym-1890266"></a>

## google::protobuf::internal::MapFieldBaseForParse::~MapFieldBaseForParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 635 · prototype

```
google::protobuf::internal::MapFieldBaseForParse::~MapFieldBaseForParse()
```

Явное объявление · строки 635–635

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890267"></a>

## google::protobuf::internal::MapFieldBaseForParse::IsPayload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 639 · function

```
bool google::protobuf::internal::MapFieldBaseForParse::IsPayload(TaggedPtr p)
```

AST · строки 639–641

```
640 Возвращает static_cast<uintptr_t>(p) & kHasPayloadBit
```

<a id="sym-1890268"></a>

## google::protobuf::internal::ReadKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 650 · function

```
T google::protobuf::internal::ReadKey(const void * ptr)
```

AST · строки 650–654

```
651 Объявляет — T out;
652 Вызывает memcpy(&out, ptr, sizeof(T))
653 Возвращает out
```

<a id="sym-1890269"></a>

## google::protobuf::internal::ReadKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 657 · function

```
const T & google::protobuf::internal::ReadKey(const void * ptr)
```

Границы Ctags · строки 657–659

```
658 Возвращает *reinterpret_cast<const T*>(ptr)
```

<a id="sym-1890270"></a>

## google::protobuf::internal::KeyNode::key

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 664 · function

```
decltype(auto) google::protobuf::internal::KeyNode::key() const
```

AST · строки 664–664

```
664 Возвращает ReadKey<Key>(GetVoidKey())
```

<a id="sym-1890271"></a>

## google::protobuf::internal::KeyMapBase::GetKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 701 · function

```
Key * google::protobuf::internal::KeyMapBase::GetKey(NodeBase * node) const
```

AST · строки 701–703

```
702 Возвращает UntypedMapBase::GetKey<Key>(node)
```

<a id="sym-1890272"></a>

## google::protobuf::internal::KeyMapBase::EraseImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 705 · function

```
PROTOBUF_NOINLINE size_type google::protobuf::internal::KeyMapBase::EraseImpl(map_index_t b,KeyNode * node,bool do_destroy)
```

AST · строки 705–741

```
708 Обновляет b операцией &= с (num_buckets_ - 1)
710 Объявляет — const auto find_prev = [&] { NodeBase** prev = table_ + b; for (; *prev != nullptr && *prev != node; prev = &(*prev)->next) { } return prev; };
717 Объявляет — NodeBase** prev = find_prev();
718 Если (*prev == nullptr)
721   Записывает в b значение FindHelper(TS::ToView(node->key())).bucket
722   Записывает в prev значение find_prev()
724 Вызывает ABSL_DCHECK_EQ(*prev, node)
725 Записывает в *prev значение (*prev)->next
727 Операция — --num_elements_
728 Если (ABSL_PREDICT_FALSE(b == index_of_first_non_null_))
729   Цикл с условием — while (index_of_first_non_null_ < num_buckets_ && table_[index_of_first_non_null_] == nullptr)
731     Операция — ++index_of_first_non_null_
735 Если (arena() == nullptr && do_destroy)
736   Вызывает DeleteNode(node)
740 Возвращает 1
```

<a id="sym-1890273"></a>

## google::protobuf::internal::KeyMapBase::EraseImpl::__anona2c960e20502

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 710 · function

```
google::protobuf::internal::KeyMapBase::EraseImpl::__anona2c960e20502
```

Лямбда AST · строки 710–715

```
710 Захват лямбды — [&]
711 Объявляет — NodeBase** prev = table_ + b;
712 Цикл — for (; *prev != nullptr && *prev != node; prev = &(*prev)->next)
714 Возвращает prev
```

<a id="sym-1890274"></a>

## google::protobuf::internal::KeyMapBase::EraseImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 743 · function

```
PROTOBUF_NOINLINE size_type google::protobuf::internal::KeyMapBase::EraseImpl(typename TS::ViewType k)
```

AST · строки 743–748

```
744 Если (auto result = FindHelper(k); result.node != nullptr)
745   Возвращает EraseImpl(result.bucket, static_cast<KeyNode*>(result.node), true)
747 Возвращает 0
```

<a id="sym-1890275"></a>

## google::protobuf::internal::KeyMapBase::FindHelper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 750 · function

```
NodeAndBucket google::protobuf::internal::KeyMapBase::FindHelper(typename TS::ViewType k) const
```

AST · строки 750–759

```
751 Вызывает AssertLoadFactor()
752 Объявляет — map_index_t b = BucketNumber(k);
753 Цикл — for (auto* node = table_[b]; node != nullptr; node = node->next)
754   Если (TS::ToView(static_cast<KeyNode*>(node)->key()) == k)
755     Возвращает {node, b}
758 Возвращает {nullptr, b}
```

<a id="sym-1890276"></a>

## google::protobuf::internal::KeyMapBase::InsertOrReplaceNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 763 · function

```
bool google::protobuf::internal::KeyMapBase::InsertOrReplaceNode(KeyNode * node)
```

AST · строки 763–776

```
764 Объявляет — bool is_new = true;
765 Объявляет — auto p = this->FindHelper(node->key());
766 Объявляет — map_index_t b = p.bucket;
767 Если (ABSL_PREDICT_FALSE(p.node != nullptr))
768   Вызывает EraseImpl(p.bucket, static_cast<KeyNode*>(p.node), true)
769   Записывает в is_new значение false
770 Иначе
770   Если (ResizeIfLoadIsOutOfRange(num_elements_ + 1))
771     Записывает в b значение BucketNumber(node->key())
773 Вызывает InsertUnique(b, node)
774 Операция — ++num_elements_
775 Возвращает is_new
```

<a id="sym-1890277"></a>

## google::protobuf::internal::KeyMapBase::InsertUnique

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 782 · function

```
void google::protobuf::internal::KeyMapBase::InsertUnique(map_index_t b,KeyNode * node)
```

AST · строки 782–803

```
783 Вызывает ABSL_DCHECK(index_of_first_non_null_ == num_buckets_ || table_[index_of_first_non_null_] != nullptr)
789 Вызывает ABSL_DCHECK(FindHelper(TS::ToView(node->key())).node == nullptr)
790 Вызывает AssertLoadFactor()
791 Объявляет — auto*& head = table_[b];
792 Если (head == nullptr)
793   Записывает в head значение node
794   Записывает в node->next значение nullptr
795   Записывает в index_of_first_non_null_ значение (std::min)(index_of_first_non_null_, b)
796 Иначе
796   Если (ShouldInsertAfterHead(node))
797     Записывает в node->next значение head->next
798     Записывает в head->next значение node
799   Иначе
800     Записывает в node->next значение head
801     Записывает в head значение node
```

<a id="sym-1890278"></a>

## google::protobuf::internal::KeyMapBase::CalculateHiCutoff

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 806 · function

```
size_type google::protobuf::internal::KeyMapBase::CalculateHiCutoff(size_type num_buckets)
```

AST · строки 806–815

```
814 Возвращает num_buckets - num_buckets / 16 * 4 - num_buckets % 2
```

<a id="sym-1890279"></a>

## google::protobuf::internal::KeyMapBase::CalculateCapacityForSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 819 · function

```
size_type google::protobuf::internal::KeyMapBase::CalculateCapacityForSize(size_type size)
```

AST · строки 819–834

```
820 Вызывает ABSL_DCHECK_NE(size, 0u)
822 Если (size > kMaxTableSize / 2)
823   Возвращает kMaxTableSize
826 Объявляет — size_t capacity = size_type{1} << (std::numeric_limits<size_type>::digits - absl::countl_zero(size - 1));
829 Если (size > CalculateHiCutoff(capacity))
830   Обновляет capacity операцией *= с 2
833 Возвращает std::max<size_type>(capacity, kMinTableSize)
```

<a id="sym-1890280"></a>

## google::protobuf::internal::KeyMapBase::AssertLoadFactor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 836 · function

```
void google::protobuf::internal::KeyMapBase::AssertLoadFactor() const
```

AST · строки 836–838

```
837 Вызывает ABSL_DCHECK_LE(num_elements_, CalculateHiCutoff(num_buckets_))
```

<a id="sym-1890281"></a>

## google::protobuf::internal::KeyMapBase::ResizeIfLoadIsOutOfRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 848 · function

```
bool google::protobuf::internal::KeyMapBase::ResizeIfLoadIsOutOfRange(size_type new_size)
```

AST · строки 848–880

```
849 Объявляет — const size_type hi_cutoff = CalculateHiCutoff(num_buckets_);
850 Объявляет — const size_type lo_cutoff = hi_cutoff / 4;
854 Если (ABSL_PREDICT_FALSE(new_size > hi_cutoff))
855   Если (num_buckets_ <= max_size() / 2)
856     Вызывает Resize(kMinTableSize > kGlobalEmptyTableSize * 2 ? std::max(kMinTableSize, num_buckets_ * 2) : num_buckets_ * 2)
859     Возвращает true
861 Иначе
861   Если (ABSL_PREDICT_FALSE(new_size <= lo_cutoff && num_buckets_ > kMinTableSize))
863     Объявляет — size_type lg2_of_size_reduction_factor = 1;
867     Объявляет — const size_type hypothetical_size = new_size * 5 / 4 + 1;
868     Цикл с условием — while ((hypothetical_size << (1 + lg2_of_size_reduction_factor)) < hi_cutoff)
870       Операция — ++lg2_of_size_reduction_factor
872     Объявляет — size_type new_num_buckets = std::max<size_type>( kMinTableSize, num_buckets_ >> lg2_of_size_reduction_factor);
874     Если (new_num_buckets != num_buckets_)
875       Вызывает Resize(new_num_buckets)
876       Возвращает true
879 Возвращает false
```

<a id="sym-1890282"></a>

## google::protobuf::internal::KeyMapBase::MergeIntoEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 885 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::KeyMapBase::MergeIntoEmpty(NodeBase * head,size_t num_nodes)
```

AST · строки 885–900

```
886 Вызывает ABSL_DCHECK_EQ(size(), size_t{0})
887 Вызывает ABSL_DCHECK_NE(num_nodes, size_t{0})
888 Если (const map_index_t needed_capacity = CalculateCapacityForSize(num_nodes); needed_capacity != this->num_buckets_)
890   Вызывает Resize(std::max(kMinTableSize, needed_capacity))
892 Записывает в num_elements_ значение num_nodes
893 Вызывает AssertLoadFactor()
894 Цикл с условием — while (head != nullptr)
895   Объявляет — KeyNode* node = static_cast<KeyNode*>(head);
896   Записывает в head значение head->next
897   Вызывает absl::PrefetchToLocalCacheNta(head)
898   Вызывает InsertUnique(BucketNumber(TS::ToView(node->key())), node)
```

<a id="sym-1890283"></a>

## google::protobuf::internal::KeyMapBase::Resize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 903 · function

```
void google::protobuf::internal::KeyMapBase::Resize(map_index_t new_num_buckets)
```

AST · строки 903–931

```
904 Вызывает ABSL_DCHECK_GE(new_num_buckets, kMinTableSize)
905 Вызывает ABSL_DCHECK(absl::has_single_bit(new_num_buckets))
906 Если (num_buckets_ == kGlobalEmptyTableSize)
909   Записывает в num_buckets_ значение index_of_first_non_null_ = new_num_buckets
910   Записывает в table_ значение CreateEmptyTable(num_buckets_)
911   Завершает вызов без значения
914 Вызывает ABSL_DCHECK_GE(new_num_buckets, kMinTableSize)
915 Объявляет — const auto old_table = table_;
916 Объявляет — const map_index_t old_table_size = num_buckets_;
917 Записывает в num_buckets_ значение new_num_buckets
918 Записывает в table_ значение CreateEmptyTable(num_buckets_)
919 Объявляет — const map_index_t start = index_of_first_non_null_;
920 Записывает в index_of_first_non_null_ значение num_buckets_
921 Цикл — for (map_index_t i = start; i < old_table_size; ++i)
922   Цикл — for (KeyNode* node = static_cast<KeyNode*>(old_table[i]); node != nullptr;)
924     Объявляет — auto* next = static_cast<KeyNode*>(node->next);
925     Вызывает InsertUnique(BucketNumber(TS::ToView(node->key())), node)
926     Записывает в node значение next
929 Вызывает DeleteTable(old_table, old_table_size)
930 Вызывает AssertLoadFactor()
```

<a id="sym-1890284"></a>

## google::protobuf::internal::KeyMapBase::BucketNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 933 · function

```
map_index_t google::protobuf::internal::KeyMapBase::BucketNumber(typename TS::ViewType k) const
```

AST · строки 933–936

```
934 Возвращает static_cast<map_index_t>(absl::HashOf(k, table_) & (num_buckets_ - 1))
```

<a id="sym-1890285"></a>

## google::protobuf::internal::InitializeMapKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 940 · function

```
bool google::protobuf::internal::InitializeMapKey(T *,K &&,Arena *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 940–942

```
941 Возвращает false
```

<a id="sym-1890286"></a>

## google::protobuf::internal::RustMapHelper::AllocNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 953 · function

```
NodeBase * google::protobuf::internal::RustMapHelper::AllocNode(UntypedMapBase * m)
```

Возвращает результат m->AllocNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 953–953

```
953 Возвращает m->AllocNode()
```

<a id="sym-1890287"></a>

## google::protobuf::internal::RustMapHelper::DeleteNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 955 · function

```
void google::protobuf::internal::RustMapHelper::DeleteNode(UntypedMapBase * m,NodeBase * node)
```

Возвращает результат m->DeleteNode с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–957

```
956 Возвращает m->DeleteNode(node)
```

<a id="sym-1890288"></a>

## google::protobuf::internal::RustMapHelper::FindHelper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 960 · function

```
NodeAndBucket google::protobuf::internal::RustMapHelper::FindHelper(Map * m,Key key)
```

Возвращает результат m->FindHelper с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 960–962

```
961 Возвращает m->FindHelper(key)
```

<a id="sym-1890289"></a>

## google::protobuf::internal::RustMapHelper::InsertOrReplaceNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 965 · function

```
bool google::protobuf::internal::RustMapHelper::InsertOrReplaceNode(Map * m,NodeBase * node)
```

AST · строки 965–967

```
966 Возвращает m->InsertOrReplaceNode(static_cast<typename Map::KeyNode*>(node))
```

<a id="sym-1890290"></a>

## google::protobuf::internal::RustMapHelper::EraseImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 970 · function

```
bool google::protobuf::internal::RustMapHelper::EraseImpl(Map * m,const Key & key)
```

Возвращает результат m->EraseImpl с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–972

```
971 Возвращает m->EraseImpl(key)
```

<a id="sym-1890291"></a>

## google::protobuf::internal::RustMapHelper::PlacementNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 974 · function

```
google::protobuf::MessageLite * google::protobuf::internal::RustMapHelper::PlacementNew(const MessageLite * prototype,void * mem)
```

AST · строки 974–977

```
976 Возвращает prototype->GetClassData()->PlacementNew(mem, /* arena = */ nullptr)
```

<a id="sym-1890292"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1016 · function

```
google::protobuf::Map::Map()
```

AST · строки 1016–1016

```
1016 Инициализирует — : Base(nullptr, GetTypeInfo())
1016 Вызывает StaticValidityCheck()
```

<a id="sym-1890293"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1017 · function

```
google::protobuf::Map::Map(const Map & other)
```

AST · строки 1017–1017

```
1017 Инициализирует — : Map(nullptr, other)
1017 Пустое тело функции.
```

<a id="sym-1890294"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1021 · function

```
google::protobuf::Map::Map(Arena * arena)
```

AST · строки 1021–1023

```
1021 Инициализирует — : Base(arena, GetTypeInfo())
1022 Вызывает StaticValidityCheck()
```

<a id="sym-1890295"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1024 · function

```
google::protobuf::Map::Map(internal::InternalVisibility,Arena * arena)
```

AST · строки 1024–1024

```
1024 Инициализирует — : Map(arena)
1024 Пустое тело функции.
```

<a id="sym-1890296"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1025 · function

```
google::protobuf::Map::Map(internal::InternalVisibility,Arena * arena,const Map & other)
```

AST · строки 1025–1026

```
1026 Инициализирует — : Map(arena, other)
1026 Пустое тело функции.
```

<a id="sym-1890297"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1028 · function

```
google::protobuf::Map::Map(Map && other)
```

AST · строки 1028–1034

```
1028 Инициализирует — : Map()
1029 Если (other.arena() != nullptr)
1030   Записывает в *this значение other
1031 Иначе
1032   Вызывает swap(other)
```

<a id="sym-1890298"></a>

## google::protobuf::Map::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1036 · function

```
Map & google::protobuf::Map::operator =(Map && other)
```

Границы Ctags · строки 1036–1045

```
1037 Если (this != &other)
1038   Если (arena() != other.arena())
1039     Записывает в *this значение other
1040   Иначе
1041     Вызывает swap(other)
1044 Возвращает *this
```

<a id="sym-1890299"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1048 · function

```
google::protobuf::Map::Map(const InputIt & first,const InputIt & last)
```

AST · строки 1048–1050

```
1048 Инициализирует — : Map()
1049 Вызывает insert(first, last)
```

<a id="sym-1890300"></a>

## google::protobuf::Map::~Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1052 · function

```
google::protobuf::Map::~Map()
```

AST · строки 1052–1059

```
1055 Вызывает StaticValidityCheck()
1057 Вызывает this->AssertLoadFactor()
1058 Вызывает this->ClearTable(false)
```

<a id="sym-1890301"></a>

## google::protobuf::Map::Map

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1062 · function

```
google::protobuf::Map::Map(Arena * arena,const Map & other)
```

AST · строки 1062–1065

```
1062 Инициализирует — : Map(arena)
1063 Вызывает StaticValidityCheck()
1064 Вызывает CopyFromImpl(other)
```

<a id="sym-1890302"></a>

## google::protobuf::Map::StaticValidityCheck

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1078 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Map::StaticValidityCheck()
```

AST · строки 1078–1112

```
1079 Операция — static_assert(alignof(internal::NodeBase) >= alignof(mapped_type), "Alignment of mapped type is too high.");
1081 Операция — static_assert( absl::disjunction<internal::is_supported_integral_type<key_type>, internal::is_supported_string_type<key_type>, internal::is_internal_map_key_type<key_type>>::value, "We only support integer, string, or designated internal key " "types.");
1087 Операция — static_assert(absl::disjunction< internal::is_supported_scalar_type<mapped_type>, is_proto_enum<mapped_type>, internal::is_supported_message_type<mapped_type>, internal::is_internal_map_value_type<mapped_type>>::value, "We only support scalar, Message, and designated internal " "mapped types.");
1096 Операция — static_assert( sizeof(Map) == sizeof(internal::UntypedMapBase), "Map must not have any data members beyond what is in UntypedMapBase.");
1101 Если (std::is_scalar_v<key_type>)
1102   Операция — static_assert(sizeof(key_type) <= sizeof(uint64_t), "Scalar must be <= than uint64_t");
1105 Если (std::is_scalar_v<mapped_type>)
1106   Операция — static_assert(sizeof(mapped_type) <= sizeof(uint64_t), "Scalar must be <= than uint64_t");
1109 Операция — static_assert(internal::kMaxMessageAlignment >= sizeof(uint64_t));
1110 Операция — static_assert(sizeof(Node) - sizeof(internal::NodeBase) >= sizeof(uint64_t), "We must have at least this bytes for MpMap initialization");
```

<a id="sym-1890303"></a>

## google::protobuf::Map::const_iterator::const_iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1145 · function

```
google::protobuf::Map::const_iterator::const_iterator()
```

AST · строки 1145–1145

```
1145 Инициализирует — : BaseIt{nullptr, nullptr, 0}
1145 Пустое тело функции.
```

<a id="sym-1890304"></a>

## google::protobuf::Map::const_iterator::const_iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1146 · prototype

```
google::protobuf::Map::const_iterator::const_iterator(const const_iterator &)
```

Явное объявление · строки 1146–1146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890305"></a>

## google::protobuf::Map::const_iterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1147 · prototype

```
const_iterator & google::protobuf::Map::const_iterator::operator =(const const_iterator &)
```

Явное объявление · строки 1147–1147

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1890306"></a>

## google::protobuf::Map::const_iterator::const_iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1148 · function

```
google::protobuf::Map::const_iterator::const_iterator(BaseIt it)
```

AST · строки 1148–1148

```
1148 Инициализирует — : BaseIt(it)
1148 Пустое тело функции.
```

<a id="sym-1890307"></a>

## google::protobuf::Map::const_iterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1150 · function

```
reference google::protobuf::Map::const_iterator::operator *() const
```

AST · строки 1150–1150

```
1150 Возвращает static_cast<Node*>(this->node_)->kv
```

<a id="sym-1890308"></a>

## google::protobuf::Map::const_iterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1151 · function

```
pointer google::protobuf::Map::const_iterator::operator ->() const
```

AST с фрагментами · строки 1151–1151

```
1151 Возвращает &(operator*())
```

<a id="sym-1890309"></a>

## google::protobuf::Map::const_iterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1153 · function

```
const_iterator & google::protobuf::Map::const_iterator::operator ++()
```

Границы Ctags · строки 1153–1156

```
1154 Вызывает this->PlusPlus()
1155 Возвращает *this
```

<a id="sym-1890310"></a>

## google::protobuf::Map::const_iterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1157 · function

```
const_iterator google::protobuf::Map::const_iterator::operator ++(int)
```

AST · строки 1157–1161

```
1158 Объявляет — auto copy = *this;
1159 Вызывает this->PlusPlus()
1160 Возвращает copy
```

<a id="sym-1890311"></a>

## google::protobuf::Map::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1163 · function

```
bool google::protobuf::Map::operator ==(const const_iterator & a,const const_iterator & b)
```

Возвращает результат a.Equals с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1165

```
1164 Возвращает a.Equals(b)
```

<a id="sym-1890312"></a>

## google::protobuf::Map::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1166 · function

```
bool google::protobuf::Map::operator !=(const const_iterator & a,const const_iterator & b)
```

AST · строки 1166–1168

```
1167 Возвращает !a.Equals(b)
```

<a id="sym-1890313"></a>

## google::protobuf::Map::iterator::iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1187 · function

```
google::protobuf::Map::iterator::iterator()
```

AST · строки 1187–1187

```
1187 Инициализирует — : BaseIt{nullptr, nullptr, 0}
1187 Пустое тело функции.
```

<a id="sym-1890314"></a>

## google::protobuf::Map::iterator::iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1188 · prototype

```
google::protobuf::Map::iterator::iterator(const iterator &)
```

Явное объявление · строки 1188–1188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890315"></a>

## google::protobuf::Map::iterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1189 · prototype

```
iterator & google::protobuf::Map::iterator::operator =(const iterator &)
```

Явное объявление · строки 1189–1189

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1890316"></a>

## google::protobuf::Map::iterator::iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1190 · function

```
google::protobuf::Map::iterator::iterator(BaseIt it)
```

AST · строки 1190–1190

```
1190 Инициализирует — : BaseIt(it)
1190 Пустое тело функции.
```

<a id="sym-1890317"></a>

## google::protobuf::Map::iterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1192 · function

```
reference google::protobuf::Map::iterator::operator *() const
```

AST · строки 1192–1192

```
1192 Возвращает static_cast<Node*>(this->node_)->kv
```

<a id="sym-1890318"></a>

## google::protobuf::Map::iterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1193 · function

```
pointer google::protobuf::Map::iterator::operator ->() const
```

AST с фрагментами · строки 1193–1193

```
1193 Возвращает &(operator*())
```

<a id="sym-1890319"></a>

## google::protobuf::Map::iterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1195 · function

```
iterator & google::protobuf::Map::iterator::operator ++()
```

Границы Ctags · строки 1195–1198

```
1196 Вызывает this->PlusPlus()
1197 Возвращает *this
```

<a id="sym-1890320"></a>

## google::protobuf::Map::iterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1199 · function

```
iterator google::protobuf::Map::iterator::operator ++(int)
```

AST · строки 1199–1203

```
1200 Объявляет — auto copy = *this;
1201 Вызывает this->PlusPlus()
1202 Возвращает copy
```

<a id="sym-1890321"></a>

## google::protobuf::Map::iterator::operator const_iterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1206 · function

```
google::protobuf::Map::iterator::operator const_iterator() const
```

Границы Ctags · строки 1206–1208

```
1207 Возвращает const_iterator(static_cast<const BaseIt&>(*this))
```

<a id="sym-1890322"></a>

## google::protobuf::Map::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1210 · function

```
bool google::protobuf::Map::operator ==(const iterator & a,const iterator & b)
```

Возвращает результат a.Equals с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1212

```
1211 Возвращает a.Equals(b)
```

<a id="sym-1890323"></a>

## google::protobuf::Map::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1213 · function

```
bool google::protobuf::Map::operator !=(const iterator & a,const iterator & b)
```

AST · строки 1213–1215

```
1214 Возвращает !a.Equals(b)
```

<a id="sym-1890324"></a>

## google::protobuf::Map::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1222 · function

```
iterator google::protobuf::Map::begin()
```

Границы Ctags · строки 1222–1224

```
1223 Возвращает iterator(Base::begin())
```

<a id="sym-1890325"></a>

## google::protobuf::Map::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1225 · function

```
iterator google::protobuf::Map::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1225–1225

```
1225 Возвращает iterator()
```

<a id="sym-1890326"></a>

## google::protobuf::Map::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1226 · function

```
const_iterator google::protobuf::Map::begin() const
```

Границы Ctags · строки 1226–1228

```
1227 Возвращает const_iterator(Base::begin())
```

<a id="sym-1890327"></a>

## google::protobuf::Map::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1229 · function

```
const_iterator google::protobuf::Map::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1229–1231

```
1230 Возвращает const_iterator()
```

<a id="sym-1890328"></a>

## google::protobuf::Map::cbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1232 · function

```
const_iterator google::protobuf::Map::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1232–1234

```
1233 Возвращает begin()
```

<a id="sym-1890329"></a>

## google::protobuf::Map::cend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1235 · function

```
const_iterator google::protobuf::Map::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1235–1235

```
1235 Возвращает end()
```

<a id="sym-1890330"></a>

## google::protobuf::Map::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1242 · function

```
T & google::protobuf::Map::operator [](const key_arg<K> & key)
```

Границы Ctags · строки 1242–1244

```
1243 Возвращает try_emplace(key).first->second
```

<a id="sym-1890331"></a>

## google::protobuf::Map::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1249 · function

```
T & google::protobuf::Map::operator [](key_arg<K> && key)
```

Границы Ctags · строки 1249–1251

```
1250 Возвращает try_emplace(std::forward<K>(key)).first->second
```

<a id="sym-1890332"></a>

## google::protobuf::Map::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1254 · function

```
const T & google::protobuf::Map::at(const key_arg<K> & key) const
```

Границы Ctags · строки 1254–1258

```
1255 Объявляет — const_iterator it = find(key);
1256 Операция — ABSL_CHECK(it != end()) << "key not found: " << static_cast<Key>(key)
1257 Возвращает it->second
```

<a id="sym-1890333"></a>

## google::protobuf::Map::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1261 · function

```
T & google::protobuf::Map::at(const key_arg<K> & key)
```

Границы Ctags · строки 1261–1265

```
1262 Объявляет — iterator it = find(key);
1263 Операция — ABSL_CHECK(it != end()) << "key not found: " << static_cast<Key>(key)
1264 Возвращает it->second
```

<a id="sym-1890334"></a>

## google::protobuf::Map::count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1269 · function

```
size_type google::protobuf::Map::count(const key_arg<K> & key) const
```

AST · строки 1269–1271

```
1270 Возвращает find(key) == end() ? 0 : 1
```

<a id="sym-1890335"></a>

## google::protobuf::Map::find

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1274 · function

```
const_iterator google::protobuf::Map::find(const key_arg<K> & key) const
```

AST · строки 1274–1277

```
1276 Возвращает const_cast<Map*>(this)->find(key)
```

<a id="sym-1890336"></a>

## google::protobuf::Map::find

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1279 · function

```
iterator google::protobuf::Map::find(const key_arg<K> & key)
```

Границы Ctags · строки 1279–1283

```
1280 Объявляет — auto res = this->FindHelper(TS::ToView(key));
1281 Возвращает iterator(internal::UntypedMapIterator{static_cast<Node*>(res.node), this, res.bucket})
```

<a id="sym-1890337"></a>

## google::protobuf::Map::contains

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1286 · function

```
bool google::protobuf::Map::contains(const key_arg<K> & key) const
```

AST · строки 1286–1288

```
1287 Возвращает find(key) != end()
```

<a id="sym-1890338"></a>

## google::protobuf::Map::equal_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1291 · function

```
std::pair<const_iterator,const_iterator> google::protobuf::Map::equal_range(const key_arg<K> & key) const
```

AST · строки 1291–1300

```
1293 Объявляет — const_iterator it = find(key);
1294 Если (it == end())
1295   Возвращает std::pair<const_iterator, const_iterator>(it, it)
1296 Иначе
1297   Объявляет — const_iterator begin = it++;
1298   Возвращает std::pair<const_iterator, const_iterator>(begin, it)
```

<a id="sym-1890339"></a>

## google::protobuf::Map::equal_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1303 · function

```
std::pair<iterator,iterator> google::protobuf::Map::equal_range(const key_arg<K> & key)
```

AST · строки 1303–1312

```
1305 Объявляет — iterator it = find(key);
1306 Если (it == end())
1307   Возвращает std::pair<iterator, iterator>(it, it)
1308 Иначе
1309   Объявляет — iterator begin = it++;
1310   Возвращает std::pair<iterator, iterator>(begin, it)
```

<a id="sym-1890340"></a>

## google::protobuf::Map::try_emplace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1316 · function

```
std::pair<iterator,bool> google::protobuf::Map::try_emplace(K && k,Args &&...args)
```

AST · строки 1316–1345

```
1321 Если (Arena::is_arena_constructable<mapped_type>::value)
1322   Если (sizeof...(Args) == 0)
1324     Возвращает TryEmplaceInternal(std::forward<K>(k))
1325   Иначе
1327     Объявляет — auto p = TryEmplaceInternal(std::forward<K>(k));
1328     Если (p.second)
1329       Если (std::is_same<void(typename std::decay<Args>::type...), void(mapped_type)>::value)
1332         Записывает в p.first->second значение (std::forward<Args>(args), ...)
1333       Иначе
1334         Записывает в p.first->second значение mapped_type(std::forward<Args>(args)...)
1337     Возвращает p
1339 Иначе
1342   Возвращает TryEmplaceInternal(std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-1890341"></a>

## google::protobuf::Map::insert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1346 · function

```
std::pair<iterator,bool> google::protobuf::Map::insert(init_type && value)
```

Границы Ctags · строки 1346–1349

```
1348 Возвращает try_emplace(std::move(value.first), std::move(value.second))
```

<a id="sym-1890342"></a>

## google::protobuf::Map::insert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1351 · function

```
std::pair<iterator,bool> google::protobuf::Map::insert(P && value)
```

Границы Ctags · строки 1351–1354

```
1352 Возвращает try_emplace(std::forward<P>(value).first, std::forward<P>(value).second)
```

<a id="sym-1890343"></a>

## google::protobuf::Map::emplace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1356 · function

```
std::pair<iterator,bool> google::protobuf::Map::emplace(Args &&...args)
```

Границы Ctags · строки 1356–1366

```
1361 Если (std::is_constructible<init_type, Args...>::value)
1362   Возвращает insert(init_type(std::forward<Args>(args)...))
1363 Иначе
1364   Возвращает insert(value_type(std::forward<Args>(args)...))
```

<a id="sym-1890344"></a>

## google::protobuf::Map::insert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1368 · function

```
void google::protobuf::Map::insert(InputIt first,InputIt last)
```

AST · строки 1368–1373

```
1369 Цикл — for (; first != last; ++first)
1370   Объявляет — auto&& pair = *first;
1371   Вызывает try_emplace(pair.first, pair.second)
```

<a id="sym-1890345"></a>

## google::protobuf::Map::insert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1374 · function

```
void google::protobuf::Map::insert(std::initializer_list<init_type> values)
```

AST · строки 1374–1376

```
1375 Вызывает insert(values.begin(), values.end())
```

<a id="sym-1890346"></a>

## google::protobuf::Map::insert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1379 · function

```
void google::protobuf::Map::insert(std::initializer_list<P> values)
```

AST · строки 1379–1381

```
1380 Вызывает insert(values.begin(), values.end())
```

<a id="sym-1890347"></a>

## google::protobuf::Map::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1385 · function

```
size_type google::protobuf::Map::erase(const key_arg<K> & key)
```

AST · строки 1385–1387

```
1386 Возвращает this->EraseImpl(TS::ToView(key))
```

<a id="sym-1890348"></a>

## google::protobuf::Map::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1389 · function

```
iterator google::protobuf::Map::erase(iterator pos)
```

Границы Ctags · строки 1389–1394

```
1390 Объявляет — auto next = std::next(pos);
1391 Вызывает ABSL_DCHECK_EQ(pos.m_, static_cast<Base*>(this))
1392 Вызывает this->EraseImpl(pos.bucket_index_, static_cast<Node*>(pos.node_), true)
1393 Возвращает next
```

<a id="sym-1890349"></a>

## google::protobuf::Map::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1396 · function

```
void google::protobuf::Map::erase(iterator first,iterator last)
```

AST · строки 1396–1400

```
1397 Цикл с условием — while (first != last)
1398   Записывает в first значение erase(first)
```

<a id="sym-1890350"></a>

## google::protobuf::Map::clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1402 · function

```
void google::protobuf::Map::clear()
```

Передаёт управление this->ClearTable с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1402–1402

```
1402 Вызывает this->ClearTable(true)
```

<a id="sym-1890351"></a>

## google::protobuf::Map::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1405 · function

```
Map & google::protobuf::Map::operator =(const Map & other)
```

Границы Ctags · строки 1405–1411

```
1406 Если (this != &other)
1407   Вызывает clear()
1408   Вызывает CopyFromImpl(other)
1410 Возвращает *this
```

<a id="sym-1890352"></a>

## google::protobuf::Map::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1413 · function

```
void google::protobuf::Map::swap(Map & other)
```

AST · строки 1413–1425

```
1414 Если (arena() == other.arena())
1415   Вызывает InternalSwap(&other)
1416 Иначе
1417   Объявляет — size_t other_size = other.size();
1418   Объявляет — Node* other_copy = this->CloneFromOther(other);
1419   Записывает в other значение *this
1420   Вызывает this->clear()
1421   Если (other_size != 0)
1422     Вызывает this->MergeIntoEmpty(other_copy, other_size)
```

<a id="sym-1890353"></a>

## google::protobuf::Map::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1427 · function

```
void google::protobuf::Map::InternalSwap(Map * other)
```

Передаёт управление internal::UntypedMapBase::InternalSwap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1427–1429

```
1428 Вызывает internal::UntypedMapBase::InternalSwap(other)
```

<a id="sym-1890354"></a>

## google::protobuf::Map::hash_function

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1431 · function

```
hasher google::protobuf::Map::hash_function() const
```

AST · строки 1431–1431

```
1431 Возвращает {}
```

<a id="sym-1890355"></a>

## google::protobuf::Map::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1433 · function

```
size_t google::protobuf::Map::SpaceUsedExcludingSelfLong() const
```

AST · строки 1433–1436

```
1434 Если (empty())
1434   Возвращает 0
1435 Возвращает internal::UntypedMapBase::SpaceUsedExcludingSelfLong()
```

<a id="sym-1890356"></a>

## google::protobuf::Map::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1438 · function

```
size_t google::protobuf::Map::InternalGetArenaOffset(internal::InternalVisibility)
```

Возвращает результат PROTOBUF_FIELD_OFFSET с аргументами Map, arena_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1438–1440

```
1439 Возвращает PROTOBUF_FIELD_OFFSET(Map, arena_)
```

<a id="sym-1890357"></a>

## google::protobuf::Map::GetTypeInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1450 · function

```
auto google::protobuf::Map::GetTypeInfo()
```

AST · строки 1450–1457

```
1451 Возвращает internal::UntypedMapBase::TypeInfo{ sizeof(Node), PROTOBUF_FIELD_OFFSET(Node, kv.second), static_cast<uint8_t>(internal::UntypedMapBase::StaticTypeKind<Key>()), static_cast<uint8_t>(internal::UntypedMapBase::StaticTypeKind<T>()), }
```

<a id="sym-1890358"></a>

## google::protobuf::Map::DeleteNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1459 · function

```
void google::protobuf::Map::DeleteNode(Node * node)
```

AST · строки 1459–1465

```
1460 Если (this->arena_ == nullptr)
1461   Вызывает node->kv.first.~key_type()
1462   Вызывает node->kv.second.~mapped_type()
1463   Вызывает this->DeallocNode(node, sizeof(Node))
```

<a id="sym-1890359"></a>

## google::protobuf::Map::CreateNode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1468 · function

```
PROTOBUF_ALWAYS_INLINE Node * google::protobuf::Map::CreateNode(K && k,Args &&...args)
```

AST · строки 1468–1489

```
1470 Операция — using TypeToInit = typename std::conditional< std::is_same<typename std::decay<K>::type, key_type>::value, K&&, key_type>::type;
1473 Объявляет — Node* node = static_cast<Node*>(this->AllocNode(sizeof(Node)));
1479 Если (!internal::InitializeMapKey(const_cast<Key*>(&node->kv.first), std::forward<K>(k), this->arena_))
1481   Вызывает Arena::CreateInArenaStorage(const_cast<Key*>(&node->kv.first), this->arena_, static_cast<TypeToInit>(std::forward<K>(k)))
1486 Вызывает Arena::CreateInArenaStorage(&node->kv.second, this->arena_, std::forward<Args>(args)...)
1488 Возвращает node
```

<a id="sym-1890360"></a>

## google::protobuf::Map::CloneFromOther

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1493 · function

```
PROTOBUF_NOINLINE Node * google::protobuf::Map::CloneFromOther(const Map & other)
```

AST · строки 1493–1507

```
1494 Объявляет — Node* head = nullptr;
1495 Перебор — for (const auto& [key, value] : other)
1496   Объявляет — Node* new_node;
1497   Если (std::is_base_of_v<MessageLite, mapped_type>)
1498     Записывает в new_node значение CreateNode(key)
1499     Записывает в new_node->kv.second значение value
1500   Иначе
1501     Записывает в new_node значение CreateNode(key, value)
1503   Записывает в new_node->next значение head
1504   Записывает в head значение new_node
1506 Возвращает head
```

<a id="sym-1890361"></a>

## google::protobuf::Map::CopyFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1509 · function

```
void google::protobuf::Map::CopyFromImpl(const Map & other)
```

AST · строки 1509–1515

```
1510 Если (other.empty())
1510   Завершает вызов без значения
1514 Вызывает this->MergeIntoEmpty(CloneFromOther(other), other.size())
```

<a id="sym-1890362"></a>

## google::protobuf::Map::TryEmplaceInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1518 · function

```
std::pair<iterator,bool> google::protobuf::Map::TryEmplaceInternal(K && k,Args &&...args)
```

AST · строки 1518–1536

```
1519 Объявляет — auto p = this->FindHelper(TS::ToView(k));
1520 Объявляет — internal::map_index_t b = p.bucket;
1522 Если (p.node != nullptr)
1523   Возвращает std::make_pair(iterator(internal::UntypedMapIterator{ static_cast<Node*>(p.node), this, p.bucket}), false)
1528 Если (this->ResizeIfLoadIsOutOfRange(this->num_elements_ + 1))
1529   Записывает в b значение this->BucketNumber(TS::ToView(k))
1531 Объявляет — auto* node = CreateNode(std::forward<K>(k), std::forward<Args>(args)...);
1532 Вызывает this->InsertUnique(b, node)
1533 Операция — ++this->num_elements_
1534 Возвращает std::make_pair(iterator(internal::UntypedMapIterator{node, this, b}), true)
```

<a id="sym-1890363"></a>

## google::protobuf::internal::MapMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map.h, строка 1556 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::MapMergeFrom(Map<T...> & dest,const Map<T...> & src)
```

AST · строки 1556–1560

```
1557 Перебор — for (const auto& elem : src)
1558   Записывает в dest[elem.first] значение elem.second
```

<a id="sym-1890364"></a>

## google::protobuf::internal::MapEntry::MapEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_entry.h, строка 80 · function

```
google::protobuf::internal::MapEntry::MapEntry()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1890365"></a>

## google::protobuf::internal::MapEntry::MapEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_entry.h, строка 84 · prototype

```
google::protobuf::internal::MapEntry::MapEntry(const MapEntry &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890366"></a>

## google::protobuf::internal::MapEntry::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_entry.h, строка 85 · prototype

```
MapEntry & google::protobuf::internal::MapEntry::operator =(const MapEntry &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890367"></a>

## google::protobuf::internal::MapEntry::~MapEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_entry.h, строка 87 · function

```
google::protobuf::internal::MapEntry::~MapEntry()
```

AST · строки 87–98

```
92 Операция — static_assert(!std::is_base_of<Message, Value>::value || std::is_same<Message, Value>::value, "");
96 Если (GetArena() != nullptr)
96   Завершает вызов без значения
97 Вызывает SharedDtor(*this)
```

<a id="sym-1890368"></a>

## google::protobuf::internal::MapEntry::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_entry.h, строка 108 · function

```
void google::protobuf::internal::MapEntry::SharedDtor(MessageLite & msg)
```

AST · строки 108–113

```
109 Объявляет — auto& this_ = static_cast<MapEntry&>(msg);
110 Вызывает this_._internal_metadata_.template Delete<UnknownFieldSet>()
111 Вызывает KeyTypeHandler::DeleteNoArena(this_._impl_.key_)
112 Вызывает ValueTypeHandler::DeleteNoArena(this_._impl_.value_)
```

<a id="sym-1890369"></a>

## google::protobuf::MapKey::MapKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 76 · prototype

```
google::protobuf::MapKey::MapKey()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890370"></a>

## google::protobuf::MapKey::MapKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 77 · prototype

```
google::protobuf::MapKey::MapKey(const MapKey &)
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890371"></a>

## google::protobuf::MapKey::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 78 · prototype

```
MapKey & google::protobuf::MapKey::operator =(const MapKey &)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1890372"></a>

## google::protobuf::MapKey::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 80 · function

```
FieldDescriptor::CppType google::protobuf::MapKey::type() const
```

AST · строки 80–87

```
81 Если (type_ == FieldDescriptor::CppType())
82   Операция — ABSL_LOG(FATAL) << "Protocol Buffer map usage error:\n" << "MapKey::type MapKey is not initialized. " << "Call set methods to initialize MapKey."
86 Возвращает type_
```

<a id="sym-1890373"></a>

## google::protobuf::MapKey::SetInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 89 · function

```
void google::protobuf::MapKey::SetInt64Value(int64_t value)
```

AST · строки 89–92

```
90 Вызывает SetType(FieldDescriptor::CPPTYPE_INT64)
91 Записывает в val_.int64_value значение value
```

<a id="sym-1890374"></a>

## google::protobuf::MapKey::SetUInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 93 · function

```
void google::protobuf::MapKey::SetUInt64Value(uint64_t value)
```

AST · строки 93–96

```
94 Вызывает SetType(FieldDescriptor::CPPTYPE_UINT64)
95 Записывает в val_.uint64_value значение value
```

<a id="sym-1890375"></a>

## google::protobuf::MapKey::SetInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 97 · function

```
void google::protobuf::MapKey::SetInt32Value(int32_t value)
```

AST · строки 97–100

```
98 Вызывает SetType(FieldDescriptor::CPPTYPE_INT32)
99 Записывает в val_.int32_value значение value
```

<a id="sym-1890376"></a>

## google::protobuf::MapKey::SetUInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 101 · function

```
void google::protobuf::MapKey::SetUInt32Value(uint32_t value)
```

AST · строки 101–104

```
102 Вызывает SetType(FieldDescriptor::CPPTYPE_UINT32)
103 Записывает в val_.uint32_value значение value
```

<a id="sym-1890377"></a>

## google::protobuf::MapKey::SetBoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 105 · function

```
void google::protobuf::MapKey::SetBoolValue(bool value)
```

AST · строки 105–108

```
106 Вызывает SetType(FieldDescriptor::CPPTYPE_BOOL)
107 Записывает в val_.bool_value значение value
```

<a id="sym-1890378"></a>

## google::protobuf::MapKey::SetStringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 109 · function

```
void google::protobuf::MapKey::SetStringValue(absl::string_view val)
```

AST · строки 109–112

```
110 Вызывает SetType(FieldDescriptor::CPPTYPE_STRING)
111 Записывает в val_.string_value значение val
```

<a id="sym-1890379"></a>

## google::protobuf::MapKey::GetInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 114 · function

```
int64_t google::protobuf::MapKey::GetInt64Value() const
```

AST · строки 114–117

```
115 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT64, "MapKey::GetInt64Value")
116 Возвращает val_.int64_value
```

<a id="sym-1890380"></a>

## google::protobuf::MapKey::GetUInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 118 · function

```
uint64_t google::protobuf::MapKey::GetUInt64Value() const
```

AST · строки 118–121

```
119 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT64, "MapKey::GetUInt64Value")
120 Возвращает val_.uint64_value
```

<a id="sym-1890381"></a>

## google::protobuf::MapKey::GetInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 122 · function

```
int32_t google::protobuf::MapKey::GetInt32Value() const
```

AST · строки 122–125

```
123 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT32, "MapKey::GetInt32Value")
124 Возвращает val_.int32_value
```

<a id="sym-1890382"></a>

## google::protobuf::MapKey::GetUInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 126 · function

```
uint32_t google::protobuf::MapKey::GetUInt32Value() const
```

AST · строки 126–129

```
127 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT32, "MapKey::GetUInt32Value")
128 Возвращает val_.uint32_value
```

<a id="sym-1890383"></a>

## google::protobuf::MapKey::GetBoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 130 · function

```
bool google::protobuf::MapKey::GetBoolValue() const
```

AST · строки 130–133

```
131 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_BOOL, "MapKey::GetBoolValue")
132 Возвращает val_.bool_value
```

<a id="sym-1890384"></a>

## google::protobuf::MapKey::GetStringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 134 · function

```
absl::string_view google::protobuf::MapKey::GetStringValue() const
```

AST · строки 134–137

```
135 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_STRING, "MapKey::GetStringValue")
136 Возвращает val_.string_value
```

<a id="sym-1890385"></a>

## google::protobuf::MapKey::operator <

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 139 · function

```
bool google::protobuf::MapKey::operator <(const MapKey & other) const
```

AST · строки 139–166

```
140 Если (type_ != other.type_)
143   Операция — ABSL_LOG(FATAL) << "Unsupported: type mismatch"
145 Выбор ветви — switch (type())
146   Ветка FieldDescriptor::CPPTYPE_DOUBLE
147   Ветка FieldDescriptor::CPPTYPE_FLOAT
148   Ветка FieldDescriptor::CPPTYPE_ENUM
149   Ветка FieldDescriptor::CPPTYPE_MESSAGE
150     Операция — ABSL_LOG(FATAL) << "Unsupported"
151     Возвращает false
152   Ветка FieldDescriptor::CPPTYPE_STRING
153     Возвращает val_.string_value < other.val_.string_value
154   Ветка FieldDescriptor::CPPTYPE_INT64
155     Возвращает val_.int64_value < other.val_.int64_value
156   Ветка FieldDescriptor::CPPTYPE_INT32
157     Возвращает val_.int32_value < other.val_.int32_value
158   Ветка FieldDescriptor::CPPTYPE_UINT64
159     Возвращает val_.uint64_value < other.val_.uint64_value
160   Ветка FieldDescriptor::CPPTYPE_UINT32
161     Возвращает val_.uint32_value < other.val_.uint32_value
162   Ветка FieldDescriptor::CPPTYPE_BOOL
163     Возвращает val_.bool_value < other.val_.bool_value
165 Возвращает false
```

<a id="sym-1890386"></a>

## google::protobuf::MapKey::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 168 · function

```
bool google::protobuf::MapKey::operator ==(const MapKey & other) const
```

AST · строки 168–195

```
169 Если (type_ != other.type_)
171   Операция — ABSL_LOG(FATAL) << "Unsupported: type mismatch"
173 Выбор ветви — switch (type())
174   Ветка FieldDescriptor::CPPTYPE_DOUBLE
175   Ветка FieldDescriptor::CPPTYPE_FLOAT
176   Ветка FieldDescriptor::CPPTYPE_ENUM
177   Ветка FieldDescriptor::CPPTYPE_MESSAGE
178     Операция — ABSL_LOG(FATAL) << "Unsupported"
179     Выходит из ближайшего цикла или switch — break;
180   Ветка FieldDescriptor::CPPTYPE_STRING
181     Возвращает val_.string_value == other.val_.string_value
182   Ветка FieldDescriptor::CPPTYPE_INT64
183     Возвращает val_.int64_value == other.val_.int64_value
184   Ветка FieldDescriptor::CPPTYPE_INT32
185     Возвращает val_.int32_value == other.val_.int32_value
186   Ветка FieldDescriptor::CPPTYPE_UINT64
187     Возвращает val_.uint64_value == other.val_.uint64_value
188   Ветка FieldDescriptor::CPPTYPE_UINT32
189     Возвращает val_.uint32_value == other.val_.uint32_value
190   Ветка FieldDescriptor::CPPTYPE_BOOL
191     Возвращает val_.bool_value == other.val_.bool_value
193 Операция — ABSL_LOG(FATAL) << "Can't get here."
194 Возвращает false
```

<a id="sym-1890387"></a>

## google::protobuf::MapKey::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 197 · function

```
void google::protobuf::MapKey::CopyFrom(const MapKey & other)
```

AST · строки 197–225

```
198 Вызывает SetType(other.type())
199 Выбор ветви — switch (type_)
200   Ветка FieldDescriptor::CPPTYPE_DOUBLE
201   Ветка FieldDescriptor::CPPTYPE_FLOAT
202   Ветка FieldDescriptor::CPPTYPE_ENUM
203   Ветка FieldDescriptor::CPPTYPE_MESSAGE
204     Операция — ABSL_LOG(FATAL) << "Unsupported"
205     Выходит из ближайшего цикла или switch — break;
206   Ветка FieldDescriptor::CPPTYPE_STRING
207     Записывает в val_.string_value значение other.val_.string_value
208     Выходит из ближайшего цикла или switch — break;
209   Ветка FieldDescriptor::CPPTYPE_INT64
210     Записывает в val_.int64_value значение other.val_.int64_value
211     Выходит из ближайшего цикла или switch — break;
212   Ветка FieldDescriptor::CPPTYPE_INT32
213     Записывает в val_.int32_value значение other.val_.int32_value
214     Выходит из ближайшего цикла или switch — break;
215   Ветка FieldDescriptor::CPPTYPE_UINT64
216     Записывает в val_.uint64_value значение other.val_.uint64_value
217     Выходит из ближайшего цикла или switch — break;
218   Ветка FieldDescriptor::CPPTYPE_UINT32
219     Записывает в val_.uint32_value значение other.val_.uint32_value
220     Выходит из ближайшего цикла или switch — break;
221   Ветка FieldDescriptor::CPPTYPE_BOOL
222     Записывает в val_.bool_value значение other.val_.bool_value
223     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1890388"></a>

## google::protobuf::AbslHashValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 234 · function

```
auto google::protobuf::AbslHashValue(H state,const MapKey & key)
```

AST · строки 234–251

```
235 Выбор ветви — switch (key.type())
236   Ветка FieldDescriptor::CPPTYPE_STRING
237     Возвращает H::combine(std::move(state), key.GetStringValue())
238   Ветка FieldDescriptor::CPPTYPE_INT64
239     Возвращает H::combine(std::move(state), key.GetInt64Value())
240   Ветка FieldDescriptor::CPPTYPE_INT32
241     Возвращает H::combine(std::move(state), key.GetInt32Value())
242   Ветка FieldDescriptor::CPPTYPE_UINT64
243     Возвращает H::combine(std::move(state), key.GetUInt64Value())
244   Ветка FieldDescriptor::CPPTYPE_UINT32
245     Возвращает H::combine(std::move(state), key.GetUInt32Value())
246   Ветка FieldDescriptor::CPPTYPE_BOOL
247     Возвращает H::combine(std::move(state), key.GetBoolValue())
248   Ветка default
249     Вызывает internal::Unreachable()
```

<a id="sym-1890389"></a>

## google::protobuf::MapKey::KeyValue::KeyValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 254 · function

```
google::protobuf::MapKey::KeyValue::KeyValue()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1890390"></a>

## google::protobuf::MapKey::SetType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 263 · function

```
void google::protobuf::MapKey::SetType(FieldDescriptor::CppType type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–263

```
263 Записывает в type_ значение type
```

<a id="sym-1890391"></a>

## google::protobuf::internal::GetMapEntryValuePrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 290 · function

```
const Message & google::protobuf::internal::GetMapEntryValuePrototype(const Message & default_entry)
```

Границы Ctags · строки 290–293

```
291 Возвращает default_entry.GetReflection()->GetMessage( default_entry, default_entry.GetDescriptor()->map_value())
```

<a id="sym-1890392"></a>

## google::protobuf::internal::MapFieldBase::MapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 300 · function

```
google::protobuf::internal::MapFieldBase::MapFieldBase(const void * prototype_as_void)
```

AST · строки 300–301

```
301 Инициализирует — : MapFieldBaseForParse(prototype_as_void)
301 Пустое тело функции.
```

<a id="sym-1890393"></a>

## google::protobuf::internal::MapFieldBase::MapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 302 · function

```
google::protobuf::internal::MapFieldBase::MapFieldBase(const Message * prototype,Arena * arena)
```

AST · строки 302–303

```
303 Инициализирует — : MapFieldBaseForParse(prototype, ToTaggedPtr(arena))
303 Пустое тело функции.
```

<a id="sym-1890394"></a>

## google::protobuf::internal::MapFieldBase::MapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 304 · prototype

```
google::protobuf::internal::MapFieldBase::MapFieldBase(const MapFieldBase &)
```

Явное объявление · строки 304–304

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890395"></a>

## google::protobuf::internal::MapFieldBase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 305 · prototype

```
MapFieldBase & google::protobuf::internal::MapFieldBase::operator =(const MapFieldBase &)
```

Явное объявление · строки 305–305

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890396"></a>

## google::protobuf::internal::MapFieldBase::~MapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 309 · prototype

```
google::protobuf::internal::MapFieldBase::~MapFieldBase()
```

Комментарий исходника

```
"protected" stops users from deleting a `MapFieldBase *`
```

<a id="sym-1890397"></a>

## google::protobuf::internal::MapFieldBase::GetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 315 · prototype

```
const RepeatedPtrFieldBase & google::protobuf::internal::MapFieldBase::GetRepeatedField() const
```

Комментарий исходника

```
Returns reference to internal repeated field. Data written using
Map's api prior to calling this function is guarantted to be
included in repeated field.
```

<a id="sym-1890398"></a>

## google::protobuf::internal::MapFieldBase::MutableRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 318 · prototype

```
RepeatedPtrFieldBase * google::protobuf::internal::MapFieldBase::MutableRepeatedField()
```

Комментарий исходника

```
Like above. Returns mutable pointer to the internal repeated field.
```

<a id="sym-1890399"></a>

## google::protobuf::internal::MapFieldBase::ContainsMapKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 320 · function

```
bool google::protobuf::internal::MapFieldBase::ContainsMapKey(const MapKey & map_key) const
```

AST · строки 320–322

```
321 Возвращает LookupMapValue(map_key, static_cast<MapValueConstRef*>(nullptr))
```

<a id="sym-1890400"></a>

## google::protobuf::internal::MapFieldBase::LookupMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 323 · function

```
bool google::protobuf::internal::MapFieldBase::LookupMapValue(const MapKey & map_key,MapValueConstRef * val) const
```

AST · строки 323–326

```
324 Вызывает SyncMapWithRepeatedField()
325 Возвращает LookupMapValueNoSync(map_key, val)
```

<a id="sym-1890401"></a>

## google::protobuf::internal::MapFieldBase::LookupMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 327 · prototype

```
bool google::protobuf::internal::MapFieldBase::LookupMapValue(const MapKey &,MapValueRef *) const
```

Явное объявление · строки 327–327

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890402"></a>

## google::protobuf::internal::MapFieldBase::InsertOrLookupMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 329 · prototype

```
bool google::protobuf::internal::MapFieldBase::InsertOrLookupMapValue(const MapKey & map_key,MapValueRef * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890403"></a>

## google::protobuf::internal::MapFieldBase::IsRepeatedFieldValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 332 · prototype

```
bool google::protobuf::internal::MapFieldBase::IsRepeatedFieldValid() const
```

Комментарий исходника

```
Returns whether changes to the map are reflected in the repeated field.
```

<a id="sym-1890404"></a>

## google::protobuf::internal::MapFieldBase::IsMapValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 334 · prototype

```
bool google::protobuf::internal::MapFieldBase::IsMapValid() const
```

Комментарий исходника

```
Insures operations after won't get executed before calling this.
```

<a id="sym-1890405"></a>

## google::protobuf::internal::MapFieldBase::DeleteMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 335 · prototype

```
bool google::protobuf::internal::MapFieldBase::DeleteMapValue(const MapKey & map_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890406"></a>

## google::protobuf::internal::MapFieldBase::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 336 · prototype

```
void google::protobuf::internal::MapFieldBase::MergeFrom(const MapFieldBase & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890407"></a>

## google::protobuf::internal::MapFieldBase::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 337 · prototype

```
void google::protobuf::internal::MapFieldBase::Swap(MapFieldBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890408"></a>

## google::protobuf::internal::MapFieldBase::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 338 · prototype

```
void google::protobuf::internal::MapFieldBase::InternalSwap(MapFieldBase * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890409"></a>

## google::protobuf::internal::MapFieldBase::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 340 · prototype

```
int google::protobuf::internal::MapFieldBase::size() const
```

Комментарий исходника

```
Sync Map with repeated field and returns the size of map.
```

<a id="sym-1890410"></a>

## google::protobuf::internal::MapFieldBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 341 · prototype

```
void google::protobuf::internal::MapFieldBase::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890411"></a>

## google::protobuf::internal::MapFieldBase::SetMapIteratorValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 342 · prototype

```
void google::protobuf::internal::MapFieldBase::SetMapIteratorValue(MapIterator * map_iter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890412"></a>

## google::protobuf::internal::MapFieldBase::MapBegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 344 · prototype

```
void google::protobuf::internal::MapFieldBase::MapBegin(MapIterator * map_iter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890413"></a>

## google::protobuf::internal::MapFieldBase::MapEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 345 · prototype

```
void google::protobuf::internal::MapFieldBase::MapEnd(MapIterator * map_iter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890414"></a>

## google::protobuf::internal::MapFieldBase::EqualIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 346 · prototype

```
bool google::protobuf::internal::MapFieldBase::EqualIterator(const MapIterator & a,const MapIterator & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890415"></a>

## google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 350 · prototype

```
size_t google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelfLong() const
```

Комментарий исходника

```
Returns the number of bytes used by the repeated field, excluding
sizeof(*this)
```

<a id="sym-1890416"></a>

## google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelf

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 352 · function

```
int google::protobuf::internal::MapFieldBase::SpaceUsedExcludingSelf() const
```

AST · строки 352–354

```
353 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-1890417"></a>

## google::protobuf::internal::MapFieldBase::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 356 · function

```
size_t google::protobuf::internal::MapFieldBase::InternalGetArenaOffset(internal::InternalVisibility)
```

Возвращает результат PROTOBUF_FIELD_OFFSET с аргументами MapFieldBase, payload_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–358

```
357 Возвращает PROTOBUF_FIELD_OFFSET(MapFieldBase, payload_)
```

<a id="sym-1890418"></a>

## google::protobuf::internal::MapFieldBase::GetPrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 361 · function

```
const Message * google::protobuf::internal::MapFieldBase::GetPrototype() const
```

AST · строки 361–363

```
362 Возвращает reinterpret_cast<const Message*>(prototype_as_void_)
```

<a id="sym-1890419"></a>

## google::protobuf::internal::MapFieldBase::ClearMapNoSync

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 364 · prototype

```
void google::protobuf::internal::MapFieldBase::ClearMapNoSync()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890420"></a>

## google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 368 · prototype

```
const RepeatedPtrFieldBase & google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMap(bool for_mutation) const
```

Комментарий исходника

```
Synchronizes the content in Map to RepeatedPtrField if there is any change
to Map after last synchronization.
```

<a id="sym-1890421"></a>

## google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMapNoLock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 369 · prototype

```
void google::protobuf::internal::MapFieldBase::SyncRepeatedFieldWithMapNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890422"></a>

## google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 373 · prototype

```
void google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedField() const
```

Комментарий исходника

```
Synchronizes the content in RepeatedPtrField to Map if there is any change
to RepeatedPtrField after last synchronization.
```

<a id="sym-1890423"></a>

## google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedFieldNoLock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 374 · prototype

```
void google::protobuf::internal::MapFieldBase::SyncMapWithRepeatedFieldNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890424"></a>

## google::protobuf::internal::MapFieldBase::SwapPayload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 376 · prototype

```
void google::protobuf::internal::MapFieldBase::SwapPayload(MapFieldBase & lhs,MapFieldBase & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890425"></a>

## google::protobuf::internal::MapFieldBase::SetMapDirty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 379 · function

```
void google::protobuf::internal::MapFieldBase::SetMapDirty()
```

AST · строки 379–387

```
380 Вызывает MutableAccess()
383 Если (auto* p = maybe_payload())
385   Вызывает p->state.store(STATE_MODIFIED_MAP, std::memory_order_relaxed)
```

<a id="sym-1890426"></a>

## google::protobuf::internal::MapFieldBase::SetRepeatedDirty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 390 · prototype

```
void google::protobuf::internal::MapFieldBase::SetRepeatedDirty()
```

Комментарий исходника

```
Tells MapFieldBase that there is new change to RepeatedPtrField.
```

<a id="sym-1890427"></a>

## google::protobuf::internal::MapFieldBase::MutableRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 393 · prototype

```
void * google::protobuf::internal::MapFieldBase::MutableRepeatedPtrField() const
```

Комментарий исходника

```
Provides derived class the access to repeated field.
```

<a id="sym-1890428"></a>

## google::protobuf::internal::MapFieldBase::InsertOrLookupMapValueNoSync

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 395 · prototype

```
bool google::protobuf::internal::MapFieldBase::InsertOrLookupMapValueNoSync(const MapKey & map_key,MapValueRef * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890429"></a>

## google::protobuf::internal::MapFieldBase::ConstAccess

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 404 · function

```
void google::protobuf::internal::MapFieldBase::ConstAccess() const
```

AST · строки 404–407

```
405 Объявляет — auto* p = prototype_as_void_;
406 Операция — asm volatile("" : "+r"(p))
```

<a id="sym-1890430"></a>

## google::protobuf::internal::MapFieldBase::MutableAccess

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 408 · function

```
void google::protobuf::internal::MapFieldBase::MutableAccess()
```

AST · строки 408–412

```
409 Объявляет — auto* p = prototype_as_void_;
410 Операция — asm volatile("" : "+r"(p))
411 Записывает в prototype_as_void_ значение p
```

<a id="sym-1890431"></a>

## google::protobuf::internal::MapFieldBase::ConstAccess

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 414 · function

```
void google::protobuf::internal::MapFieldBase::ConstAccess() const
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-1890432"></a>

## google::protobuf::internal::MapFieldBase::MutableAccess

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 415 · function

```
void google::protobuf::internal::MapFieldBase::MutableAccess()
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1890433"></a>

## google::protobuf::internal::MapFieldBase::ReflectionPayload::ReflectionPayload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 426 · function

```
google::protobuf::internal::MapFieldBase::ReflectionPayload::ReflectionPayload(Arena * arena)
```

AST · строки 426–426

```
426 Инициализирует — : repeated_field(arena)
426 Пустое тело функции.
```

<a id="sym-1890434"></a>

## google::protobuf::internal::MapFieldBase::arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 434 · function

```
Arena * google::protobuf::internal::MapFieldBase::arena() const
```

AST · строки 434–438

```
435 Объявляет — auto p = payload_.load(std::memory_order_acquire);
436 Если (IsPayload(p))
436   Возвращает ToPayload(p)->repeated_field.GetArena()
437 Возвращает ToArena(p)
```

<a id="sym-1890435"></a>

## google::protobuf::internal::MapFieldBase::maybe_payload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 441 · function

```
ReflectionPayload * google::protobuf::internal::MapFieldBase::maybe_payload() const
```

AST · строки 441–444

```
442 Объявляет — auto p = payload_.load(std::memory_order_acquire);
443 Возвращает IsPayload(p) ? ToPayload(p) : nullptr
```

<a id="sym-1890436"></a>

## google::protobuf::internal::MapFieldBase::payload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 446 · function

```
ReflectionPayload & google::protobuf::internal::MapFieldBase::payload() const
```

Границы Ctags · строки 446–449

```
447 Объявляет — auto* p = maybe_payload();
448 Возвращает p != nullptr ? *p : PayloadSlow()
```

<a id="sym-1890437"></a>

## google::protobuf::internal::MapFieldBase::PayloadSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 450 · prototype

```
ReflectionPayload & google::protobuf::internal::MapFieldBase::PayloadSlow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890438"></a>

## google::protobuf::internal::MapFieldBase::state

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 452 · function

```
State google::protobuf::internal::MapFieldBase::state() const
```

AST · строки 452–457

```
453 Объявляет — auto* p = maybe_payload();
454 Возвращает p != nullptr ? p->state.load(std::memory_order_acquire) // The default : STATE_MODIFIED_MAP
```

<a id="sym-1890439"></a>

## google::protobuf::internal::MapFieldBase::InitializeKeyValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 467 · function

```
void google::protobuf::internal::MapFieldBase::InitializeKeyValue(T * v,const U &...init)
```

AST · строки 467–474

```
468 Операция — ::new (static_cast<void*>(v)) T(init...)
469 Если (std::is_same_v<std::string, T>)
470   Если (arena() != nullptr)
471     Вызывает arena()->OwnDestructor(v)
```

<a id="sym-1890440"></a>

## google::protobuf::internal::MapFieldBase::InitializeKeyValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 476 · function

```
void google::protobuf::internal::MapFieldBase::InitializeKeyValue(MessageLite * msg)
```

AST · строки 476–479

```
477 Вызывает GetClassData(GetMapEntryValuePrototype(*GetPrototype())) ->PlacementNew(msg, arena())
```

<a id="sym-1890441"></a>

## google::protobuf::internal::MapFieldBase::CopyIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 489 · prototype

```
void google::protobuf::internal::MapFieldBase::CopyIterator(MapIterator * this_iter,const MapIterator & that_iter) const
```

Комментарий исходника

```
Copy the map<...>::iterator from other_iterator to
this_iterator.
```

<a id="sym-1890442"></a>

## google::protobuf::internal::MapFieldBase::IncreaseIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 493 · prototype

```
void google::protobuf::internal::MapFieldBase::IncreaseIterator(MapIterator * map_iter) const
```

Комментарий исходника

```
IncreaseIterator() is called by operator++() of MapIterator only.
It implements the ++ operator of MapIterator.
```

<a id="sym-1890443"></a>

## google::protobuf::internal::MapFieldBase::LookupMapValueNoSync

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 495 · prototype

```
bool google::protobuf::internal::MapFieldBase::LookupMapValueNoSync(const MapKey & map_key,MapValueConstRef * val) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 325](symbols-1891.md#sym-1890400)

<a id="sym-1890444"></a>

## google::protobuf::internal::MapFieldBase::ToPayload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 496 · function

```
ReflectionPayload * google::protobuf::internal::MapFieldBase::ToPayload(TaggedPtr p)
```

AST · строки 496–502

```
497 Вызывает ABSL_DCHECK(IsPayload(p))
498 Объявляет — auto* res = reinterpret_cast<ReflectionPayload*>(static_cast<uintptr_t>(p) - kHasPayloadBit);
500 Вызывает PROTOBUF_ASSUME(res != nullptr)
501 Возвращает res
```

<a id="sym-1890445"></a>

## google::protobuf::internal::MapFieldBase::ToArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 503 · function

```
Arena * google::protobuf::internal::MapFieldBase::ToArena(TaggedPtr p)
```

AST · строки 503–506

```
504 Вызывает ABSL_DCHECK(!IsPayload(p))
505 Возвращает reinterpret_cast<Arena*>(p)
```

<a id="sym-1890446"></a>

## google::protobuf::internal::MapFieldBase::ToTaggedPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 507 · function

```
TaggedPtr google::protobuf::internal::MapFieldBase::ToTaggedPtr(ReflectionPayload * p)
```

AST · строки 507–510

```
508 Возвращает static_cast<TaggedPtr>(reinterpret_cast<uintptr_t>(p) + kHasPayloadBit)
```

<a id="sym-1890447"></a>

## google::protobuf::internal::MapFieldBase::ToTaggedPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 511 · function

```
TaggedPtr google::protobuf::internal::MapFieldBase::ToTaggedPtr(Arena * p)
```

AST · строки 511–513

```
512 Возвращает static_cast<TaggedPtr>(reinterpret_cast<uintptr_t>(p))
```

<a id="sym-1890448"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 521 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(const void * prototype_as_void)
```

AST · строки 521–527

```
522 Инициализирует — : MapFieldBase(prototype_as_void), map_()
525 Операция — static_assert(MapFieldBaseForParse::MapOffset() == PROTOBUF_FIELD_OFFSET(TypeDefinedMapFieldBase, map_));
```

<a id="sym-1890449"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 528 · prototype

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(const TypeDefinedMapFieldBase &)
```

Явное объявление · строки 528–528

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890450"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 529 · prototype

```
TypeDefinedMapFieldBase & google::protobuf::internal::TypeDefinedMapFieldBase::operator =(const TypeDefinedMapFieldBase &)
```

Явное объявление · строки 529–529

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890451"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 531 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(const Message * prototype,Arena * arena)
```

AST · строки 531–532

```
532 Инициализирует — : MapFieldBase(prototype, arena), map_(arena)
532 Пустое тело функции.
```

<a id="sym-1890452"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 534 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::TypeDefinedMapFieldBase(const Message * prototype,Arena * arena,const TypeDefinedMapFieldBase & from)
```

AST · строки 534–536

```
536 Инициализирует — : MapFieldBase(prototype, arena), map_(arena, from.GetMap())
536 Пустое тело функции.
```

<a id="sym-1890453"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::~TypeDefinedMapFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 539 · function

```
google::protobuf::internal::TypeDefinedMapFieldBase::~TypeDefinedMapFieldBase()
```

AST · строки 539–539

```
539 Вызывает map_.~Map()
```

<a id="sym-1890454"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::GetMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 542 · function

```
const Map<Key,T> & google::protobuf::internal::TypeDefinedMapFieldBase::GetMap() const
```

Границы Ctags · строки 542–545

```
543 Вызывает SyncMapWithRepeatedField()
544 Возвращает map_
```

<a id="sym-1890455"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MutableMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 547 · function

```
Map<Key,T> * google::protobuf::internal::TypeDefinedMapFieldBase::MutableMap()
```

AST · строки 547–551

```
548 Вызывает SyncMapWithRepeatedField()
549 Вызывает SetMapDirty()
550 Возвращает &map_
```

<a id="sym-1890456"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 556 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::MergeFrom(const TypeDefinedMapFieldBase & other)
```

AST · строки 556–558

```
557 Вызывает internal::MapMergeFrom(*MutableMap(), other.GetMap())
```

<a id="sym-1890457"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::InternalGetArenaOffsetAlt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 560 · function

```
size_t google::protobuf::internal::TypeDefinedMapFieldBase::InternalGetArenaOffsetAlt(internal::InternalVisibility access)
```

AST · строки 560–564

```
562 Возвращает PROTOBUF_FIELD_OFFSET(TypeDefinedMapFieldBase, map_) + decltype(map_)::InternalGetArenaOffset(access)
```

<a id="sym-1890458"></a>

## google::protobuf::internal::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 595 · function

```
google::protobuf::internal::MapField::MapField()
```

AST · строки 595–597

```
596 Инициализирует — : MapField::TypeDefinedMapFieldBase( Derived::internal_default_instance())
597 Пустое тело функции.
```

<a id="sym-1890459"></a>

## google::protobuf::internal::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 598 · prototype

```
google::protobuf::internal::MapField::MapField(const MapField &)
```

Явное объявление · строки 598–598

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890460"></a>

## google::protobuf::internal::MapField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 599 · prototype

```
MapField & google::protobuf::internal::MapField::operator =(const MapField &)
```

Явное объявление · строки 599–599

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890461"></a>

## google::protobuf::internal::MapField::~MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 600 · prototype

```
google::protobuf::internal::MapField::~MapField()
```

Явное объявление · строки 600–600

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890462"></a>

## google::protobuf::internal::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 602 · function

```
google::protobuf::internal::MapField::MapField(Arena * arena)
```

AST · строки 602–605

```
603 Инициализирует — : TypeDefinedMapFieldBase<Key, T>( static_cast<const Message*>(Derived::internal_default_instance()), arena)
605 Пустое тело функции.
```

<a id="sym-1890463"></a>

## google::protobuf::internal::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 606 · function

```
google::protobuf::internal::MapField::MapField(ArenaInitialized,Arena * arena)
```

AST · строки 606–606

```
606 Инициализирует — : MapField(arena)
606 Пустое тело функции.
```

<a id="sym-1890464"></a>

## google::protobuf::internal::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 607 · function

```
google::protobuf::internal::MapField::MapField(InternalVisibility,Arena * arena)
```

AST · строки 607–607

```
607 Инициализирует — : MapField(arena)
607 Пустое тело функции.
```

<a id="sym-1890465"></a>

## google::protobuf::internal::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 608 · function

```
google::protobuf::internal::MapField::MapField(InternalVisibility,Arena * arena,const MapField & from)
```

AST · строки 608–611

```
609 Инициализирует — : TypeDefinedMapFieldBase<Key, T>( static_cast<const Message*>(Derived::internal_default_instance()), arena, from)
611 Пустое тело функции.
```

<a id="sym-1890466"></a>

## google::protobuf::internal::AllAreInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 623 · function

```
bool google::protobuf::internal::AllAreInitialized(const TypeDefinedMapFieldBase<Key,T> & field)
```

AST · строки 623–628

```
624 Перебор — for (const auto& p : field.GetMap())
625   Если (!p.second.IsInitialized())
625     Возвращает false
627 Возвращает true
```

<a id="sym-1890467"></a>

## google::protobuf::MapValueConstRef::MapValueConstRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 636 · function

```
google::protobuf::MapValueConstRef::MapValueConstRef()
```

AST · строки 636–636

```
636 Инициализирует — : data_(nullptr), type_()
636 Пустое тело функции.
```

<a id="sym-1890468"></a>

## google::protobuf::MapValueConstRef::GetInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 638 · function

```
int64_t google::protobuf::MapValueConstRef::GetInt64Value() const
```

AST · строки 638–642

```
639 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT64, "MapValueConstRef::GetInt64Value")
641 Возвращает *reinterpret_cast<int64_t*>(data_)
```

<a id="sym-1890469"></a>

## google::protobuf::MapValueConstRef::GetUInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 643 · function

```
uint64_t google::protobuf::MapValueConstRef::GetUInt64Value() const
```

AST · строки 643–647

```
644 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT64, "MapValueConstRef::GetUInt64Value")
646 Возвращает *reinterpret_cast<uint64_t*>(data_)
```

<a id="sym-1890470"></a>

## google::protobuf::MapValueConstRef::GetInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 648 · function

```
int32_t google::protobuf::MapValueConstRef::GetInt32Value() const
```

AST · строки 648–652

```
649 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT32, "MapValueConstRef::GetInt32Value")
651 Возвращает *reinterpret_cast<int32_t*>(data_)
```

<a id="sym-1890471"></a>

## google::protobuf::MapValueConstRef::GetUInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 653 · function

```
uint32_t google::protobuf::MapValueConstRef::GetUInt32Value() const
```

AST · строки 653–657

```
654 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT32, "MapValueConstRef::GetUInt32Value")
656 Возвращает *reinterpret_cast<uint32_t*>(data_)
```

<a id="sym-1890472"></a>

## google::protobuf::MapValueConstRef::GetBoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 658 · function

```
bool google::protobuf::MapValueConstRef::GetBoolValue() const
```

AST · строки 658–661

```
659 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_BOOL, "MapValueConstRef::GetBoolValue")
660 Возвращает *reinterpret_cast<bool*>(data_)
```

<a id="sym-1890473"></a>

## google::protobuf::MapValueConstRef::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 662 · function

```
int google::protobuf::MapValueConstRef::GetEnumValue() const
```

AST · строки 662–665

```
663 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_ENUM, "MapValueConstRef::GetEnumValue")
664 Возвращает *reinterpret_cast<int*>(data_)
```

<a id="sym-1890474"></a>

## google::protobuf::MapValueConstRef::GetStringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 666 · function

```
absl::string_view google::protobuf::MapValueConstRef::GetStringValue() const
```

AST · строки 666–670

```
667 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_STRING, "MapValueConstRef::GetStringValue")
669 Возвращает absl::string_view(*reinterpret_cast<std::string*>(data_))
```

<a id="sym-1890475"></a>

## google::protobuf::MapValueConstRef::GetFloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 671 · function

```
float google::protobuf::MapValueConstRef::GetFloatValue() const
```

AST · строки 671–675

```
672 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_FLOAT, "MapValueConstRef::GetFloatValue")
674 Возвращает *reinterpret_cast<float*>(data_)
```

<a id="sym-1890476"></a>

## google::protobuf::MapValueConstRef::GetDoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 676 · function

```
double google::protobuf::MapValueConstRef::GetDoubleValue() const
```

AST · строки 676–680

```
677 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_DOUBLE, "MapValueConstRef::GetDoubleValue")
679 Возвращает *reinterpret_cast<double*>(data_)
```

<a id="sym-1890477"></a>

## google::protobuf::MapValueConstRef::GetMessageValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 682 · function

```
const Message & google::protobuf::MapValueConstRef::GetMessageValue() const
```

Границы Ctags · строки 682–686

```
683 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_MESSAGE, "MapValueConstRef::GetMessageValue")
685 Возвращает *reinterpret_cast<Message*>(data_)
```

<a id="sym-1890478"></a>

## google::protobuf::MapValueConstRef::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 688 · function

```
FieldDescriptor::CppType google::protobuf::MapValueConstRef::type() const
```

AST · строки 688–695

```
689 Если (type_ == FieldDescriptor::CppType() || data_ == nullptr)
690   Операция — ABSL_LOG(FATAL) << "Protocol Buffer map usage error:\n" << "MapValueConstRef::type MapValueConstRef is not initialized."
694 Возвращает type_
```

<a id="sym-1890479"></a>

## google::protobuf::MapValueConstRef::SetValueOrCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 716 · function

```
void google::protobuf::MapValueConstRef::SetValueOrCopy(const void * val)
```

Передаёт управление SetValue с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 716–716

```
716 Вызывает SetValue(val)
```

<a id="sym-1890480"></a>

## google::protobuf::MapValueConstRef::SetValueOrCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 717 · function

```
void google::protobuf::MapValueConstRef::SetValueOrCopy(const MapValueConstRef * val)
```

Передаёт управление CopyFrom с аргументами *val. Сам вызов записан как отдельная инструкция.

AST · строки 717–717

```
717 Вызывает CopyFrom(*val)
```

<a id="sym-1890481"></a>

## google::protobuf::MapValueConstRef::SetType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 719 · function

```
void google::protobuf::MapValueConstRef::SetType(FieldDescriptor::CppType type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 719–719

```
719 Записывает в type_ значение type
```

<a id="sym-1890482"></a>

## google::protobuf::MapValueConstRef::SetValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 720 · function

```
void google::protobuf::MapValueConstRef::SetValue(const void * val)
```

AST · строки 720–720

```
720 Записывает в data_ значение const_cast<void*>(val)
```

<a id="sym-1890483"></a>

## google::protobuf::MapValueConstRef::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 721 · function

```
void google::protobuf::MapValueConstRef::CopyFrom(const MapValueConstRef & other)
```

AST · строки 721–724

```
722 Записывает в type_ значение other.type_
723 Записывает в data_ значение other.data_
```

<a id="sym-1890484"></a>

## google::protobuf::MapValueRef::MapValueRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 731 · prototype

```
google::protobuf::MapValueRef::MapValueRef()
```

Явное объявление · строки 731–731

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890485"></a>

## google::protobuf::MapValueRef::SetInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 733 · function

```
void google::protobuf::MapValueRef::SetInt64Value(int64_t value)
```

AST · строки 733–736

```
734 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT64, "MapValueRef::SetInt64Value")
735 Записывает в *reinterpret_cast<int64_t*>(data_) значение value
```

<a id="sym-1890486"></a>

## google::protobuf::MapValueRef::SetUInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 737 · function

```
void google::protobuf::MapValueRef::SetUInt64Value(uint64_t value)
```

AST · строки 737–740

```
738 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT64, "MapValueRef::SetUInt64Value")
739 Записывает в *reinterpret_cast<uint64_t*>(data_) значение value
```

<a id="sym-1890487"></a>

## google::protobuf::MapValueRef::SetInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 741 · function

```
void google::protobuf::MapValueRef::SetInt32Value(int32_t value)
```

AST · строки 741–744

```
742 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT32, "MapValueRef::SetInt32Value")
743 Записывает в *reinterpret_cast<int32_t*>(data_) значение value
```

<a id="sym-1890488"></a>

## google::protobuf::MapValueRef::SetUInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 745 · function

```
void google::protobuf::MapValueRef::SetUInt32Value(uint32_t value)
```

AST · строки 745–748

```
746 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT32, "MapValueRef::SetUInt32Value")
747 Записывает в *reinterpret_cast<uint32_t*>(data_) значение value
```

<a id="sym-1890489"></a>

## google::protobuf::MapValueRef::SetBoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 749 · function

```
void google::protobuf::MapValueRef::SetBoolValue(bool value)
```

AST · строки 749–752

```
750 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_BOOL, "MapValueRef::SetBoolValue")
751 Записывает в *reinterpret_cast<bool*>(data_) значение value
```

<a id="sym-1890490"></a>

## google::protobuf::MapValueRef::SetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 754 · function

```
void google::protobuf::MapValueRef::SetEnumValue(int value)
```

AST · строки 754–757

```
755 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_ENUM, "MapValueRef::SetEnumValue")
756 Записывает в *reinterpret_cast<int*>(data_) значение value
```

<a id="sym-1890491"></a>

## google::protobuf::MapValueRef::SetStringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 758 · function

```
void google::protobuf::MapValueRef::SetStringValue(absl::string_view value)
```

AST · строки 758–761

```
759 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_STRING, "MapValueRef::SetStringValue")
760 Вызывает reinterpret_cast<std::string*>(data_)->assign(value.data(), value.size())
```

<a id="sym-1890492"></a>

## google::protobuf::MapValueRef::SetFloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 762 · function

```
void google::protobuf::MapValueRef::SetFloatValue(float value)
```

AST · строки 762–765

```
763 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_FLOAT, "MapValueRef::SetFloatValue")
764 Записывает в *reinterpret_cast<float*>(data_) значение value
```

<a id="sym-1890493"></a>

## google::protobuf::MapValueRef::SetDoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 766 · function

```
void google::protobuf::MapValueRef::SetDoubleValue(double value)
```

AST · строки 766–769

```
767 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_DOUBLE, "MapValueRef::SetDoubleValue")
768 Записывает в *reinterpret_cast<double*>(data_) значение value
```

<a id="sym-1890494"></a>

## google::protobuf::MapValueRef::MutableMessageValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 771 · function

```
Message * google::protobuf::MapValueRef::MutableMessageValue()
```

AST · строки 771–775

```
772 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_MESSAGE, "MapValueRef::MutableMessageValue")
774 Возвращает reinterpret_cast<Message*>(data_)
```

<a id="sym-1890495"></a>

## google::protobuf::MapIterator::MapIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 782 · function

```
google::protobuf::MapIterator::MapIterator(Message * message,const FieldDescriptor * field)
```

AST · строки 782–787

```
783 Объявляет — const Reflection* reflection = message->GetReflection();
784 Записывает в map_ значение reflection->MutableMapData(message, field)
785 Вызывает key_.SetType(field->message_type()->map_key()->cpp_type())
786 Вызывает value_.SetType(field->message_type()->map_value()->cpp_type())
```

<a id="sym-1890496"></a>

## google::protobuf::MapIterator::MapIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 788 · function

```
google::protobuf::MapIterator::MapIterator(const MapIterator & other)
```

AST · строки 788–788

```
788 Записывает в *this значение other
```

<a id="sym-1890497"></a>

## google::protobuf::MapIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 789 · function

```
MapIterator & google::protobuf::MapIterator::operator =(const MapIterator & other)
```

Границы Ctags · строки 789–793

```
790 Записывает в map_ значение other.map_
791 Вызывает map_->CopyIterator(this, other)
792 Возвращает *this
```

<a id="sym-1890498"></a>

## google::protobuf::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 794 · function

```
bool google::protobuf::operator ==(const MapIterator & a,const MapIterator & b)
```

Возвращает результат a.map_->EqualIterator с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–796

```
795 Возвращает a.map_->EqualIterator(a, b)
```

<a id="sym-1890499"></a>

## google::protobuf::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 797 · function

```
bool google::protobuf::operator !=(const MapIterator & a,const MapIterator & b)
```

AST · строки 797–799

```
798 Возвращает !a.map_->EqualIterator(a, b)
```

<a id="sym-1890500"></a>

## google::protobuf::MapIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 800 · function

```
MapIterator & google::protobuf::MapIterator::operator ++()
```

Границы Ctags · строки 800–803

```
801 Вызывает map_->IncreaseIterator(this)
802 Возвращает *this
```

<a id="sym-1890501"></a>

## google::protobuf::MapIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 804 · function

```
MapIterator google::protobuf::MapIterator::operator ++(int)
```

AST · строки 804–810

```
808 Вызывает map_->IncreaseIterator(this)
809 Возвращает *this
```

<a id="sym-1890502"></a>

## google::protobuf::MapIterator::GetKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 811 · function

```
const MapKey & google::protobuf::MapIterator::GetKey()
```

Границы Ctags · строки 811–811

```
811 Возвращает key_
```

<a id="sym-1890503"></a>

## google::protobuf::MapIterator::GetValueRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 812 · function

```
const MapValueRef & google::protobuf::MapIterator::GetValueRef()
```

Границы Ctags · строки 812–812

```
812 Возвращает value_
```

<a id="sym-1890504"></a>

## google::protobuf::MapIterator::MutableValueRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 813 · function

```
MapValueRef * google::protobuf::MapIterator::MutableValueRef()
```

AST · строки 813–816

```
814 Вызывает map_->SetMapDirty()
815 Возвращает &value_
```

<a id="sym-1890505"></a>

## google::protobuf::MapIterator::MapIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field.h, строка 829 · function

```
google::protobuf::MapIterator::MapIterator(internal::MapFieldBase * map,const Descriptor * descriptor)
```

AST · строки 829–833

```
830 Записывает в map_ значение map
831 Вызывает key_.SetType(descriptor->map_key()->cpp_type())
832 Вызывает value_.SetType(descriptor->map_value()->cpp_type())
```

<a id="sym-1890506"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 41 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite()
```

AST · строки 41–41

```
41 Инициализирует — : map_()
41 Пустое тело функции.
```

<a id="sym-1890507"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 42 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite(Arena * arena)
```

AST · строки 42–42

```
42 Инициализирует — : map_(arena)
42 Пустое тело функции.
```

<a id="sym-1890508"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 43 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite(ArenaInitialized,Arena * arena)
```

AST · строки 43–43

```
43 Инициализирует — : MapFieldLite(arena)
43 Пустое тело функции.
```

<a id="sym-1890509"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 45 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite(InternalVisibility,Arena * arena)
```

AST · строки 45–45

```
45 Инициализирует — : map_(arena)
45 Пустое тело функции.
```

<a id="sym-1890510"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 46 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite(InternalVisibility,Arena * arena,const MapFieldLite & from)
```

AST · строки 46–49

```
47 Инициализирует — : map_(arena)
48 Вызывает MergeFrom(from)
```

<a id="sym-1890511"></a>

## google::protobuf::internal::MapFieldLite::~MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 52 · function

```
google::protobuf::internal::MapFieldLite::~MapFieldLite()
```

AST · строки 52–52

```
52 Вызывает map_.~Map()
```

<a id="sym-1890512"></a>

## google::protobuf::internal::MapFieldLite::~MapFieldLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 54 · function

```
google::protobuf::internal::MapFieldLite::~MapFieldLite()
```

AST · строки 54–63

```
55 Вызывает ABSL_DCHECK_EQ(map_.arena(), nullptr)
61 Объявляет — decltype(map_) swapped_map(map_.arena());
62 Вызывает map_.InternalSwap(&swapped_map)
```

<a id="sym-1890513"></a>

## google::protobuf::internal::MapFieldLite::GetMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 66 · function

```
const Map<Key,T> & google::protobuf::internal::MapFieldLite::GetMap() const
```

Границы Ctags · строки 66–66

```
66 Возвращает map_
```

<a id="sym-1890514"></a>

## google::protobuf::internal::MapFieldLite::MutableMap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 67 · function

```
Map<Key,T> * google::protobuf::internal::MapFieldLite::MutableMap()
```

Применяет унарный оператор & к map_ и возвращает результат.

AST · строки 67–67

```
67 Возвращает &map_
```

<a id="sym-1890515"></a>

## google::protobuf::internal::MapFieldLite::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 70 · function

```
int google::protobuf::internal::MapFieldLite::size() const
```

AST · строки 70–70

```
70 Возвращает static_cast<int>(map_.size())
```

<a id="sym-1890516"></a>

## google::protobuf::internal::MapFieldLite::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 71 · function

```
void google::protobuf::internal::MapFieldLite::Clear()
```

Возвращает результат map_.clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает map_.clear()
```

<a id="sym-1890517"></a>

## google::protobuf::internal::MapFieldLite::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 72 · function

```
void google::protobuf::internal::MapFieldLite::MergeFrom(const MapFieldLite & other)
```

Передаёт управление internal::MapMergeFrom с аргументами map_, other.map_. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает internal::MapMergeFrom(map_, other.map_)
```

<a id="sym-1890518"></a>

## google::protobuf::internal::MapFieldLite::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 75 · function

```
void google::protobuf::internal::MapFieldLite::Swap(MapFieldLite * other)
```

Передаёт управление map_.swap с аргументами other->map_. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает map_.swap(other->map_)
```

<a id="sym-1890519"></a>

## google::protobuf::internal::MapFieldLite::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 76 · function

```
void google::protobuf::internal::MapFieldLite::InternalSwap(MapFieldLite * other)
```

Передаёт управление map_.InternalSwap с аргументами &other->map_. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает map_.InternalSwap(&other->map_)
```

<a id="sym-1890520"></a>

## google::protobuf::internal::MapFieldLite::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 78 · function

```
size_t google::protobuf::internal::MapFieldLite::InternalGetArenaOffset(internal::InternalVisibility access)
```

AST · строки 78–82

```
80 Возвращает PROTOBUF_FIELD_OFFSET(MapFieldLite, map_) + decltype(map_)::InternalGetArenaOffset(access)
```

<a id="sym-1890521"></a>

## google::protobuf::internal::AllAreInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_field_lite.h, строка 101 · function

```
bool google::protobuf::internal::AllAreInitialized(const MapFieldLite<Key,T> & field)
```

AST · строки 101–108

```
102 Объявляет — const auto& t = field.GetMap();
103 Цикл — for (typename Map<Key, T>::const_iterator it = t.begin(); it != t.end(); ++it)
105   Если (!it->second.IsInitialized())
105     Возвращает false
107 Возвращает true
```

<a id="sym-1890522"></a>

## google::protobuf::internal::MapTypeHandler::ByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 85 · prototype

```
size_t google::protobuf::internal::MapTypeHandler::ByteSize(const MapEntryAccessorType & value)
```

Комментарий исходника

```
Functions used in parsing and serialization. ===================
```

<a id="sym-1890523"></a>

## google::protobuf::internal::MapTypeHandler::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 86 · prototype

```
int google::protobuf::internal::MapTypeHandler::GetCachedSize(const MapEntryAccessorType & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890524"></a>

## google::protobuf::internal::MapTypeHandler::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 88 · prototype

```
uint8_t * google::protobuf::internal::MapTypeHandler::Write(int field,const MapEntryAccessorType & value,uint8_t * ptr,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890525"></a>

## google::protobuf::internal::MapTypeHandler::DeleteNoArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 92 · prototype

```
void google::protobuf::internal::MapTypeHandler::DeleteNoArena(const Type * x)
```

Комментарий исходника

```
Functions to manipulate data on memory. ========================
```

<a id="sym-1890526"></a>

## google::protobuf::internal::MapTypeHandler::Constinit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 93 · prototype

```
TypeOnMemory google::protobuf::internal::MapTypeHandler::Constinit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890527"></a>

## google::protobuf::internal::MAP_HANDLER

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 118 · function

```
STRING google::protobuf::internal::MAP_HANDLER(BYTES)
```

Возвращает результат WireFormatLite::MessageSizeNoVirtual с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–139

```
138 Возвращает WireFormatLite::MessageSizeNoVirtual(value)
```

<a id="sym-1890528"></a>

## google::protobuf::internal::GOOGLE_PROTOBUF_BYTE_SIZE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 148 · function

```
google::protobuf::internal::GOOGLE_PROTOBUF_BYTE_SIZE(STRING,String)
```

Границы Ctags · строки 148–182

```
180 Возвращает static_cast<int>(WireFormatLite::LengthDelimitedSize( static_cast<size_t>(value.GetCachedSize())))
```

<a id="sym-1890529"></a>

## google::protobuf::internal::GET_CACHED_SIZE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 192 · function

```
google::protobuf::internal::GET_CACHED_SIZE(STRING,String)
```

Границы Ctags · строки 192–229

```
226 Записывает в ptr значение stream->EnsureSpace(ptr)
227 Возвращает WireFormatLite::InternalWriteMessage( field, value, value.GetCachedSize(), ptr, stream)
```

<a id="sym-1890530"></a>

## google::protobuf::internal::WRITE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 241 · function

```
google::protobuf::internal::WRITE_METHOD(STRING,String)
```

Границы Ctags · строки 241–278

```
277 Операция — delete ptr
```

<a id="sym-1890531"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Constinit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 281 · function

```
TypeOnMemory google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Constinit()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 281–284

```
283 Возвращает nullptr
```

<a id="sym-1890532"></a>

## google::protobuf::internal::MapEntryFuncs::InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 345 · function

```
uint8_t * google::protobuf::internal::MapEntryFuncs::InternalSerialize(int field_number,const Key & key,const Value & value,uint8_t * ptr,io::EpsCopyOutputStream * stream)
```

AST · строки 345–356

```
348 Записывает в ptr значение stream->EnsureSpace(ptr)
349 Записывает в ptr значение WireFormatLite::WriteTagToArray( field_number, WireFormatLite::WIRETYPE_LENGTH_DELIMITED, ptr)
351 Записывает в ptr значение io::CodedOutputStream::WriteVarint32ToArray(GetCachedSize(key, value), ptr)
354 Записывает в ptr значение KeyTypeHandler::Write(kKeyFieldNumber, key, ptr, stream)
355 Возвращает ValueTypeHandler::Write(kValueFieldNumber, value, ptr, stream)
```

<a id="sym-1890533"></a>

## google::protobuf::internal::MapEntryFuncs::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 358 · function

```
size_t google::protobuf::internal::MapEntryFuncs::ByteSizeLong(const Key & key,const Value & value)
```

AST · строки 358–364

```
360 Объявляет — size_t inner_length = 2 + KeyTypeHandler::ByteSize(key) + ValueTypeHandler::ByteSize(value);
362 Возвращает inner_length + io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(inner_length))
```

<a id="sym-1890534"></a>

## google::protobuf::internal::MapEntryFuncs::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/map_type_handler.h, строка 366 · function

```
int google::protobuf::internal::MapEntryFuncs::GetCachedSize(const Key & key,const Value & value)
```

AST · строки 366–370

```
368 Возвращает 2 + KeyTypeHandler::GetCachedSize(key) + ValueTypeHandler::GetCachedSize(value)
```

<a id="sym-1890535"></a>

## google::protobuf::internal::StringifyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 185 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::internal::StringifyMessage(const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890536"></a>

## google::protobuf::ShortFormat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 188 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::ShortFormat(const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890537"></a>

## google::protobuf::Utf8Format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 190 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::Utf8Format(const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890538"></a>

## google::protobuf::internal::GetPointerAtOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 219 · function

```
To * google::protobuf::internal::GetPointerAtOffset(void * message,uint32_t offset)
```

AST · строки 219–221

```
220 Возвращает reinterpret_cast<To*>(reinterpret_cast<char*>(message) + offset)
```

<a id="sym-1890539"></a>

## google::protobuf::internal::GetConstPointerAtOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 224 · function

```
const To * google::protobuf::internal::GetConstPointerAtOffset(const void * message,uint32_t offset)
```

AST · строки 224–227

```
225 Возвращает reinterpret_cast<const To*>(reinterpret_cast<const char*>(message) + offset)
```

<a id="sym-1890540"></a>

## google::protobuf::internal::GetConstRefAtOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 230 · function

```
const To & google::protobuf::internal::GetConstRefAtOffset(const Message & message,uint32_t offset)
```

Границы Ctags · строки 230–232

```
231 Возвращает *GetConstPointerAtOffset<To>(&message, offset)
```

<a id="sym-1890541"></a>

## google::protobuf::internal::CreateUnknownEnumValues

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 234 · prototype

```
bool google::protobuf::internal::CreateUnknownEnumValues(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890542"></a>

## google::protobuf::internal::IsDescendant

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 237 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::IsDescendant(Message & root,const Message & message)
```

Комментарий исходника

```
Returns true if "message" is a descendant of "root".
```

<a id="sym-1890543"></a>

## google::protobuf::internal::MaybePoisonAfterClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 239 · prototype

```
void google::protobuf::internal::MaybePoisonAfterClear(Message * root)
```

[Разбор связанной реализации](symbols-1891.md#sym-1890799)

<a id="sym-1890544"></a>

## google::protobuf::Message::Message

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 257 · prototype

```
google::protobuf::Message::Message(const Message &)
```

Явное объявление · строки 257–257

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890545"></a>

## google::protobuf::Message::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 258 · prototype

```
Message & google::protobuf::Message::operator =(const Message &)
```

Явное объявление · строки 258–258

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890546"></a>

## google::protobuf::Message::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 265 · function

```
Message * google::protobuf::Message::New() const
```

Возвращает результат New с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает New(nullptr)
```

<a id="sym-1890547"></a>

## google::protobuf::Message::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 269 · function

```
Message * google::protobuf::Message::New(Arena * arena) const
```

AST · строки 269–271

```
270 Возвращает static_cast<Message*>(MessageLite::New(arena))
```

<a id="sym-1890548"></a>

## google::protobuf::Message::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 276 · prototype

```
void google::protobuf::Message::CopyFrom(const Message & from)
```

Комментарий исходника

```
Make this message into a copy of the given message.  The given message
must have the same descriptor, but need not necessarily be the same class.
By default this is just implemented as "Clear(); MergeFrom(from);".
```

<a id="sym-1890549"></a>

## google::protobuf::Message::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 283 · prototype

```
void google::protobuf::Message::MergeFrom(const Message & from)
```

Комментарий исходника

```
Merge the fields from the given message into this message.  Singular
fields will be overwritten, if specified in from, except for embedded
messages which will be merged.  Repeated fields will be concatenated.
The given message must be of the same type as this message (i.e. the
exact same class).
```

<a id="sym-1890550"></a>

## google::protobuf::Message::CheckInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 287 · prototype

```
void google::protobuf::Message::CheckInitialized() const
```

Комментарий исходника

```
Verifies that IsInitialized() returns true.  ABSL_CHECK-fails otherwise,
with a nice error message.
```

<a id="sym-1890551"></a>

## google::protobuf::Message::FindInitializationErrors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 293 · prototype

```
void google::protobuf::Message::FindInitializationErrors(std::vector<std::string> * errors) const
```

Комментарий исходника

```
Slowly build a list of all required fields that are not set.
This is much, much slower than IsInitialized() as it is implemented
purely via reflection.  Generally, you should not call this unless you
have already determined that an error exists by calling IsInitialized().
```

<a id="sym-1890552"></a>

## google::protobuf::Message::InitializationErrorString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 297 · prototype

```
std::string google::protobuf::Message::InitializationErrorString() const
```

Комментарий исходника

```
Like FindInitializationErrors, but joins all the strings, delimited by
commas, and returns them.
```

<a id="sym-1890553"></a>

## google::protobuf::Message::DiscardUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 309 · prototype

```
void google::protobuf::Message::DiscardUnknownFields()
```

Комментарий исходника

```
Clears all unknown fields from this message and all embedded messages.
Normally, if unknown tag numbers are encountered when parsing a message,
the tag and value are stored in the message's UnknownFieldSet and
then written back out when the message is serialized.  This allows servers
which simply route messages to other servers to pass through messages
that have new field definitions which they don't yet know about.  However,
this behavior can have security implications.  To avoid it, call this
method after parsing.

See Reflection::GetUnknownFields() for more on unknown fields.
```

<a id="sym-1890554"></a>

## google::protobuf::Message::SpaceUsedLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 322 · prototype

```
size_t google::protobuf::Message::SpaceUsedLong() const
```

Комментарий исходника

```
Computes (an estimate of) the total number of bytes currently used for
storing the message in memory.

SpaceUsed() is noticeably slower than ByteSize(), as it is implemented
using reflection (rather than the generated code implementation for
ByteSize()). Like ByteSize(), its CPU time is linear in the number of
fields defined for the proto.

Note: The precise value of this method should never be depended on, and can
change substantially due to internal details.  In debug builds, this will
include a random fuzz factor to prevent these dependencies.
```

<a id="sym-1890555"></a>

## google::protobuf::Message::SpaceUsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 324 · function

```
int google::protobuf::Message::SpaceUsed() const
```

AST · строки 324–326

```
325 Возвращает internal::ToIntSize(SpaceUsedLong())
```

<a id="sym-1890556"></a>

## google::protobuf::Message::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 335 · prototype

```
std::string google::protobuf::Message::DebugString() const
```

Комментарий исходника

```
Generates a human-readable form of this message for debugging purposes.
Note that the format and content of a debug string is not guaranteed, may
change without notice, and should not be depended on. Code that does
anything except display a string to assist in debugging should use
TextFormat instead.
```

<a id="sym-1890557"></a>

## google::protobuf::Message::ShortDebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 337 · prototype

```
std::string google::protobuf::Message::ShortDebugString() const
```

Комментарий исходника

```
Like DebugString(), but with less whitespace.
```

<a id="sym-1890558"></a>

## google::protobuf::Message::Utf8DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 339 · prototype

```
std::string google::protobuf::Message::Utf8DebugString() const
```

Комментарий исходника

```
Like DebugString(), but do not escape UTF-8 byte sequences.
```

<a id="sym-1890559"></a>

## google::protobuf::Message::PrintDebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 341 · prototype

```
void google::protobuf::Message::PrintDebugString() const
```

Комментарий исходника

```
Convenience function useful in GDB.  Prints DebugString() to stdout.
```

<a id="sym-1890560"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 347 · function

```
void google::protobuf::AbslStringify(Sink & sink,const google::protobuf::Message & message)
```

AST · строки 347–349

```
348 Вызывает sink.Append(internal::StringifyMessage(message))
```

<a id="sym-1890561"></a>

## google::protobuf::Message::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 355 · prototype

```
void google::protobuf::Message::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890562"></a>

## google::protobuf::Message::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 357 · prototype

```
size_t google::protobuf::Message::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890563"></a>

## google::protobuf::Message::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 358 · prototype

```
uint8_t * google::protobuf::Message::_InternalSerialize(uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890564"></a>

## google::protobuf::Message::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 368 · function

```
const Descriptor * google::protobuf::Message::GetDescriptor() const
```

AST · строки 368–368

```
368 Возвращает GetMetadata().descriptor
```

<a id="sym-1890565"></a>

## google::protobuf::Message::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 374 · function

```
const Reflection * google::protobuf::Message::GetReflection() const
```

AST · строки 374–374

```
374 Возвращает GetMetadata().reflection
```

<a id="sym-1890566"></a>

## google::protobuf::Message::Message

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 378 · function

```
google::protobuf::Message::Message()
```

AST · строки 378–378

```
378 Пустое тело функции.
```

<a id="sym-1890567"></a>

## google::protobuf::Message::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 384 · prototype

```
Metadata google::protobuf::Message::GetMetadata() const
```

Комментарий исходника

```
Get a struct containing the metadata for the Message, which is used in turn
to implement GetDescriptor() and GetReflection() above.
```

<a id="sym-1890568"></a>

## google::protobuf::Message::GetMetadataImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 385 · prototype

```
Metadata google::protobuf::Message::GetMetadataImpl(const internal::ClassDataFull & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890569"></a>

## google::protobuf::Message::IsInitializedImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 388 · prototype

```
bool google::protobuf::Message::IsInitializedImpl(const MessageLite &)
```

Комментарий исходника

```
For CODE_SIZE types
```

<a id="sym-1890570"></a>

## google::protobuf::Message::ComputeUnknownFieldsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 390 · prototype

```
size_t google::protobuf::Message::ComputeUnknownFieldsSize(size_t total_size,const internal::CachedSize * cached_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890571"></a>

## google::protobuf::Message::MaybeComputeUnknownFieldsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 392 · prototype

```
size_t google::protobuf::Message::MaybeComputeUnknownFieldsSize(size_t total_size,const internal::CachedSize * cached_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890572"></a>

## google::protobuf::Message::GetTypeNameImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 396 · prototype

```
absl::string_view google::protobuf::Message::GetTypeNameImpl(const internal::ClassData * data)
```

Комментарий исходника

```
Reflection based version for reflection based types.
```

<a id="sym-1890573"></a>

## google::protobuf::Message::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 397 · prototype

```
void google::protobuf::Message::MergeImpl(MessageLite & to,const MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890574"></a>

## google::protobuf::Message::ClearImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 398 · prototype

```
void google::protobuf::Message::ClearImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890575"></a>

## google::protobuf::Message::ByteSizeLongImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 399 · prototype

```
size_t google::protobuf::Message::ByteSizeLongImpl(const MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890576"></a>

## google::protobuf::Message::_InternalSerializeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 400 · prototype

```
uint8_t * google::protobuf::Message::_InternalSerializeImpl(const MessageLite & msg,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890577"></a>

## google::protobuf::Message::GetTcParseTableImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 404 · prototype

```
const internal::TcParseTableBase * google::protobuf::Message::GetTcParseTableImpl(const MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890578"></a>

## google::protobuf::Message::SpaceUsedLongImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 407 · prototype

```
size_t google::protobuf::Message::SpaceUsedLongImpl(const MessageLite & msg_lite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890579"></a>

## google::protobuf::internal::CreateSplitMessageGeneric

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 415 · prototype

```
void * google::protobuf::internal::CreateSplitMessageGeneric(Arena * arena,const void * default_split,size_t size,const void * message,const void * default_message)
```

Комментарий исходника

```
Creates and returns an allocation for a split message.
```

<a id="sym-1890580"></a>

## google::protobuf::Reflection::Reflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 464 · prototype

```
google::protobuf::Reflection::Reflection(const Reflection &)
```

Явное объявление · строки 464–464

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890581"></a>

## google::protobuf::Reflection::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 465 · prototype

```
Reflection & google::protobuf::Reflection::operator =(const Reflection &)
```

Явное объявление · строки 465–465

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890582"></a>

## google::protobuf::Reflection::~Reflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 466 · prototype

```
google::protobuf::Reflection::~Reflection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890583"></a>

## google::protobuf::Reflection::GetUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 471 · prototype

```
const UnknownFieldSet & google::protobuf::Reflection::GetUnknownFields(const Message & message) const
```

Комментарий исходника

```
Get the UnknownFieldSet for the message.  This contains fields which
were seen when the Message was parsed but were not recognized according
to the Message's definition.
```

<a id="sym-1890584"></a>

## google::protobuf::Reflection::MutableUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 475 · prototype

```
UnknownFieldSet * google::protobuf::Reflection::MutableUnknownFields(Message * message) const
```

Комментарий исходника

```
Get a mutable pointer to the UnknownFieldSet for the message.  This
contains fields which were seen when the Message was parsed but were not
recognized according to the Message's definition.
```

<a id="sym-1890585"></a>

## google::protobuf::Reflection::SpaceUsedLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 478 · prototype

```
size_t google::protobuf::Reflection::SpaceUsedLong(const Message & message) const
```

Комментарий исходника

```
Estimate the amount of memory used by the message object.
```

<a id="sym-1890586"></a>

## google::protobuf::Reflection::SpaceUsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 480 · function

```
int google::protobuf::Reflection::SpaceUsed(const Message & message) const
```

AST · строки 480–483

```
482 Возвращает internal::ToIntSize(SpaceUsedLong(message))
```

<a id="sym-1890587"></a>

## google::protobuf::Reflection::IsDefaultInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 486 · function

```
bool google::protobuf::Reflection::IsDefaultInstance(const Message & message) const
```

AST · строки 486–489

```
487 Вызывает ABSL_DCHECK_EQ(message.GetReflection(), this)
488 Возвращает schema_.IsDefaultInstance(message)
```

<a id="sym-1890588"></a>

## google::protobuf::Reflection::HasField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 492 · prototype

```
bool google::protobuf::Reflection::HasField(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Check if the given non-repeated field is set.
```

<a id="sym-1890589"></a>

## google::protobuf::Reflection::FieldSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 495 · prototype

```
int google::protobuf::Reflection::FieldSize(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Get the number of elements of a repeated field.
```

<a id="sym-1890590"></a>

## google::protobuf::Reflection::ClearField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 499 · prototype

```
void google::protobuf::Reflection::ClearField(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Clear the value of a field, so that HasField() returns false or
FieldSize() returns zero.
```

<a id="sym-1890591"></a>

## google::protobuf::Reflection::HasOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 503 · prototype

```
bool google::protobuf::Reflection::HasOneof(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

Комментарий исходника

```
Check if the oneof is set. Returns true if any field in oneof
is set, false otherwise.
```

<a id="sym-1890592"></a>

## google::protobuf::Reflection::ClearOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 506 · prototype

```
void google::protobuf::Reflection::ClearOneof(Message * message,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890593"></a>

## google::protobuf::Reflection::GetOneofFieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 510 · prototype

```
const FieldDescriptor * google::protobuf::Reflection::GetOneofFieldDescriptor(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

Комментарий исходника

```
Returns the field descriptor if the oneof is set. nullptr otherwise.
```

<a id="sym-1890594"></a>

## google::protobuf::Reflection::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 520 · prototype

```
void google::protobuf::Reflection::RemoveLast(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Removes the last element of a repeated field.
We don't provide a way to remove any element other than the last
because it invites inefficient use, such as O(n^2) filtering loops
that should have been O(n).  If you want to remove an element other
than the last, the best way to do it is to re-arrange the elements
(using Swap()) so that the one you want removed is at the end, then
call RemoveLast().
```

<a id="sym-1890595"></a>

## google::protobuf::Reflection::ReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 523 · prototype

```
Message * google::protobuf::Reflection::ReleaseLast(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Removes the last element of a repeated message field, and returns the
pointer to the caller.  Caller takes ownership of the returned pointer.
```

<a id="sym-1890596"></a>

## google::protobuf::Reflection::UnsafeArenaReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 529 · prototype

```
Message * google::protobuf::Reflection::UnsafeArenaReleaseLast(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Similar to ReleaseLast() without internal safety and ownershp checks. This
method should only be used when the objects are on the same arena or paired
with a call to `UnsafeArenaAddAllocatedMessage`.
```

<a id="sym-1890597"></a>

## google::protobuf::Reflection::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 533 · prototype

```
void google::protobuf::Reflection::Swap(Message * message1,Message * message2) const
```

Комментарий исходника

```
Swap the complete contents of two messages.
```

<a id="sym-1890598"></a>

## google::protobuf::Reflection::SwapFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 536 · prototype

```
void google::protobuf::Reflection::SwapFields(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Комментарий исходника

```
Swap fields listed in fields vector of two messages.
```

<a id="sym-1890599"></a>

## google::protobuf::Reflection::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 540 · prototype

```
void google::protobuf::Reflection::SwapElements(Message * message,const FieldDescriptor * field,int index1,int index2) const
```

Комментарий исходника

```
Swap two elements of a repeated field.
```

<a id="sym-1890600"></a>

## google::protobuf::Reflection::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 545 · prototype

```
void google::protobuf::Reflection::UnsafeArenaSwap(Message * lhs,Message * rhs) const
```

Комментарий исходника

```
Swap without internal safety and ownership checks. This method should only
be used when the objects are on the same arena.
```

<a id="sym-1890601"></a>

## google::protobuf::Reflection::UnsafeArenaSwapFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 549 · prototype

```
void google::protobuf::Reflection::UnsafeArenaSwapFields(Message * lhs,Message * rhs,const std::vector<const FieldDescriptor * > & fields) const
```

Комментарий исходника

```
SwapFields without internal safety and ownership checks. This method should
only be used when the objects are on the same arena.
```

<a id="sym-1890602"></a>

## google::protobuf::Reflection::ListFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 561 · prototype

```
void google::protobuf::Reflection::ListFields(const Message & message,std::vector<const FieldDescriptor * > * output) const
```

Комментарий исходника

```
List all fields of the message which are currently set, except for unknown
fields, but including extension known to the parser (i.e. compiled in).
Singular fields will only be listed if HasField(field) would return true
and repeated fields will only be listed if FieldSize(field) would return
non-zero.  Fields (both normal fields and extension fields) will be listed
ordered by field number.
Use Reflection::GetUnknownFields() or message.unknown_fields() to also get
access to fields/extensions unknown to the parser.
```

<a id="sym-1890603"></a>

## google::protobuf::Reflection::GetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 568 · prototype

```
int32_t google::protobuf::Reflection::GetInt32(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890604"></a>

## google::protobuf::Reflection::GetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 569 · prototype

```
int64_t google::protobuf::Reflection::GetInt64(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890605"></a>

## google::protobuf::Reflection::GetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 570 · prototype

```
uint32_t google::protobuf::Reflection::GetUInt32(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890606"></a>

## google::protobuf::Reflection::GetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 572 · prototype

```
uint64_t google::protobuf::Reflection::GetUInt64(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890607"></a>

## google::protobuf::Reflection::GetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 574 · prototype

```
float google::protobuf::Reflection::GetFloat(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890608"></a>

## google::protobuf::Reflection::GetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 575 · prototype

```
double google::protobuf::Reflection::GetDouble(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890609"></a>

## google::protobuf::Reflection::GetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 576 · prototype

```
bool google::protobuf::Reflection::GetBool(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890610"></a>

## google::protobuf::Reflection::GetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 577 · prototype

```
std::string google::protobuf::Reflection::GetString(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890611"></a>

## google::protobuf::Reflection::GetEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 579 · prototype

```
const EnumValueDescriptor * google::protobuf::Reflection::GetEnum(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890612"></a>

## google::protobuf::Reflection::GetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 587 · prototype

```
int google::protobuf::Reflection::GetEnumValue(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
GetEnumValue() returns an enum field's value as an integer rather than
an EnumValueDescriptor*. If the integer value does not correspond to a
known value descriptor, a new value descriptor is created. (Such a value
will only be present when the new unknown-enum-value semantics are enabled
for a message.)
```

<a id="sym-1890613"></a>

## google::protobuf::Reflection::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 590 · prototype

```
const Message & google::protobuf::Reflection::GetMessage(const Message & message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
See MutableMessage() for the meaning of the "factory" parameter.
```

<a id="sym-1890614"></a>

## google::protobuf::Reflection::GetStringReference

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 609 · prototype

```
const std::string & google::protobuf::Reflection::GetStringReference(const Message & message,const FieldDescriptor * field,std::string * scratch) const
```

Комментарий исходника

```
Get a string value without copying, if possible.

GetString() necessarily returns a copy of the string.  This can be
inefficient when the std::string is already stored in a std::string object
in the underlying message.  GetStringReference() will return a reference to
the underlying std::string in this case.  Otherwise, it will copy the
string into *scratch and return that.

Note:  It is perfectly reasonable and useful to write code like:
str = reflection->GetStringReference(message, field, &str);
This line would ensure that only one copy of the string is made
regardless of the field's underlying representation.  When initializing
a newly-constructed string, though, it's just as fast and more
readable to use code like:
std::string str = reflection->GetString(message, field);
```

<a id="sym-1890615"></a>

## google::protobuf::Reflection::GetCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 617 · prototype

```
absl::Cord google::protobuf::Reflection::GetCord(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns a Cord containing the value of the string field.  If the
underlying field is stored as a cord (e.g. it has the [ctype=CORD]
option), this involves no copies (just reference counting).  If the
underlying representation is not a Cord, a copy will have to be made.
```

<a id="sym-1890616"></a>

## google::protobuf::Reflection::ScratchSpace::ScratchSpace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 625 · prototype

```
google::protobuf::Reflection::ScratchSpace::ScratchSpace()
```

Явное объявление · строки 625–625

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890617"></a>

## google::protobuf::Reflection::ScratchSpace::ScratchSpace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 627 · prototype

```
google::protobuf::Reflection::ScratchSpace::ScratchSpace(const ScratchSpace &)
```

Явное объявление · строки 627–627

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890618"></a>

## google::protobuf::Reflection::ScratchSpace::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 628 · prototype

```
ScratchSpace & google::protobuf::Reflection::ScratchSpace::operator =(const ScratchSpace &)
```

Явное объявление · строки 628–628

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890619"></a>

## google::protobuf::Reflection::ScratchSpace::CopyFromCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 633 · function

```
absl::string_view google::protobuf::Reflection::ScratchSpace::CopyFromCord(const absl::Cord & cord)
```

AST · строки 633–642

```
634 Если (absl::optional<absl::string_view> flat = cord.TryFlat())
635   Возвращает *flat
637 Если (!buffer_)
638   Записывает в buffer_ значение absl::make_unique<std::string>()
640 Вызывает absl::CopyCordToString(cord, buffer_.get())
641 Возвращает *buffer_
```

<a id="sym-1890620"></a>

## google::protobuf::Reflection::GetStringView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 650 · prototype

```
absl::string_view google::protobuf::Reflection::GetStringView(const Message & message,const FieldDescriptor * field,ScratchSpace & scratch ABSL_ATTRIBUTE_LIFETIME_BOUND) const
```

Комментарий исходника

```
Returns a view into the contents of a string field. "scratch" is used to
flatten bytes if it is non-contiguous. The lifetime of absl::string_view is
either tied to "message" (contiguous) or "scratch" (otherwise).
```

<a id="sym-1890621"></a>

## google::protobuf::Reflection::SetInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 658 · prototype

```
void google::protobuf::Reflection::SetInt32(Message * message,const FieldDescriptor * field,int32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890622"></a>

## google::protobuf::Reflection::SetInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 660 · prototype

```
void google::protobuf::Reflection::SetInt64(Message * message,const FieldDescriptor * field,int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890623"></a>

## google::protobuf::Reflection::SetUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 662 · prototype

```
void google::protobuf::Reflection::SetUInt32(Message * message,const FieldDescriptor * field,uint32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890624"></a>

## google::protobuf::Reflection::SetUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 664 · prototype

```
void google::protobuf::Reflection::SetUInt64(Message * message,const FieldDescriptor * field,uint64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890625"></a>

## google::protobuf::Reflection::SetFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 666 · prototype

```
void google::protobuf::Reflection::SetFloat(Message * message,const FieldDescriptor * field,float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890626"></a>

## google::protobuf::Reflection::SetDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 668 · prototype

```
void google::protobuf::Reflection::SetDouble(Message * message,const FieldDescriptor * field,double value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890627"></a>

## google::protobuf::Reflection::SetBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 670 · prototype

```
void google::protobuf::Reflection::SetBool(Message * message,const FieldDescriptor * field,bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890628"></a>

## google::protobuf::Reflection::SetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 672 · prototype

```
void google::protobuf::Reflection::SetString(Message * message,const FieldDescriptor * field,std::string value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890629"></a>

## google::protobuf::Reflection::SetString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 677 · prototype

```
void google::protobuf::Reflection::SetString(Message * message,const FieldDescriptor * field,const absl::Cord & value) const
```

Комментарий исходника

```
Set a string field to a Cord value.  If the underlying field is
represented using a Cord already, this involves no copies  (just
reference counting).  Otherwise, a copy must be made.
```

<a id="sym-1890630"></a>

## google::protobuf::Reflection::SetEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 679 · prototype

```
void google::protobuf::Reflection::SetEnum(Message * message,const FieldDescriptor * field,const EnumValueDescriptor * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890631"></a>

## google::protobuf::Reflection::SetEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 688 · prototype

```
void google::protobuf::Reflection::SetEnumValue(Message * message,const FieldDescriptor * field,int value) const
```

Комментарий исходника

```
Set an enum field's value with an integer rather than EnumValueDescriptor.
For proto3 this is just setting the enum field to the value specified, for
proto2 it's more complicated. If value is a known enum value the field is
set as usual. If the value is unknown then it is added to the unknown field
set. Note this matches the behavior of parsing unknown enum values.
If multiple calls with unknown values happen than they are all added to the
unknown field set in order of the calls.
```

<a id="sym-1890632"></a>

## google::protobuf::Reflection::MutableMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 701 · prototype

```
Message * google::protobuf::Reflection::MutableMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
Get a mutable pointer to a field with a message type.  If a MessageFactory
is provided, it will be used to construct instances of the sub-message;
otherwise, the default factory is used.  If the field is an extension that
does not live in the same pool as the containing message's descriptor (e.g.
it lives in an overlay pool), then a MessageFactory must be provided.
If you have no idea what that meant, then you probably don't need to worry
about it (don't provide a MessageFactory).  WARNING:  If the
FieldDescriptor is for a compiled-in extension, then
factory->GetPrototype(field->message_type()) MUST return an instance of
the compiled-in class for this type, NOT DynamicMessage.
```

<a id="sym-1890633"></a>

## google::protobuf::Reflection::SetAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 708 · prototype

```
void google::protobuf::Reflection::SetAllocatedMessage(Message * message,Message * sub_message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Replaces the message specified by 'field' with the already-allocated object
sub_message, passing ownership to the message.  If the field contained a
message, that message is deleted.  If sub_message is nullptr, the field is
cleared.
```

<a id="sym-1890634"></a>

## google::protobuf::Reflection::UnsafeArenaSetAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 714 · prototype

```
void google::protobuf::Reflection::UnsafeArenaSetAllocatedMessage(Message * message,Message * sub_message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Similar to `SetAllocatedMessage`, but omits all internal safety and
ownership checks.  This method should only be used when the objects are on
the same arena or paired with a call to `UnsafeArenaReleaseMessage`.
```

<a id="sym-1890635"></a>

## google::protobuf::Reflection::ReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 724 · prototype

```
Message * google::protobuf::Reflection::ReleaseMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
Releases the message specified by 'field' and returns the pointer,
ReleaseMessage() will return the message the message object if it exists.
Otherwise, it may or may not return nullptr.  In any case, if the return
value is non-null, the caller takes ownership of the pointer.
If the field existed (HasField() is true), then the returned pointer will
be the same as the pointer returned by MutableMessage().
This function has the same effect as ClearField().
```

<a id="sym-1890636"></a>

## google::protobuf::Reflection::UnsafeArenaReleaseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 731 · prototype

```
Message * google::protobuf::Reflection::UnsafeArenaReleaseMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
Similar to `ReleaseMessage`, but omits all internal safety and ownership
checks.  This method should only be used when the objects are on the same
arena or paired with a call to `UnsafeArenaSetAllocatedMessage`.
```

<a id="sym-1890637"></a>

## google::protobuf::Reflection::GetRepeatedInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 739 · prototype

```
int32_t google::protobuf::Reflection::GetRepeatedInt32(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890638"></a>

## google::protobuf::Reflection::GetRepeatedInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 741 · prototype

```
int64_t google::protobuf::Reflection::GetRepeatedInt64(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890639"></a>

## google::protobuf::Reflection::GetRepeatedUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 743 · prototype

```
uint32_t google::protobuf::Reflection::GetRepeatedUInt32(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890640"></a>

## google::protobuf::Reflection::GetRepeatedUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 745 · prototype

```
uint64_t google::protobuf::Reflection::GetRepeatedUInt64(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890641"></a>

## google::protobuf::Reflection::GetRepeatedFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 747 · prototype

```
float google::protobuf::Reflection::GetRepeatedFloat(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890642"></a>

## google::protobuf::Reflection::GetRepeatedDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 749 · prototype

```
double google::protobuf::Reflection::GetRepeatedDouble(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890643"></a>

## google::protobuf::Reflection::GetRepeatedBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 751 · prototype

```
bool google::protobuf::Reflection::GetRepeatedBool(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890644"></a>

## google::protobuf::Reflection::GetRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 753 · prototype

```
std::string google::protobuf::Reflection::GetRepeatedString(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890645"></a>

## google::protobuf::Reflection::GetRepeatedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 755 · prototype

```
const EnumValueDescriptor * google::protobuf::Reflection::GetRepeatedEnum(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890646"></a>

## google::protobuf::Reflection::GetRepeatedEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 763 · prototype

```
int google::protobuf::Reflection::GetRepeatedEnumValue(const Message & message,const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
GetRepeatedEnumValue() returns an enum field's value as an integer rather
than an EnumValueDescriptor*. If the integer value does not correspond to a
known value descriptor, a new value descriptor is created. (Such a value
will only be present when the new unknown-enum-value semantics are enabled
for a message.)
```

<a id="sym-1890647"></a>

## google::protobuf::Reflection::GetRepeatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 765 · prototype

```
const Message & google::protobuf::Reflection::GetRepeatedMessage(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890648"></a>

## google::protobuf::Reflection::GetRepeatedStringReference

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 770 · prototype

```
const std::string & google::protobuf::Reflection::GetRepeatedStringReference(const Message & message,const FieldDescriptor * field,int index,std::string * scratch) const
```

Комментарий исходника

```
See GetStringReference(), above.
```

<a id="sym-1890649"></a>

## google::protobuf::Reflection::GetRepeatedStringView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 776 · prototype

```
absl::string_view google::protobuf::Reflection::GetRepeatedStringView(const Message & message,const FieldDescriptor * field,int index,ScratchSpace & scratch ABSL_ATTRIBUTE_LIFETIME_BOUND) const
```

Комментарий исходника

```
See GetStringView(), above.
```

<a id="sym-1890650"></a>

## google::protobuf::Reflection::SetRepeatedInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 784 · prototype

```
void google::protobuf::Reflection::SetRepeatedInt32(Message * message,const FieldDescriptor * field,int index,int32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890651"></a>

## google::protobuf::Reflection::SetRepeatedInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 786 · prototype

```
void google::protobuf::Reflection::SetRepeatedInt64(Message * message,const FieldDescriptor * field,int index,int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890652"></a>

## google::protobuf::Reflection::SetRepeatedUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 788 · prototype

```
void google::protobuf::Reflection::SetRepeatedUInt32(Message * message,const FieldDescriptor * field,int index,uint32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890653"></a>

## google::protobuf::Reflection::SetRepeatedUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 790 · prototype

```
void google::protobuf::Reflection::SetRepeatedUInt64(Message * message,const FieldDescriptor * field,int index,uint64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890654"></a>

## google::protobuf::Reflection::SetRepeatedFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 792 · prototype

```
void google::protobuf::Reflection::SetRepeatedFloat(Message * message,const FieldDescriptor * field,int index,float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890655"></a>

## google::protobuf::Reflection::SetRepeatedDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 794 · prototype

```
void google::protobuf::Reflection::SetRepeatedDouble(Message * message,const FieldDescriptor * field,int index,double value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890656"></a>

## google::protobuf::Reflection::SetRepeatedBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 796 · prototype

```
void google::protobuf::Reflection::SetRepeatedBool(Message * message,const FieldDescriptor * field,int index,bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890657"></a>

## google::protobuf::Reflection::SetRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 798 · prototype

```
void google::protobuf::Reflection::SetRepeatedString(Message * message,const FieldDescriptor * field,int index,std::string value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890658"></a>

## google::protobuf::Reflection::SetRepeatedEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 800 · prototype

```
void google::protobuf::Reflection::SetRepeatedEnum(Message * message,const FieldDescriptor * field,int index,const EnumValueDescriptor * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890659"></a>

## google::protobuf::Reflection::SetRepeatedEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 809 · prototype

```
void google::protobuf::Reflection::SetRepeatedEnumValue(Message * message,const FieldDescriptor * field,int index,int value) const
```

Комментарий исходника

```
Set an enum field's value with an integer rather than EnumValueDescriptor.
For proto3 this is just setting the enum field to the value specified, for
proto2 it's more complicated. If value is a known enum value the field is
set as usual. If the value is unknown then it is added to the unknown field
set. Note this matches the behavior of parsing unknown enum values.
If multiple calls with unknown values happen than they are all added to the
unknown field set in order of the calls.
```

<a id="sym-1890660"></a>

## google::protobuf::Reflection::MutableRepeatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 813 · prototype

```
Message * google::protobuf::Reflection::MutableRepeatedMessage(Message * message,const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
Get a mutable pointer to an element of a repeated field with a message
type.
```

<a id="sym-1890661"></a>

## google::protobuf::Reflection::AddInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 821 · prototype

```
void google::protobuf::Reflection::AddInt32(Message * message,const FieldDescriptor * field,int32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890662"></a>

## google::protobuf::Reflection::AddInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 823 · prototype

```
void google::protobuf::Reflection::AddInt64(Message * message,const FieldDescriptor * field,int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890663"></a>

## google::protobuf::Reflection::AddUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 825 · prototype

```
void google::protobuf::Reflection::AddUInt32(Message * message,const FieldDescriptor * field,uint32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890664"></a>

## google::protobuf::Reflection::AddUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 827 · prototype

```
void google::protobuf::Reflection::AddUInt64(Message * message,const FieldDescriptor * field,uint64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890665"></a>

## google::protobuf::Reflection::AddFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 829 · prototype

```
void google::protobuf::Reflection::AddFloat(Message * message,const FieldDescriptor * field,float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890666"></a>

## google::protobuf::Reflection::AddDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 831 · prototype

```
void google::protobuf::Reflection::AddDouble(Message * message,const FieldDescriptor * field,double value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890667"></a>

## google::protobuf::Reflection::AddBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 833 · prototype

```
void google::protobuf::Reflection::AddBool(Message * message,const FieldDescriptor * field,bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890668"></a>

## google::protobuf::Reflection::AddString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 835 · prototype

```
void google::protobuf::Reflection::AddString(Message * message,const FieldDescriptor * field,std::string value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890669"></a>

## google::protobuf::Reflection::AddEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 837 · prototype

```
void google::protobuf::Reflection::AddEnum(Message * message,const FieldDescriptor * field,const EnumValueDescriptor * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890670"></a>

## google::protobuf::Reflection::AddEnumValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 847 · prototype

```
void google::protobuf::Reflection::AddEnumValue(Message * message,const FieldDescriptor * field,int value) const
```

Комментарий исходника

```
Add an integer value to a repeated enum field rather than
EnumValueDescriptor. For proto3 this is just setting the enum field to the
value specified, for proto2 it's more complicated. If value is a known enum
value the field is set as usual. If the value is unknown then it is added
to the unknown field set. Note this matches the behavior of parsing unknown
enum values. If multiple calls with unknown values happen than they are all
added to the unknown field set in order of the calls.
```

<a id="sym-1890671"></a>

## google::protobuf::Reflection::AddMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 850 · prototype

```
Message * google::protobuf::Reflection::AddMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
See MutableMessage() for comments on the "factory" parameter.
```

<a id="sym-1890672"></a>

## google::protobuf::Reflection::AddAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 855 · prototype

```
void google::protobuf::Reflection::AddAllocatedMessage(Message * message,const FieldDescriptor * field,Message * new_entry) const
```

Комментарий исходника

```
Appends an already-allocated object 'new_entry' to the repeated field
specified by 'field' passing ownership to the message.
```

<a id="sym-1890673"></a>

## google::protobuf::Reflection::UnsafeArenaAddAllocatedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 861 · prototype

```
void google::protobuf::Reflection::UnsafeArenaAddAllocatedMessage(Message * message,const FieldDescriptor * field,Message * new_entry) const
```

Комментарий исходника

```
Similar to AddAllocatedMessage() without internal safety and ownership
checks. This method should only be used when the objects are on the same
arena or paired with a call to `UnsafeArenaReleaseLast`.
```

<a id="sym-1890674"></a>

## google::protobuf::Reflection::GetRepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 890 · prototype

```
RepeatedFieldRef<T> google::protobuf::Reflection::GetRepeatedFieldRef(const Message & message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890803)

Комментарий исходника

```
Get a RepeatedFieldRef object that can be used to read the underlying
repeated field. The type parameter T must be set according to the
field's cpp type. The following table shows the mapping from cpp type
to acceptable T.

field->cpp_type()      T
CPPTYPE_INT32        int32_t
CPPTYPE_UINT32       uint32_t
CPPTYPE_INT64        int64_t
CPPTYPE_UINT64       uint64_t
CPPTYPE_DOUBLE       double
CPPTYPE_FLOAT        float
CPPTYPE_BOOL         bool
CPPTYPE_ENUM         generated enum type or int32_t
CPPTYPE_STRING       std::string
CPPTYPE_MESSAGE      generated message type or google::protobuf::Message

A RepeatedFieldRef object can be copied and the resulted object will point
to the same repeated field in the same message. The object can be used as
long as the message is not destroyed.

Note that to use this method users need to include the header file
"reflection.h" (which defines the RepeatedFieldRef class templates).
```

<a id="sym-1890675"></a>

## google::protobuf::Reflection::GetMutableRepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 896 · prototype

```
MutableRepeatedFieldRef<T> google::protobuf::Reflection::GetMutableRepeatedFieldRef(Message * message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890804)

Комментарий исходника

```
Like GetRepeatedFieldRef() but return an object that can also be used
manipulate the underlying repeated field.
```

<a id="sym-1890676"></a>

## google::protobuf::Reflection::GetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 919 · function

```
const RepeatedField<T> & google::protobuf::Reflection::GetRepeatedField(const Message & msg,const FieldDescriptor * d) const
```

AST · строки 919–921

```
920 Возвращает GetRepeatedFieldInternal<T>(msg, d)
```

<a id="sym-1890677"></a>

## google::protobuf::Reflection::MutableRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 929 · function

```
RepeatedField<T> * google::protobuf::Reflection::MutableRepeatedField(Message * msg,const FieldDescriptor * d) const
```

AST · строки 929–931

```
930 Возвращает MutableRepeatedFieldInternal<T>(msg, d)
```

<a id="sym-1890678"></a>

## google::protobuf::Reflection::GetRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 940 · function

```
const RepeatedPtrField<T> & google::protobuf::Reflection::GetRepeatedPtrField(const Message & msg,const FieldDescriptor * d) const
```

AST · строки 940–942

```
941 Возвращает GetRepeatedPtrFieldInternal<T>(msg, d)
```

<a id="sym-1890679"></a>

## google::protobuf::Reflection::MutableRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 951 · function

```
RepeatedPtrField<T> * google::protobuf::Reflection::MutableRepeatedPtrField(Message * msg,const FieldDescriptor * d) const
```

AST · строки 951–953

```
952 Возвращает MutableRepeatedPtrFieldInternal<T>(msg, d)
```

<a id="sym-1890680"></a>

## google::protobuf::Reflection::FindKnownExtensionByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 959 · prototype

```
const FieldDescriptor * google::protobuf::Reflection::FindKnownExtensionByName(absl::string_view name) const
```

Комментарий исходника

```
Try to find an extension of this message type by fully-qualified field
name.  Returns nullptr if no extension is known for this name or number.
```

<a id="sym-1890681"></a>

## google::protobuf::Reflection::FindKnownExtensionByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 963 · prototype

```
const FieldDescriptor * google::protobuf::Reflection::FindKnownExtensionByNumber(int number) const
```

Комментарий исходника

```
Try to find an extension of this message type by field number.
Returns nullptr if no extension is known for this name or number.
```

<a id="sym-1890682"></a>

## google::protobuf::Reflection::GetMessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 974 · prototype

```
MessageFactory * google::protobuf::Reflection::GetMessageFactory() const
```

Комментарий исходника

```
Returns the MessageFactory associated with this message.  This can be
useful for determining if a message is a generated message or not, for
example:
if (message->GetReflection()->GetMessageFactory() ==
google::protobuf::MessageFactory::generated_factory()) {
// This is a generated message.
}
It can also be used to create more messages of this type, though
Message::New() is an easier way to accomplish this.
```

<a id="sym-1890683"></a>

## google::protobuf::Reflection::GetRepeatedFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 978 · prototype

```
const RepeatedField<T> & google::protobuf::Reflection::GetRepeatedFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890684"></a>

## google::protobuf::Reflection::MutableRepeatedFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 981 · prototype

```
RepeatedField<T> * google::protobuf::Reflection::MutableRepeatedFieldInternal(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890685"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 984 · prototype

```
const RepeatedPtrField<T> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890686"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 987 · prototype

```
RepeatedPtrField<T> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890687"></a>

## google::protobuf::Reflection::GetStringViewImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 991 · prototype

```
absl::string_view google::protobuf::Reflection::GetStringViewImpl(const Message & message,const FieldDescriptor * field,ScratchSpace * scratch) const
```

Комментарий исходника

```
REQUIRES: If the field is Cord, then `scratch != nullptr`.
```

<a id="sym-1890688"></a>

## google::protobuf::Reflection::MutableRawRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1000 · prototype

```
void * google::protobuf::Reflection::MutableRawRepeatedField(Message * message,const FieldDescriptor * field,FieldDescriptor::CppType cpptype,int ctype,const Descriptor * desc) const
```

Комментарий исходника

```
Obtain a pointer to a Repeated Field Structure and do some type checking:
on field->cpp_type(),
on field->field_option().ctype() (if ctype >= 0)
of field->message_type() (if message_type != nullptr).
We use 2 routine rather than 4 (const vs mutable) x (scalar vs pointer).
```

<a id="sym-1890689"></a>

## google::protobuf::Reflection::GetRawRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1004 · prototype

```
const void * google::protobuf::Reflection::GetRawRepeatedField(const Message & message,const FieldDescriptor * field,FieldDescriptor::CppType cpptype,int ctype,const Descriptor * desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890690"></a>

## google::protobuf::Reflection::RepeatedFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1022 · prototype

```
const void * google::protobuf::Reflection::RepeatedFieldData(const Message & message,const FieldDescriptor * field,FieldDescriptor::CppType cpp_type,const Descriptor * message_type) const
```

Комментарий исходника

```
Returns a raw pointer to the repeated field

"cpp_type" and "message_type" are deduced from the type parameter T passed
to Get(Mutable)RepeatedFieldRef. If T is a generated message type,
"message_type" should be set to its descriptor. Otherwise "message_type"
should be set to nullptr. Implementations of this method should check
whether "cpp_type"/"message_type" is consistent with the actual type of the
field.
```

<a id="sym-1890691"></a>

## google::protobuf::Reflection::RepeatedFieldData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1026 · prototype

```
void * google::protobuf::Reflection::RepeatedFieldData(Message * message,const FieldDescriptor * field,FieldDescriptor::CppType cpp_type,const Descriptor * message_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890692"></a>

## google::protobuf::Reflection::RepeatedFieldAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1032 · prototype

```
const internal::RepeatedFieldAccessor * google::protobuf::Reflection::RepeatedFieldAccessor(const FieldDescriptor * field) const
```

Комментарий исходника

```
The returned pointer should point to a singleton instance which implements
the RepeatedFieldAccessor interface.
```

<a id="sym-1890693"></a>

## google::protobuf::Reflection::IsLazyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1043 · function

```
bool google::protobuf::Reflection::IsLazyField(const FieldDescriptor * field) const
```

AST · строки 1043–1046

```
1044 Возвращает IsLazilyVerifiedLazyField(field) || IsEagerlyVerifiedLazyField(field)
```

<a id="sym-1890694"></a>

## google::protobuf::Reflection::IsLazyExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1050 · prototype

```
bool google::protobuf::Reflection::IsLazyExtension(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns true if the field is lazy extension. It is meant to allow python
reparse lazy field until b/157559327 is fixed.
```

<a id="sym-1890695"></a>

## google::protobuf::Reflection::IsLazilyVerifiedLazyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1053 · prototype

```
bool google::protobuf::Reflection::IsLazilyVerifiedLazyField(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1044](symbols-1891.md#sym-1890693)

<a id="sym-1890696"></a>

## google::protobuf::Reflection::IsEagerlyVerifiedLazyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1054 · prototype

```
bool google::protobuf::Reflection::IsEagerlyVerifiedLazyField(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890697"></a>

## google::protobuf::Reflection::GetLazyStyle

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1055 · prototype

```
internal::field_layout::TransformValidation google::protobuf::Reflection::GetLazyStyle(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890698"></a>

## google::protobuf::Reflection::IsSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1058 · function

```
bool google::protobuf::Reflection::IsSplit(const FieldDescriptor * field) const
```

Возвращает результат schema_.IsSplit с аргументами field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1060

```
1059 Возвращает schema_.IsSplit(field)
```

<a id="sym-1890699"></a>

## google::protobuf::Reflection::MaybePoisonAfterClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1065 · prototype

```
void google::protobuf::Reflection::MaybePoisonAfterClear(Message & root) const
```

Комментарий исходника

```
Walks the message tree from "root" and poisons (under ASAN) the memory to
force subsequent accesses to fail. Always calls Clear beforehand to clear
strings, etc.
```

<a id="sym-1890700"></a>

## google::protobuf::Reflection::GetTcParseTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1090 · function

```
const TcParseTableBase * google::protobuf::Reflection::GetTcParseTable() const
```

AST · строки 1090–1094

```
1091 Вызывает absl::call_once(tcparse_table_once_, [&] { tcparse_table_ = CreateTcParseTable(); })
1093 Возвращает tcparse_table_
```

<a id="sym-1890701"></a>

## google::protobuf::Reflection::GetTcParseTable::__anonf11882890102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1092 · function

```
google::protobuf::Reflection::GetTcParseTable::__anonf11882890102
```

Лямбда AST · строки 1092–1092

```
1092 Захват лямбды — [&]
1092 Записывает в tcparse_table_ значение CreateTcParseTable()
```

<a id="sym-1890702"></a>

## google::protobuf::Reflection::CreateTcParseTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1096 · prototype

```
const TcParseTableBase * google::protobuf::Reflection::CreateTcParseTable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890703"></a>

## google::protobuf::Reflection::PopulateTcParseFastEntries

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1097 · prototype

```
void google::protobuf::Reflection::PopulateTcParseFastEntries(const internal::TailCallTableInfo & table_info,TcParseTableBase::FastFieldEntry * fast_entries) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890704"></a>

## google::protobuf::Reflection::PopulateTcParseEntries

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1100 · prototype

```
void google::protobuf::Reflection::PopulateTcParseEntries(internal::TailCallTableInfo & table_info,TcParseTableBase::FieldEntry * entries) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890705"></a>

## google::protobuf::Reflection::PopulateTcParseFieldAux

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1102 · prototype

```
void google::protobuf::Reflection::PopulateTcParseFieldAux(const internal::TailCallTableInfo & table_info,TcParseTableBase::FieldAux * field_aux) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890706"></a>

## google::protobuf::Reflection::Reflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1135 · prototype

```
google::protobuf::Reflection::Reflection(const Descriptor * descriptor,const internal::ReflectionSchema & schema,const DescriptorPool * pool,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890707"></a>

## google::protobuf::Reflection::GetRawRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1143 · prototype

```
const void * google::protobuf::Reflection::GetRawRepeatedString(const Message & message,const FieldDescriptor * field,bool is_string) const
```

Комментарий исходника

```
Special version for specialized implementations of string.  We can't
call MutableRawRepeatedField directly here because we don't have access to
FieldOptions::* which are defined in descriptor.pb.h.  Including that
file here is not possible because it would cause a circular include cycle.
```

<a id="sym-1890708"></a>

## google::protobuf::Reflection::MutableRawRepeatedString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1146 · prototype

```
void * google::protobuf::Reflection::MutableRawRepeatedString(Message * message,const FieldDescriptor * field,bool is_string) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890709"></a>

## google::protobuf::Reflection::ContainsMapKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1153 · prototype

```
bool google::protobuf::Reflection::ContainsMapKey(const Message & message,const FieldDescriptor * field,const MapKey & key) const
```

Комментарий исходника

```
Returns true if key is in map. Returns false if key is not in map field.
```

<a id="sym-1890710"></a>

## google::protobuf::Reflection::InsertOrLookupMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1160 · prototype

```
bool google::protobuf::Reflection::InsertOrLookupMapValue(Message * message,const FieldDescriptor * field,const MapKey & key,MapValueRef * val) const
```

Комментарий исходника

```
If key is in map field: Saves the value pointer to val and returns
false. If key in not in map field: Insert the key into map, saves
value pointer to val and returns true. Users are able to modify the
map value by MapValueRef.
```

<a id="sym-1890711"></a>

## google::protobuf::Reflection::LookupMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1166 · prototype

```
bool google::protobuf::Reflection::LookupMapValue(const Message & message,const FieldDescriptor * field,const MapKey & key,MapValueConstRef * val) const
```

Комментарий исходника

```
If key is in map field: Saves the value pointer to val and returns true.
Returns false if key is not in map field. Users are NOT able to modify
the value by MapValueConstRef.
```

<a id="sym-1890712"></a>

## google::protobuf::Reflection::LookupMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1168 · prototype

```
bool google::protobuf::Reflection::LookupMapValue(const Message &,const FieldDescriptor *,const MapKey &,MapValueRef *) const
```

Явное объявление · строки 1168–1168

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890713"></a>

## google::protobuf::Reflection::DeleteMapValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1173 · prototype

```
bool google::protobuf::Reflection::DeleteMapValue(Message * message,const FieldDescriptor * field,const MapKey & key) const
```

Комментарий исходника

```
Delete and returns true if key is in the map field. Returns false
otherwise.
```

<a id="sym-1890714"></a>

## google::protobuf::Reflection::MapBegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1179 · prototype

```
MapIterator google::protobuf::Reflection::MapBegin(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns a MapIterator referring to the first element in the map field.
If the map field is empty, this function returns the same as
reflection::MapEnd. Mutation to the field may invalidate the iterator.
```

<a id="sym-1890715"></a>

## google::protobuf::Reflection::MapEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1184 · prototype

```
MapIterator google::protobuf::Reflection::MapEnd(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns a MapIterator referring to the theoretical element that would
follow the last element in the map field. It does not point to any
real element. Mutation to the field may invalidate the iterator.
```

<a id="sym-1890716"></a>

## google::protobuf::Reflection::MapSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1188 · prototype

```
int google::protobuf::Reflection::MapSize(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Get the number of <key, value> pair of a map field. The result may be
different from FieldSize which can have duplicate keys.
```

<a id="sym-1890717"></a>

## google::protobuf::Reflection::MutableMapData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1193 · prototype

```
internal::MapFieldBase * google::protobuf::Reflection::MutableMapData(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890718"></a>

## google::protobuf::Reflection::GetMapData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1196 · prototype

```
const internal::MapFieldBase * google::protobuf::Reflection::GetMapData(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890719"></a>

## google::protobuf::Reflection::GetRawNonOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1200 · prototype

```
const T & google::protobuf::Reflection::GetRawNonOneof(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890720"></a>

## google::protobuf::Reflection::GetRawSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1203 · prototype

```
const T & google::protobuf::Reflection::GetRawSplit(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890721"></a>

## google::protobuf::Reflection::GetRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1206 · prototype

```
const Type & google::protobuf::Reflection::GetRaw(const Message & message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890802)

<a id="sym-1890722"></a>

## google::protobuf::Reflection::MutableRawNonOneofImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1209 · prototype

```
void * google::protobuf::Reflection::MutableRawNonOneofImpl(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890723"></a>

## google::protobuf::Reflection::MutableRawSplitImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1211 · prototype

```
void * google::protobuf::Reflection::MutableRawSplitImpl(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890724"></a>

## google::protobuf::Reflection::MutableRawImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1213 · prototype

```
void * google::protobuf::Reflection::MutableRawImpl(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890725"></a>

## google::protobuf::Reflection::MutableRawNonOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1216 · function

```
Type * google::protobuf::Reflection::MutableRawNonOneof(Message * message,const FieldDescriptor * field) const
```

AST · строки 1216–1219

```
1218 Возвращает reinterpret_cast<Type*>(MutableRawNonOneofImpl(message, field))
```

<a id="sym-1890726"></a>

## google::protobuf::Reflection::MutableRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1221 · function

```
Type * google::protobuf::Reflection::MutableRaw(Message * message,const FieldDescriptor * field) const
```

AST · строки 1221–1223

```
1222 Возвращает reinterpret_cast<Type*>(MutableRawImpl(message, field))
```

<a id="sym-1890727"></a>

## google::protobuf::Reflection::DefaultRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1226 · prototype

```
const Type & google::protobuf::Reflection::DefaultRaw(const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890794)

<a id="sym-1890728"></a>

## google::protobuf::Reflection::GetDefaultMessageInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1228 · prototype

```
const Message * google::protobuf::Reflection::GetDefaultMessageInstance(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890729"></a>

## google::protobuf::Reflection::GetHasBits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1230 · prototype

```
const uint32_t * google::protobuf::Reflection::GetHasBits(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890730"></a>

## google::protobuf::Reflection::MutableHasBits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1231 · prototype

```
uint32_t * google::protobuf::Reflection::MutableHasBits(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890731"></a>

## google::protobuf::Reflection::GetOneofCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1232 · prototype

```
uint32_t google::protobuf::Reflection::GetOneofCase(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890732"></a>

## google::protobuf::Reflection::MutableOneofCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1234 · prototype

```
uint32_t * google::protobuf::Reflection::MutableOneofCase(Message * message,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890733"></a>

## google::protobuf::Reflection::HasExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1236 · function

```
bool google::protobuf::Reflection::HasExtensionSet(const Message &) const
```

Возвращает результат schema_.HasExtensionSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1238

```
1237 Возвращает schema_.HasExtensionSet()
```

<a id="sym-1890734"></a>

## google::protobuf::Reflection::GetExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1239 · prototype

```
const internal::ExtensionSet & google::protobuf::Reflection::GetExtensionSet(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890735"></a>

## google::protobuf::Reflection::MutableExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1240 · prototype

```
internal::ExtensionSet * google::protobuf::Reflection::MutableExtensionSet(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890736"></a>

## google::protobuf::Reflection::GetInternalMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1242 · prototype

```
const internal::InternalMetadata & google::protobuf::Reflection::GetInternalMetadata(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890737"></a>

## google::protobuf::Reflection::MutableInternalMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1245 · prototype

```
internal::InternalMetadata * google::protobuf::Reflection::MutableInternalMetadata(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890738"></a>

## google::protobuf::Reflection::IsInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1247 · function

```
bool google::protobuf::Reflection::IsInlined(const FieldDescriptor * field) const
```

Возвращает результат schema_.IsFieldInlined с аргументами field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1249

```
1248 Возвращает schema_.IsFieldInlined(field)
```

<a id="sym-1890739"></a>

## google::protobuf::Reflection::IsSingularFieldNonEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1253 · prototype

```
bool google::protobuf::Reflection::IsSingularFieldNonEmpty(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
For "proto3 non-optional" primitive fields, aka implicit-presence fields,
returns true if the field is populated, i.e., nonzero. False otherwise.
```

<a id="sym-1890740"></a>

## google::protobuf::Reflection::IsFieldPresentGivenHasbits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1258 · prototype

```
bool google::protobuf::Reflection::IsFieldPresentGivenHasbits(const Message & message,const FieldDescriptor * field,const uint32_t * hasbits,uint32_t hasbit_index) const
```

Комментарий исходника

```
Returns whether the field is present if there are usable hasbits in the
field schema. (Note that in some cases hasbits are merely a hint to
indicate "possible presence", and another empty-check is required).
```

<a id="sym-1890741"></a>

## google::protobuf::Reflection::HasFieldSingular

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1267 · prototype

```
bool google::protobuf::Reflection::HasFieldSingular(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns true if the field is considered to be present.
Requires the input to be 'singular' i.e. non-extension, non-oneof, non-weak
field.
For explicit presence fields, a field is present iff the hasbit is set.
For implicit presence fields, a field is present iff it is nonzero.
```

<a id="sym-1890742"></a>

## google::protobuf::Reflection::SetHasBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1269 · prototype

```
void google::protobuf::Reflection::SetHasBit(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890743"></a>

## google::protobuf::Reflection::ClearHasBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1270 · prototype

```
void google::protobuf::Reflection::ClearHasBit(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890744"></a>

## google::protobuf::Reflection::NaiveSwapHasBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1277 · prototype

```
void google::protobuf::Reflection::NaiveSwapHasBit(Message * message1,Message * message2,const FieldDescriptor * field) const
```

Комментарий исходника

```
Naively swaps the hasbit without checking for field existence.
For explicit presence fields, the hasbit is swapped normally.
For implicit presence fields, the hasbit is swapped without checking for
field emptiness. That is, the destination message may have hasbit set even
if the field is empty. This should still result in correct behaviour due to
HasbitMode being set to kHintHasbits for implicit presence fields.
```

<a id="sym-1890745"></a>

## google::protobuf::Reflection::GetInlinedStringDonatedArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1280 · prototype

```
const uint32_t * google::protobuf::Reflection::GetInlinedStringDonatedArray(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890746"></a>

## google::protobuf::Reflection::MutableInlinedStringDonatedArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1282 · prototype

```
uint32_t * google::protobuf::Reflection::MutableInlinedStringDonatedArray(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890747"></a>

## google::protobuf::Reflection::IsInlinedStringDonated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1283 · prototype

```
bool google::protobuf::Reflection::IsInlinedStringDonated(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890748"></a>

## google::protobuf::Reflection::SwapInlinedStringDonated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1285 · prototype

```
void google::protobuf::Reflection::SwapInlinedStringDonated(Message * lhs,Message * rhs,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890749"></a>

## google::protobuf::Reflection::GetSplitField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1289 · prototype

```
const void * google::protobuf::Reflection::GetSplitField(const Message * message) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890796)

Комментарий исходника

```
Returns the `_split_` pointer. Requires: IsSplit() == true.
```

<a id="sym-1890750"></a>

## google::protobuf::Reflection::MutableSplitField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1291 · prototype

```
void ** google::protobuf::Reflection::MutableSplitField(Message * message) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890797)

Комментарий исходника

```
Returns the address of the `_split_` pointer. Requires: IsSplit() == true.
```

<a id="sym-1890751"></a>

## google::protobuf::Reflection::PrepareSplitMessageForWrite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1294 · prototype

```
void google::protobuf::Reflection::PrepareSplitMessageForWrite(Message * message) const
```

Комментарий исходника

```
Allocate the split instance if needed.
```

<a id="sym-1890752"></a>

## google::protobuf::Reflection::UnsafeShallowSwapFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1298 · prototype

```
void google::protobuf::Reflection::UnsafeShallowSwapFields(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Комментарий исходника

```
Shallow-swap fields listed in fields vector of two messages. It is the
caller's responsibility to make sure shallow swap is safe.
```

<a id="sym-1890753"></a>

## google::protobuf::Reflection::SwapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1304 · prototype

```
void google::protobuf::Reflection::SwapField(Message * message1,Message * message2,const FieldDescriptor * field) const
```

Комментарий исходника

```
This function only swaps the field. Should swap corresponding has_bit
before or after using this function.
```

<a id="sym-1890754"></a>

## google::protobuf::Reflection::UnsafeShallowSwapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1308 · prototype

```
void google::protobuf::Reflection::UnsafeShallowSwapField(Message * message1,Message * message2,const FieldDescriptor * field) const
```

Комментарий исходника

```
Unsafe but shallow version of SwapField.
```

<a id="sym-1890755"></a>

## google::protobuf::Reflection::SwapFieldsImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1312 · prototype

```
void google::protobuf::Reflection::SwapFieldsImpl(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890756"></a>

## google::protobuf::Reflection::SwapOneofField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1316 · prototype

```
void google::protobuf::Reflection::SwapOneofField(Message * lhs,Message * rhs,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890757"></a>

## google::protobuf::Reflection::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1319 · prototype

```
void google::protobuf::Reflection::InternalSwap(Message * lhs,Message * rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890758"></a>

## google::protobuf::Reflection::HasOneofField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1321 · prototype

```
bool google::protobuf::Reflection::HasOneofField(const Message & message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890795)

<a id="sym-1890759"></a>

## google::protobuf::Reflection::SetOneofCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1323 · prototype

```
void google::protobuf::Reflection::SetOneofCase(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890760"></a>

## google::protobuf::Reflection::ClearOneofField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1325 · prototype

```
void google::protobuf::Reflection::ClearOneofField(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890761"></a>

## google::protobuf::Reflection::GetField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1328 · prototype

```
const Type & google::protobuf::Reflection::GetField(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890762"></a>

## google::protobuf::Reflection::SetField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1331 · prototype

```
void google::protobuf::Reflection::SetField(Message * message,const FieldDescriptor * field,const Type & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890763"></a>

## google::protobuf::Reflection::MutableField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1334 · prototype

```
Type * google::protobuf::Reflection::MutableField(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890764"></a>

## google::protobuf::Reflection::GetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1337 · prototype

```
const Type & google::protobuf::Reflection::GetRepeatedField(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890765"></a>

## google::protobuf::Reflection::GetRepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1341 · prototype

```
const Type & google::protobuf::Reflection::GetRepeatedPtrField(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890766"></a>

## google::protobuf::Reflection::SetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1345 · prototype

```
void google::protobuf::Reflection::SetRepeatedField(Message * message,const FieldDescriptor * field,int index,Type value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890767"></a>

## google::protobuf::Reflection::MutableRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1348 · prototype

```
Type * google::protobuf::Reflection::MutableRepeatedField(Message * message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890768"></a>

## google::protobuf::Reflection::AddField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1352 · prototype

```
void google::protobuf::Reflection::AddField(Message * message,const FieldDescriptor * field,const Type & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890769"></a>

## google::protobuf::Reflection::AddField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1355 · prototype

```
Type * google::protobuf::Reflection::AddField(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890770"></a>

## google::protobuf::Reflection::GetExtensionNumberOrDie

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1357 · prototype

```
int google::protobuf::Reflection::GetExtensionNumberOrDie(const Descriptor * type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890771"></a>

## google::protobuf::Reflection::SetEnumValueInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1361 · prototype

```
void google::protobuf::Reflection::SetEnumValueInternal(Message * message,const FieldDescriptor * field,int value) const
```

Комментарий исходника

```
Internal versions of EnumValue API perform no checking. Called after checks
by public methods.
```

<a id="sym-1890772"></a>

## google::protobuf::Reflection::SetRepeatedEnumValueInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1363 · prototype

```
void google::protobuf::Reflection::SetRepeatedEnumValueInternal(Message * message,const FieldDescriptor * field,int index,int value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890773"></a>

## google::protobuf::Reflection::AddEnumValueInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1366 · prototype

```
void google::protobuf::Reflection::AddEnumValueInternal(Message * message,const FieldDescriptor * field,int value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890774"></a>

## google::protobuf::Reflection::SwapFieldsImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1382 · prototype

```
void google::protobuf::Reflection::SwapFieldsImpl(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890775"></a>

## google::protobuf::Reflection::SwapFieldsImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1386 · prototype

```
void google::protobuf::Reflection::SwapFieldsImpl(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890776"></a>

## google::protobuf::MessageFactory::MessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1396 · prototype

```
google::protobuf::MessageFactory::MessageFactory()
```

Явное объявление · строки 1396–1396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890777"></a>

## google::protobuf::MessageFactory::MessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1397 · prototype

```
google::protobuf::MessageFactory::MessageFactory(const MessageFactory &)
```

Явное объявление · строки 1397–1397

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890778"></a>

## google::protobuf::MessageFactory::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1398 · prototype

```
MessageFactory & google::protobuf::MessageFactory::operator =(const MessageFactory &)
```

Явное объявление · строки 1398–1398

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890779"></a>

## google::protobuf::MessageFactory::~MessageFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1399 · prototype

```
google::protobuf::MessageFactory::~MessageFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1890780"></a>

## google::protobuf::MessageFactory::GetPrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1419 · prototype

```
const Message * google::protobuf::MessageFactory::GetPrototype(const Descriptor * type)
```

Явное объявление · строки 1419–1419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1890781"></a>

## google::protobuf::MessageFactory::generated_factory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1435 · prototype

```
MessageFactory * google::protobuf::MessageFactory::generated_factory()
```

Комментарий исходника

```
Gets a MessageFactory which supports all generated, compiled-in messages.
In other words, for any compiled-in type FooMessage, the following is true:
MessageFactory::generated_factory()->GetPrototype(
FooMessage::descriptor()) == FooMessage::default_instance()
This factory supports all types which are found in
DescriptorPool::generated_pool().  If given a descriptor from any other
pool, GetPrototype() will return nullptr.  (You can also check if a
descriptor is for a generated message by checking if
descriptor->file()->pool() == DescriptorPool::generated_pool().)

This factory is 100% thread-safe; calling GetPrototype() does not modify
any shared data.

This factory is a singleton.  The caller must not delete the object.
```

<a id="sym-1890782"></a>

## google::protobuf::MessageFactory::InternalRegisterGeneratedFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1445 · prototype

```
void google::protobuf::MessageFactory::InternalRegisterGeneratedFile(const google::protobuf::internal::DescriptorTable * table)
```

Комментарий исходника

```
For internal use only:  Registers a .proto file at static initialization
time, to be placed in generated_factory.  The first time GetPrototype()
is called with a descriptor from this file, |register_messages| will be
called, with the file name as the parameter.  It must call
InternalRegisterGeneratedMessage() (below) to register each message type
in the file.  This strange mechanism is necessary because descriptors are
built lazily, so we can't register types by their descriptor until we
know that the descriptor exists.  |filename| must be a permanent string.
```

<a id="sym-1890783"></a>

## google::protobuf::MessageFactory::InternalRegisterGeneratedMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1451 · prototype

```
void google::protobuf::MessageFactory::InternalRegisterGeneratedMessage(const Descriptor * descriptor,const Message * prototype)
```

Комментарий исходника

```
For internal use only:  Registers a message type.  Called only by the
functions which are registered with InternalRegisterGeneratedFile(),
above.
```

<a id="sym-1890784"></a>

## google::protobuf::MessageFactory::TryGetGeneratedPrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1457 · prototype

```
const Message * google::protobuf::MessageFactory::TryGetGeneratedPrototype(const Descriptor * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890785"></a>

## google::protobuf::DECLARE_GET_REPEATED_FIELD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1472 · function

```
int32_t google::protobuf::DECLARE_GET_REPEATED_FIELD(int64_t)
```

Границы Ctags · строки 1472–1504

```
1503 Вызывает internal::StrongReferenceToType<T>()
```

<a id="sym-1890786"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1509 · function

```
const Message * google::protobuf::DynamicCastMessage(const MessageLite * from)
```

AST · строки 1509–1513

```
1510 Возвращает from == nullptr || internal::GetClassData(*from)->is_lite ? nullptr : static_cast<const Message*>(from)
```

<a id="sym-1890787"></a>

## google::protobuf::DownCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1515 · function

```
const Message * google::protobuf::DownCastMessage(const MessageLite * from)
```

AST · строки 1515–1519

```
1516 Операция — ABSL_DCHECK(DynamicCastMessage<Message>(from) == from) << "Cannot downcast " << from->GetTypeName() << " to Message"
1518 Возвращает static_cast<const Message*>(from)
```

<a id="sym-1890788"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1530 · function

```
const RepeatedPtrField<std::string> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1530–1534

```
1532 Возвращает *static_cast<const RepeatedPtrField<std::string>*>( GetRawRepeatedString(message, field, true))
```

<a id="sym-1890789"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1538 · function

```
RepeatedPtrField<std::string> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1538–1542

```
1540 Возвращает static_cast<RepeatedPtrField<std::string>*>( MutableRawRepeatedString(message, field, true))
```

<a id="sym-1890790"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1548 · function

```
const RepeatedPtrField<Message> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1548–1552

```
1550 Возвращает *static_cast<const RepeatedPtrField<Message>*>(GetRawRepeatedField( message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, nullptr))
```

<a id="sym-1890791"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1555 · function

```
RepeatedPtrField<Message> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

AST · строки 1555–1559

```
1557 Возвращает static_cast<RepeatedPtrField<Message>*>(MutableRawRepeatedField( message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, nullptr))
```

<a id="sym-1890792"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1562 · function

```
const RepeatedPtrField<PB> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1562–1567

```
1564 Возвращает *static_cast<const RepeatedPtrField<PB>*>( GetRawRepeatedField(message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, PB::default_instance().GetDescriptor()))
```

<a id="sym-1890793"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1570 · function

```
RepeatedPtrField<PB> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

AST · строки 1570–1575

```
1572 Возвращает static_cast<RepeatedPtrField<PB>*>( MutableRawRepeatedField(message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, PB::default_instance().GetDescriptor()))
```

<a id="sym-1890794"></a>

## google::protobuf::Reflection::DefaultRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1578 · function

```
const Type & google::protobuf::Reflection::DefaultRaw(const FieldDescriptor * field) const
```

Границы Ctags · строки 1578–1580

```
1579 Возвращает *reinterpret_cast<const Type*>(schema_.GetFieldDefault(field))
```

<a id="sym-1890795"></a>

## google::protobuf::Reflection::HasOneofField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1582 · function

```
bool google::protobuf::Reflection::HasOneofField(const Message & message,const FieldDescriptor * field) const
```

AST · строки 1582–1586

```
1584 Возвращает (GetOneofCase(message, field->containing_oneof()) == static_cast<uint32_t>(field->number()))
```

<a id="sym-1890796"></a>

## google::protobuf::Reflection::GetSplitField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1588 · function

```
const void * google::protobuf::Reflection::GetSplitField(const Message * message) const
```

AST · строки 1588–1592

```
1589 Вызывает ABSL_DCHECK(schema_.IsSplit())
1590 Возвращает *internal::GetConstPointerAtOffset<void*>(message, schema_.SplitOffset())
```

<a id="sym-1890797"></a>

## google::protobuf::Reflection::MutableSplitField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1594 · function

```
void ** google::protobuf::Reflection::MutableSplitField(Message * message) const
```

AST · строки 1594–1597

```
1595 Вызывает ABSL_DCHECK(schema_.IsSplit())
1596 Возвращает internal::GetPointerAtOffset<void*>(message, schema_.SplitOffset())
```

<a id="sym-1890798"></a>

## google::protobuf::internal::SplitFieldHasExtraIndirectionStatic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1606 · function

```
bool google::protobuf::internal::SplitFieldHasExtraIndirectionStatic(const FieldDescriptor * field)
```

AST · строки 1606–1616

```
1607 Если (std::is_base_of<RepeatedFieldBase, T>() || std::is_base_of<RepeatedPtrFieldBase, T>())
1609   Вызывает ABSL_DCHECK(SplitFieldHasExtraIndirection(field))
1610   Возвращает true
1611 Иначе
1611   Если (std::is_base_of<MessageLite, T>())
1612     Вызывает ABSL_DCHECK(!SplitFieldHasExtraIndirection(field))
1613     Возвращает false
1615 Возвращает SplitFieldHasExtraIndirection(field)
```

<a id="sym-1890799"></a>

## google::protobuf::internal::MaybePoisonAfterClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1618 · function

```
void google::protobuf::internal::MaybePoisonAfterClear(Message * root)
```

AST · строки 1618–1626

```
1619 Если (root == nullptr)
1619   Завершает вызов без значения
1620 Если (HasMemoryPoisoning())
1621   Объявляет — const Reflection* reflection = root->GetReflection();
1622   Вызывает reflection->MaybePoisonAfterClear(*root)
1623 Иначе
1624   Вызывает root->Clear()
```

<a id="sym-1890800"></a>

## google::protobuf::Reflection::GetRawSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1631 · function

```
const Type & google::protobuf::Reflection::GetRawSplit(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1631–1641

```
1633 Операция — ABSL_DCHECK(!schema_.InRealOneof(field)) << "Field = " << field->full_name()
1635 Объявляет — const void* split = GetSplitField(&message);
1636 Объявляет — const uint32_t field_offset = schema_.GetFieldOffsetNonOneof(field);
1637 Если (internal::SplitFieldHasExtraIndirectionStatic<Type>(field))
1638   Возвращает **internal::GetConstPointerAtOffset<Type*>(split, field_offset)
1640 Возвращает *internal::GetConstPointerAtOffset<Type>(split, field_offset)
```

<a id="sym-1890801"></a>

## google::protobuf::Reflection::GetRawNonOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1644 · function

```
const Type & google::protobuf::Reflection::GetRawNonOneof(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1644–1651

```
1646 Если (ABSL_PREDICT_FALSE(schema_.IsSplit(field)))
1647   Возвращает GetRawSplit<Type>(message, field)
1649 Объявляет — const uint32_t field_offset = schema_.GetFieldOffsetNonOneof(field);
1650 Возвращает internal::GetConstRefAtOffset<Type>(message, field_offset)
```

<a id="sym-1890802"></a>

## google::protobuf::Reflection::GetRaw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1654 · function

```
const Type & google::protobuf::Reflection::GetRaw(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1654–1668

```
1656 Операция — ABSL_DCHECK(!schema_.InRealOneof(field) || HasOneofField(message, field)) << "Field = " << field->full_name()
1659 Если (ABSL_PREDICT_TRUE(!schema_.InRealOneof(field)))
1660   Возвращает GetRawNonOneof<Type>(message, field)
1664 Вызывает ABSL_DCHECK(!schema_.IsSplit(field))
1666 Объявляет — const uint32_t field_offset = schema_.GetFieldOffset(field);
1667 Возвращает internal::GetConstRefAtOffset<Type>(message, field_offset)
```

<a id="sym-1890803"></a>

## google::protobuf::Reflection::GetRepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1671 · function

```
RepeatedFieldRef<T> google::protobuf::Reflection::GetRepeatedFieldRef(const Message & message,const FieldDescriptor * field) const
```

AST · строки 1671–1675

```
1673 Вызывает ABSL_DCHECK_EQ(message.GetReflection(), this)
1674 Возвращает RepeatedFieldRef<T>(message, field)
```

<a id="sym-1890804"></a>

## google::protobuf::Reflection::GetMutableRepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message.h, строка 1678 · function

```
MutableRepeatedFieldRef<T> google::protobuf::Reflection::GetMutableRepeatedFieldRef(Message * message,const FieldDescriptor * field) const
```

AST · строки 1678–1682

```
1680 Вызывает ABSL_DCHECK_EQ(message->GetReflection(), this)
1681 Возвращает MutableRepeatedFieldRef<T>(message, field)
```

<a id="sym-1890805"></a>

## google::protobuf::internal::MessageCreator::MessageCreator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 97 · function

```
google::protobuf::internal::MessageCreator::MessageCreator()
```

AST · строки 97–98

```
98 Инициализирует — : allocation_size_(), tag_(), alignment_(), arena_bits_(uintptr_t{})
98 Пустое тело функции.
```

<a id="sym-1890806"></a>

## google::protobuf::internal::MessageCreator::ZeroInit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 100 · function

```
MessageCreator google::protobuf::internal::MessageCreator::ZeroInit(uint32_t allocation_size,uint8_t alignment,uintptr_t arena_bits=0)
```

AST · строки 100–109

```
103 Объявляет — MessageCreator out;
104 Записывает в out.allocation_size_ значение allocation_size
105 Записывает в out.tag_ значение kZeroInit
106 Записывает в out.alignment_ значение alignment
107 Записывает в out.arena_bits_ значение arena_bits
108 Возвращает out
```

<a id="sym-1890807"></a>

## google::protobuf::internal::MessageCreator::CopyInit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 110 · function

```
MessageCreator google::protobuf::internal::MessageCreator::CopyInit(uint32_t allocation_size,uint8_t alignment,uintptr_t arena_bits=0)
```

AST · строки 110–119

```
113 Объявляет — MessageCreator out;
114 Записывает в out.allocation_size_ значение allocation_size
115 Записывает в out.tag_ значение kMemcpy
116 Записывает в out.alignment_ значение alignment
117 Записывает в out.arena_bits_ значение arena_bits
118 Возвращает out
```

<a id="sym-1890808"></a>

## google::protobuf::internal::MessageCreator::MessageCreator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 120 · function

```
google::protobuf::internal::MessageCreator::MessageCreator(Func func,uint32_t allocation_size,uint8_t alignment)
```

AST · строки 120–125

```
122 Инициализирует — : allocation_size_(allocation_size), tag_(kFunc), alignment_(alignment), func_(func)
125 Пустое тело функции.
```

<a id="sym-1890809"></a>

## google::protobuf::internal::MessageCreator::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 129 · prototype

```
MessageLite * google::protobuf::internal::MessageCreator::New(const MessageLite * prototype_for_func,const MessageLite * prototype_for_copy,Arena * arena) const
```

Комментарий исходника

```
Template for testing.
```

<a id="sym-1890810"></a>

## google::protobuf::internal::MessageCreator::PlacementNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 133 · prototype

```
MessageLite * google::protobuf::internal::MessageCreator::PlacementNew(const MessageLite * prototype_for_func,const MessageLite * prototype_for_copy,void * mem,Arena * arena) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1890811"></a>

## google::protobuf::internal::MessageCreator::tag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 137 · function

```
Tag google::protobuf::internal::MessageCreator::tag() const
```

AST · строки 137–137

```
137 Возвращает tag_
```

<a id="sym-1890812"></a>

## google::protobuf::internal::MessageCreator::allocation_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 139 · function

```
uint32_t google::protobuf::internal::MessageCreator::allocation_size() const
```

AST · строки 139–139

```
139 Возвращает allocation_size_
```

<a id="sym-1890813"></a>

## google::protobuf::internal::MessageCreator::alignment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 141 · function

```
uint8_t google::protobuf::internal::MessageCreator::alignment() const
```

AST · строки 141–141

```
141 Возвращает alignment_
```

<a id="sym-1890814"></a>

## google::protobuf::internal::MessageCreator::arena_bits

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 143 · function

```
uintptr_t google::protobuf::internal::MessageCreator::arena_bits() const
```

AST · строки 143–146

```
144 Вызывает ABSL_DCHECK_NE(+tag(), +kFunc)
145 Возвращает arena_bits_
```

<a id="sym-1890815"></a>

## google::protobuf::internal::CachedSize::CachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 177 · function

```
google::protobuf::internal::CachedSize::CachedSize()
```

AST · строки 177–177

```
177 Инициализирует — : atom_(Scalar{})
177 Пустое тело функции.
```

<a id="sym-1890816"></a>

## google::protobuf::internal::CachedSize::CachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 179 · function

```
google::protobuf::internal::CachedSize::CachedSize(Scalar desired)
```

AST · строки 179–179

```
179 Инициализирует — : atom_(desired)
179 Пустое тело функции.
```

<a id="sym-1890817"></a>

## google::protobuf::internal::CachedSize::CachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 182 · prototype

```
google::protobuf::internal::CachedSize::CachedSize(const CachedSize & other)
```

[Разбор связанной реализации](symbols-1891.md#sym-1890822)

<a id="sym-1890818"></a>

## google::protobuf::internal::CachedSize::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 184 · function

```
Scalar google::protobuf::internal::CachedSize::Get() const
```

Возвращает результат __atomic_load_n с аргументами &atom_, __ATOMIC_RELAXED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает __atomic_load_n(&atom_, __ATOMIC_RELAXED)
```

<a id="sym-1890819"></a>

## google::protobuf::internal::CachedSize::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 188 · function

```
void google::protobuf::internal::CachedSize::Set(Scalar desired) const
```

AST · строки 188–195

```
191 Если (ABSL_PREDICT_FALSE(desired == 0))
192   Если (Get() == 0)
192     Завершает вызов без значения
194 Вызывает __atomic_store_n(&atom_, desired, __ATOMIC_RELAXED)
```

<a id="sym-1890820"></a>

## google::protobuf::internal::CachedSize::SetNonZero

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 197 · function

```
void google::protobuf::internal::CachedSize::SetNonZero(Scalar desired) const
```

AST · строки 197–200

```
198 Вызывает ABSL_DCHECK_NE(desired, 0)
199 Вызывает __atomic_store_n(&atom_, desired, __ATOMIC_RELAXED)
```

<a id="sym-1890821"></a>

## google::protobuf::internal::CachedSize::SetNoDefaultInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 202 · function

```
void google::protobuf::internal::CachedSize::SetNoDefaultInstance(Scalar desired) const
```

Передаёт управление __atomic_store_n с аргументами &atom_, desired, __ATOMIC_RELAXED. Сам вызов записан как отдельная инструкция.

AST · строки 202–204

```
203 Вызывает __atomic_store_n(&atom_, desired, __ATOMIC_RELAXED)
```

<a id="sym-1890822"></a>

## google::protobuf::internal::CachedSize::CachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 206 · function

```
google::protobuf::internal::CachedSize::CachedSize(const CachedSize & other)
```

AST · строки 206–206

```
206 Инициализирует — : atom_(other.Get())
206 Пустое тело функции.
```

<a id="sym-1890823"></a>

## google::protobuf::internal::CachedSize::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 207 · function

```
CachedSize & google::protobuf::internal::CachedSize::operator =(const CachedSize & other)
```

Границы Ctags · строки 207–210

```
208 Вызывает Set(other.Get())
209 Возвращает *this
```

<a id="sym-1890824"></a>

## google::protobuf::internal::CachedSize::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 212 · function

```
Scalar google::protobuf::internal::CachedSize::Get() const
```

Возвращает результат atom_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–214

```
213 Возвращает atom_.load(std::memory_order_relaxed)
```

<a id="sym-1890825"></a>

## google::protobuf::internal::CachedSize::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 216 · function

```
void google::protobuf::internal::CachedSize::Set(Scalar desired) const
```

AST · строки 216–223

```
219 Если (ABSL_PREDICT_FALSE(desired == 0))
220   Если (Get() == 0)
220     Завершает вызов без значения
222 Вызывает atom_.store(desired, std::memory_order_relaxed)
```

<a id="sym-1890826"></a>

## google::protobuf::internal::CachedSize::SetNonZero

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 225 · function

```
void google::protobuf::internal::CachedSize::SetNonZero(Scalar desired) const
```

AST · строки 225–228

```
226 Вызывает ABSL_DCHECK_NE(desired, 0)
227 Вызывает atom_.store(desired, std::memory_order_relaxed)
```

<a id="sym-1890827"></a>

## google::protobuf::internal::CachedSize::SetNoDefaultInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 230 · function

```
void google::protobuf::internal::CachedSize::SetNoDefaultInstance(Scalar desired) const
```

Передаёт управление atom_.store с аргументами desired, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 230–232

```
231 Вызывает atom_.store(desired, std::memory_order_relaxed)
```

<a id="sym-1890828"></a>

## google::protobuf::internal::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 243 · prototype

```
auto google::protobuf::internal::GetClassData(const MessageLite & msg)
```

[Разбор связанной реализации](symbols-1891.md#sym-1890971)

<a id="sym-1890829"></a>

## google::protobuf::internal::GeneratedMessageTraitsT::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 247 · function

```
const void * google::protobuf::internal::GeneratedMessageTraitsT::default_instance()
```

AST · строки 247–247

```
247 Возвращает kDefault
```

<a id="sym-1890830"></a>

## google::protobuf::internal::GeneratedMessageTraitsT::class_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 248 · function

```
const auto * google::protobuf::internal::GeneratedMessageTraitsT::class_data()
```

Возвращает результат kClassData->base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает kClassData->base()
```

<a id="sym-1890831"></a>

## google::protobuf::internal::GeneratedMessageTraitsT::StrongPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 249 · function

```
auto google::protobuf::internal::GeneratedMessageTraitsT::StrongPointer()
```

Возвращает результат default_instance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает default_instance()
```

<a id="sym-1890832"></a>

## google::protobuf::internal::FallbackMessageTraits::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 254 · function

```
const void * google::protobuf::internal::FallbackMessageTraits::default_instance()
```

AST · строки 254–254

```
254 Возвращает &T::default_instance()
```

<a id="sym-1890833"></a>

## google::protobuf::internal::FallbackMessageTraits::class_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 255 · function

```
const auto * google::protobuf::internal::FallbackMessageTraits::class_data()
```

AST · строки 255–257

```
256 Возвращает GetClassData(T::default_instance())
```

<a id="sym-1890834"></a>

## google::protobuf::internal::FallbackMessageTraits::StrongPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 260 · function

```
auto google::protobuf::internal::FallbackMessageTraits::StrongPointer()
```

Применяет унарный оператор & к T::default_instance и возвращает результат.

AST · строки 260–260

```
260 Возвращает &T::default_instance
```

<a id="sym-1890835"></a>

## google::protobuf::internal::EnumTraitsT::validation_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 265 · function

```
const uint32_t * google::protobuf::internal::EnumTraitsT::validation_data()
```

AST · строки 265–265

```
265 Возвращает kValidationData
```

<a id="sym-1890836"></a>

## google::protobuf::internal::ToCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 312 · function

```
int google::protobuf::internal::ToCachedSize(size_t size)
```

AST · строки 312–312

```
312 Возвращает static_cast<int>(size)
```

<a id="sym-1890837"></a>

## google::protobuf::internal::FromIntSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 319 · function

```
size_t google::protobuf::internal::FromIntSize(int size)
```

AST · строки 319–322

```
321 Возвращает static_cast<unsigned int>(size)
```

<a id="sym-1890838"></a>

## google::protobuf::internal::ToIntSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 327 · function

```
int google::protobuf::internal::ToIntSize(size_t size)
```

AST · строки 327–330

```
328 Вызывает ABSL_DCHECK_LE(size, static_cast<size_t>(INT_MAX))
329 Возвращает static_cast<int>(size)
```

<a id="sym-1890839"></a>

## google::protobuf::internal::GetEmptyStringAlreadyInited

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 339 · function

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::GetEmptyStringAlreadyInited()
```

Возвращает результат fixed_address_empty_string.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 339–341

```
340 Возвращает fixed_address_empty_string.get()
```

<a id="sym-1890840"></a>

## google::protobuf::internal::StringSpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 343 · prototype

```
PROTOBUF_EXPORT size_t google::protobuf::internal::StringSpaceUsedExcludingSelfLong(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890841"></a>

## google::protobuf::internal::ClassData::ClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 381 · function

```
google::protobuf::internal::ClassData::ClassData(const MessageLite * prototype,const internal::TcParseTableBase * tc_table,void (* on_demand_register_arena_dtor)(MessageLite &,Arena &),bool (* is_initialized)(const MessageLite &),void (* merge_to_from)(MessageLite & to,const MessageLite & from_msg),internal::MessageCreator message_creator,uint32_t cached_size_offset,bool is_lite)
```

AST · строки 381–398

```
389 Инициализирует — : prototype(prototype), tc_table(tc_table), on_demand_register_arena_dtor(on_demand_register_arena_dtor), is_initialized(is_initialized), merge_to_from(merge_to_from), message_creator(message_creator), cached_size_offset(cached_size_offset), is_lite(is_lite)
397 Пустое тело функции.
```

<a id="sym-1890842"></a>

## google::protobuf::internal::ClassData::ClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 403 · function

```
google::protobuf::internal::ClassData::ClassData(const MessageLite * prototype,const internal::TcParseTableBase * tc_table,void (* on_demand_register_arena_dtor)(MessageLite &,Arena &),bool (* is_initialized)(const MessageLite &),void (* merge_to_from)(MessageLite & to,const MessageLite & from_msg),internal::MessageCreator message_creator,void (* destroy_message)(MessageLite & msg),void (MessageLite::* clear)(),size_t (* byte_size_long)(const MessageLite &),uint8_t * (* serialize)(const MessageLite & msg,uint8_t * ptr,io::EpsCopyOutputStream * stream),uint32_t cached_size_offset,bool is_lite)
```

AST · строки 403–431

```
416 Инициализирует — : prototype(prototype), tc_table(tc_table), on_demand_register_arena_dtor(on_demand_register_arena_dtor), is_initialized(is_initialized), merge_to_from(merge_to_from), message_creator(message_creator), #if defined(PROTOBUF_CUSTOM_VTABLE) destroy_message(destroy_message), clear(clear), byte_size_long(byte_size_long), serialize(serialize), #endif // PROTOBUF_CUSTOM_VTABLE cached_size_offset(cached_size_offset), is_lite(is_lite)
430 Пустое тело функции.
```

<a id="sym-1890843"></a>

## google::protobuf::internal::ClassData::full

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 433 · prototype

```
const ClassDataFull & google::protobuf::internal::ClassData::full() const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890851)

<a id="sym-1890844"></a>

## google::protobuf::internal::ClassData::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 435 · function

```
MessageLite * google::protobuf::internal::ClassData::New(Arena * arena) const
```

Возвращает результат message_creator.New с аргументами prototype, prototype, arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–437

```
436 Возвращает message_creator.New(prototype, prototype, arena)
```

<a id="sym-1890845"></a>

## google::protobuf::internal::ClassData::PlacementNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 439 · function

```
MessageLite * google::protobuf::internal::ClassData::PlacementNew(void * mem,Arena * arena) const
```

Возвращает результат message_creator.PlacementNew с аргументами prototype, prototype, mem, arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–441

```
440 Возвращает message_creator.PlacementNew(prototype, prototype, mem, arena)
```

<a id="sym-1890846"></a>

## google::protobuf::internal::ClassData::allocation_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 443 · function

```
uint32_t google::protobuf::internal::ClassData::allocation_size() const
```

Возвращает результат message_creator.allocation_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает message_creator.allocation_size()
```

<a id="sym-1890847"></a>

## google::protobuf::internal::ClassData::alignment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 445 · function

```
uint8_t google::protobuf::internal::ClassData::alignment() const
```

Возвращает результат message_creator.alignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает message_creator.alignment()
```

<a id="sym-1890848"></a>

## google::protobuf::internal::ClassDataLite::base

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 453 · function

```
const ClassData * google::protobuf::internal::ClassDataLite::base() const
```

Применяет унарный оператор & к header и возвращает результат.

AST · строки 453–453

```
453 Возвращает &header
```

<a id="sym-1890849"></a>

## google::protobuf::internal::ClassDataFull::ClassDataFull

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 468 · function

```
google::protobuf::internal::ClassDataFull::ClassDataFull(ClassData base,const DescriptorMethods * descriptor_methods,const internal::DescriptorTable * descriptor_table,void (* get_metadata_tracker)())
```

AST · строки 468–477

```
472 Инициализирует — : ClassData(base), descriptor_methods(descriptor_methods), descriptor_table(descriptor_table), reflection(), descriptor(), get_metadata_tracker(get_metadata_tracker)
477 Пустое тело функции.
```

<a id="sym-1890850"></a>

## google::protobuf::internal::ClassDataFull::base

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 479 · function

```
const ClassData * google::protobuf::internal::ClassDataFull::base() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 479–479

```
479 Возвращает this
```

<a id="sym-1890851"></a>

## google::protobuf::internal::ClassData::full

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 499 · function

```
const ClassDataFull & google::protobuf::internal::ClassData::full() const
```

Границы Ctags · строки 499–502

```
500 Вызывает ABSL_DCHECK(!is_lite)
501 Возвращает *static_cast<const ClassDataFull*>(this)
```

<a id="sym-1890852"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 534 · prototype

```
google::protobuf::MessageLite::MessageLite(const MessageLite &)
```

Явное объявление · строки 534–534

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1890853"></a>

## google::protobuf::MessageLite::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 535 · prototype

```
MessageLite & google::protobuf::MessageLite::operator =(const MessageLite &)
```

Явное объявление · строки 535–535

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1890854"></a>

## google::protobuf::MessageLite::~MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 536 · prototype

```
PROTOBUF_VIRTUAL google::protobuf::MessageLite::~MessageLite()
```

Явное объявление · строки 536–536

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1890855"></a>

## google::protobuf::MessageLite::GetTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 541 · prototype

```
internal::GetTypeNameReturnType google::protobuf::MessageLite::GetTypeName() const
```

Комментарий исходника

```
Get the name of this message type, e.g. "foo.bar.BazProto".
```

<a id="sym-1890856"></a>

## google::protobuf::MessageLite::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 545 · function

```
MessageLite * google::protobuf::MessageLite::New() const
```

Возвращает результат New с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–545

```
545 Возвращает New(nullptr)
```

<a id="sym-1890857"></a>

## google::protobuf::MessageLite::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 549 · prototype

```
MessageLite * google::protobuf::MessageLite::New(Arena * arena) const
```

Комментарий исходника

```
Construct a new instance on the arena. Ownership is passed to the caller
if arena is a nullptr.
```

<a id="sym-1890858"></a>

## google::protobuf::MessageLite::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 556 · function

```
Arena * google::protobuf::MessageLite::GetArena() const
```

Возвращает результат _internal_metadata_.arena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает _internal_metadata_.arena()
```

<a id="sym-1890859"></a>

## google::protobuf::MessageLite::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 563 · function

```
void google::protobuf::MessageLite::Clear()
```

AST с фрагментами · строки 563–563

```
563 Вызывает (this->*_class_data_->clear)()
```

<a id="sym-1890860"></a>

## google::protobuf::MessageLite::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 565 · prototype

```
void google::protobuf::MessageLite::Clear()
```

[Разбор связанной реализации](symbols-1891.md#sym-1890859)

<a id="sym-1890861"></a>

## google::protobuf::MessageLite::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 569 · prototype

```
bool google::protobuf::MessageLite::IsInitialized() const
```

Комментарий исходника

```
Quickly check if all required fields have values set.
```

<a id="sym-1890862"></a>

## google::protobuf::MessageLite::InitializationErrorString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 574 · prototype

```
std::string google::protobuf::MessageLite::InitializationErrorString() const
```

Комментарий исходника

```
This is not implemented for Lite messages -- it just returns "(cannot
determine missing fields for lite message)".  However, it is implemented
for full messages.  See message.h.
```

<a id="sym-1890863"></a>

## google::protobuf::MessageLite::CheckTypeAndMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 578 · prototype

```
void google::protobuf::MessageLite::CheckTypeAndMergeFrom(const MessageLite & other)
```

Комментарий исходника

```
If |other| is the exact same class as this, calls MergeFrom(). Otherwise,
results are undefined (probably crash).
```

<a id="sym-1890864"></a>

## google::protobuf::MessageLite::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 589 · prototype

```
std::string google::protobuf::MessageLite::DebugString() const
```

Комментарий исходника

```
These methods return a human-readable summary of the message. Note that
since the MessageLite interface does not support reflection, there is very
little information that these methods can provide. They are shadowed by
methods of the same name on the Message interface which provide much more
information. The methods here are intended primarily to facilitate code
reuse for logic that needs to interoperate with both full and lite protos.

The format of the returned string is subject to change, so please do not
assume it will remain stable over time.
```

<a id="sym-1890865"></a>

## google::protobuf::MessageLite::ShortDebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 590 · function

```
std::string google::protobuf::MessageLite::ShortDebugString() const
```

Возвращает результат DebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает DebugString()
```

<a id="sym-1890866"></a>

## google::protobuf::MessageLite::Utf8DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 593 · function

```
std::string google::protobuf::MessageLite::Utf8DebugString() const
```

Возвращает результат DebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает DebugString()
```

<a id="sym-1890867"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 598 · function

```
void google::protobuf::AbslStringify(Sink & sink,const google::protobuf::MessageLite & msg)
```

AST · строки 598–600

```
599 Вызывает sink.Append(msg.DebugString())
```

<a id="sym-1890868"></a>

## google::protobuf::MessageLite::ParseFromCodedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 612 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Fill the message with a protocol buffer parsed from the given input
stream. Returns false on a read error or if the input is in the wrong
format.  A successful return does not indicate the entire input is
consumed, ensure you call ConsumedEntireMessage() to check that if
applicable.
```

<a id="sym-1890869"></a>

## google::protobuf::MessageLite::ParsePartialFromCodedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 616 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Like ParseFromCodedStream(), but accepts messages that are missing
required fields.
```

<a id="sym-1890870"></a>

## google::protobuf::MessageLite::ParseFromZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 620 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromZeroCopyStream(io::ZeroCopyInputStream * input)
```

Комментарий исходника

```
Read a protocol buffer from the given zero-copy input stream.  If
successful, the entire input will be consumed.
```

<a id="sym-1890871"></a>

## google::protobuf::MessageLite::ParsePartialFromZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 624 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromZeroCopyStream(io::ZeroCopyInputStream * input)
```

Комментарий исходника

```
Like ParseFromZeroCopyStream(), but accepts messages that are missing
required fields.
```

<a id="sym-1890872"></a>

## google::protobuf::MessageLite::ParseFromFileDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 628 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromFileDescriptor(int file_descriptor)
```

Комментарий исходника

```
Parse a protocol buffer from a file descriptor.  If successful, the entire
input will be consumed.
```

<a id="sym-1890873"></a>

## google::protobuf::MessageLite::ParsePartialFromFileDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 632 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromFileDescriptor(int file_descriptor)
```

Комментарий исходника

```
Like ParseFromFileDescriptor(), but accepts messages that are missing
required fields.
```

<a id="sym-1890874"></a>

## google::protobuf::MessageLite::ParseFromIstream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 636 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromIstream(std::istream * input)
```

Комментарий исходника

```
Parse a protocol buffer from a C++ istream.  If successful, the entire
input will be consumed.
```

<a id="sym-1890875"></a>

## google::protobuf::MessageLite::ParsePartialFromIstream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 639 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromIstream(std::istream * input)
```

Комментарий исходника

```
Like ParseFromIstream(), but accepts messages that are missing
required fields.
```

<a id="sym-1890876"></a>

## google::protobuf::MessageLite::MergePartialFromBoundedZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 644 · prototype

```
bool google::protobuf::MessageLite::MergePartialFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Комментарий исходника

```
Read a protocol buffer from the given zero-copy input stream, expecting
the message to be exactly "size" bytes long.  If successful, exactly
this many bytes will have been consumed from the input.
```

<a id="sym-1890877"></a>

## google::protobuf::MessageLite::MergeFromBoundedZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 648 · prototype

```
bool google::protobuf::MessageLite::MergeFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Комментарий исходника

```
Like ParseFromBoundedZeroCopyStream(), but accepts messages that are
missing required fields.
```

<a id="sym-1890878"></a>

## google::protobuf::MessageLite::ParseFromBoundedZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 649 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890879"></a>

## google::protobuf::MessageLite::ParsePartialFromBoundedZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 653 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Комментарий исходника

```
Like ParseFromBoundedZeroCopyStream(), but accepts messages that are
missing required fields.
```

<a id="sym-1890880"></a>

## google::protobuf::MessageLite::ParseFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 661 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromString(absl::string_view data)
```

Употребления имени в той же области · [строка 779](symbols-1891.md#sym-1890914)

Комментарий исходника

```
Parses a protocol buffer contained in a string or Cord. Returns true on
success. This function takes a string in the (non-human-readable) binary
wire format, matching the encoding output by
MessageLite::SerializeToString(). If you'd like to convert a human-readable
string into a protocol buffer object, see
google::protobuf::TextFormat::ParseFromString().
```

<a id="sym-1890881"></a>

## google::protobuf::MessageLite::ParseFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 662 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromString(const absl::Cord & data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 779](symbols-1891.md#sym-1890914)

<a id="sym-1890882"></a>

## google::protobuf::MessageLite::ParsePartialFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 665 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromString(absl::string_view data)
```

Употребления имени в той же области · [строка 786](symbols-1891.md#sym-1890915)

Комментарий исходника

```
Like ParseFromString(), but accepts messages that are missing
required fields.
```

<a id="sym-1890883"></a>

## google::protobuf::MessageLite::ParsePartialFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 667 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromString(const absl::Cord & data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 786](symbols-1891.md#sym-1890915)

<a id="sym-1890884"></a>

## google::protobuf::MessageLite::ParseFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 670 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromArray(const void * data,int size)
```

Комментарий исходника

```
Parse a protocol buffer contained in an array of bytes.
```

<a id="sym-1890885"></a>

## google::protobuf::MessageLite::ParsePartialFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 673 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromArray(const void * data,int size)
```

Комментарий исходника

```
Like ParseFromArray(), but accepts messages that are missing
required fields.
```

<a id="sym-1890886"></a>

## google::protobuf::MessageLite::MergeFromCodedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 688 · prototype

```
bool google::protobuf::MessageLite::MergeFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Reads a protocol buffer from the stream and merges it into this
Message.  Singular fields read from the what is
already in the Message and repeated fields are appended to those
already present.

It is the responsibility of the caller to call input->LastTagWas()
(for groups) or input->ConsumedEntireMessage() (for non-groups) after
this returns to verify that the message's end was delimited correctly.

ParseFromCodedStream() is implemented as Clear() followed by
MergeFromCodedStream().
```

<a id="sym-1890887"></a>

## google::protobuf::MessageLite::MergePartialFromCodedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 695 · prototype

```
bool google::protobuf::MessageLite::MergePartialFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Like MergeFromCodedStream(), but succeeds even if required fields are
missing in the input.

MergeFromCodedStream() is just implemented as MergePartialFromCodedStream()
followed by IsInitialized().
```

<a id="sym-1890888"></a>

## google::protobuf::MessageLite::MergeFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 698 · prototype

```
bool google::protobuf::MessageLite::MergeFromString(absl::string_view data)
```

Употребления имени в той же области · [строка 768](symbols-1891.md#sym-1890912)

Комментарий исходника

```
Merge a protocol buffer contained in a string.
```

<a id="sym-1890889"></a>

## google::protobuf::MessageLite::MergeFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 699 · prototype

```
bool google::protobuf::MessageLite::MergeFromString(const absl::Cord & data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 768](symbols-1891.md#sym-1890912)

<a id="sym-1890890"></a>

## google::protobuf::MessageLite::MergePartialFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 703 · prototype

```
bool google::protobuf::MessageLite::MergePartialFromString(absl::string_view data)
```

Употребления имени в той же области · [строка 774](symbols-1891.md#sym-1890913)

Комментарий исходника

```
Like MergeFromString(), but accepts messages that are missing required
fields.
```

<a id="sym-1890891"></a>

## google::protobuf::MessageLite::MergePartialFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 704 · prototype

```
bool google::protobuf::MessageLite::MergePartialFromString(const absl::Cord & data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 774](symbols-1891.md#sym-1890913)

<a id="sym-1890892"></a>

## google::protobuf::MessageLite::SerializeToCodedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 714 · prototype

```
bool google::protobuf::MessageLite::SerializeToCodedStream(io::CodedOutputStream * output) const
```

Комментарий исходника

```
Write a protocol buffer of this message to the given output.  Returns
false on a write error.  If the message is missing required fields,
this may ABSL_CHECK-fail.
```

<a id="sym-1890893"></a>

## google::protobuf::MessageLite::SerializePartialToCodedStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 716 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToCodedStream(io::CodedOutputStream * output) const
```

Комментарий исходника

```
Like SerializeToCodedStream(), but allows missing required fields.
```

<a id="sym-1890894"></a>

## google::protobuf::MessageLite::SerializeToZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 719 · prototype

```
bool google::protobuf::MessageLite::SerializeToZeroCopyStream(io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Write the message to the given zero-copy output stream.  All required
fields must be set.
```

<a id="sym-1890895"></a>

## google::protobuf::MessageLite::SerializePartialToZeroCopyStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 721 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToZeroCopyStream(io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Like SerializeToZeroCopyStream(), but allows missing required fields.
```

<a id="sym-1890896"></a>

## google::protobuf::MessageLite::SerializeToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 724 · prototype

```
bool google::protobuf::MessageLite::SerializeToString(std::string * output) const
```

Комментарий исходника

```
Serialize the message and store it in the given string.  All required
fields must be set.
```

<a id="sym-1890897"></a>

## google::protobuf::MessageLite::SerializeToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 727 · prototype

```
bool google::protobuf::MessageLite::SerializeToString(absl::Cord * output) const
```

Комментарий исходника

```
Serialize the message and store it in the given Cord.  All required
fields must be set.
```

<a id="sym-1890898"></a>

## google::protobuf::MessageLite::SerializePartialToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 729 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToString(std::string * output) const
```

Употребления имени в той же области · [строка 798](symbols-1891.md#sym-1890917)

Комментарий исходника

```
Like SerializeToString(), but allows missing required fields.
```

<a id="sym-1890899"></a>

## google::protobuf::MessageLite::SerializePartialToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 730 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToString(absl::Cord * output) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 798](symbols-1891.md#sym-1890917)

<a id="sym-1890900"></a>

## google::protobuf::MessageLite::SerializeToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 733 · prototype

```
bool google::protobuf::MessageLite::SerializeToArray(void * data,int size) const
```

Комментарий исходника

```
Serialize the message and store it in the given byte array.  All required
fields must be set.
```

<a id="sym-1890901"></a>

## google::protobuf::MessageLite::SerializePartialToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 735 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToArray(void * data,int size) const
```

Комментарий исходника

```
Like SerializeToArray(), but allows missing required fields.
```

<a id="sym-1890902"></a>

## google::protobuf::MessageLite::SerializeAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 743 · prototype

```
std::string google::protobuf::MessageLite::SerializeAsString() const
```

Комментарий исходника

```
Make a string encoding the message. Is equivalent to calling
SerializeToString() on a string and using that.  Returns the empty
string if SerializeToString() would have returned an error.
Note: If you intend to generate many such strings, you may
reduce heap fragmentation by instead re-using the same string
object with calls to SerializeToString().
```

<a id="sym-1890903"></a>

## google::protobuf::MessageLite::SerializePartialAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 745 · prototype

```
std::string google::protobuf::MessageLite::SerializePartialAsString() const
```

Комментарий исходника

```
Like SerializeAsString(), but allows missing required fields.
```

<a id="sym-1890904"></a>

## google::protobuf::MessageLite::SerializeToFileDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 749 · prototype

```
bool google::protobuf::MessageLite::SerializeToFileDescriptor(int file_descriptor) const
```

Комментарий исходника

```
Serialize the message and write it to the given file descriptor.  All
required fields must be set.
```

<a id="sym-1890905"></a>

## google::protobuf::MessageLite::SerializePartialToFileDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 751 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToFileDescriptor(int file_descriptor) const
```

Комментарий исходника

```
Like SerializeToFileDescriptor(), but allows missing required fields.
```

<a id="sym-1890906"></a>

## google::protobuf::MessageLite::SerializeToOstream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 754 · prototype

```
bool google::protobuf::MessageLite::SerializeToOstream(std::ostream * output) const
```

Комментарий исходника

```
Serialize the message and write it to the given C++ ostream.  All
required fields must be set.
```

<a id="sym-1890907"></a>

## google::protobuf::MessageLite::SerializePartialToOstream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 756 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToOstream(std::ostream * output) const
```

Комментарий исходника

```
Like SerializeToOstream(), but allows missing required fields.
```

<a id="sym-1890908"></a>

## google::protobuf::MessageLite::AppendToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 760 · prototype

```
bool google::protobuf::MessageLite::AppendToString(std::string * output) const
```

Употребления имени в той же области · [строка 811](symbols-1891.md#sym-1890920)

Комментарий исходника

```
Like SerializeToString(), but appends to the data to the string's
existing contents.  All required fields must be set.
```

<a id="sym-1890909"></a>

## google::protobuf::MessageLite::AppendToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 761 · prototype

```
bool google::protobuf::MessageLite::AppendToString(absl::Cord * output) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 811](symbols-1891.md#sym-1890920)

<a id="sym-1890910"></a>

## google::protobuf::MessageLite::AppendPartialToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 763 · prototype

```
bool google::protobuf::MessageLite::AppendPartialToString(std::string * output) const
```

Употребления имени в той же области · [строка 816](symbols-1891.md#sym-1890921)

Комментарий исходника

```
Like AppendToString(), but allows missing required fields.
```

<a id="sym-1890911"></a>

## google::protobuf::MessageLite::AppendPartialToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 764 · prototype

```
bool google::protobuf::MessageLite::AppendPartialToString(absl::Cord * output) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 816](symbols-1891.md#sym-1890921)

<a id="sym-1890912"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 767 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат MergeFromString с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 767–769

```
768 Возвращает MergeFromString(data)
```

<a id="sym-1890913"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 772 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат MergePartialFromString с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 772–775

```
774 Возвращает MergePartialFromString(data)
```

<a id="sym-1890914"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 777 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат ParseFromString с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 777–780

```
779 Возвращает ParseFromString(data)
```

<a id="sym-1890915"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 783 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат ParsePartialFromString с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 783–787

```
786 Возвращает ParsePartialFromString(data)
```

<a id="sym-1890916"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 791 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат SerializeToString с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 791–794

```
793 Возвращает SerializeToString(output)
```

<a id="sym-1890917"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 796 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат SerializePartialToString с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 796–799

```
798 Возвращает SerializePartialToString(output)
```

<a id="sym-1890918"></a>

## google::protobuf::MessageLite::SerializeAsCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 804 · prototype

```
absl::Cord google::protobuf::MessageLite::SerializeAsCord() const
```

Комментарий исходника

```
Make a Cord encoding the message. Is equivalent to calling
SerializeToCord() on a Cord and using that.  Returns an empty
Cord if SerializeToCord() would have returned an error.
```

<a id="sym-1890919"></a>

## google::protobuf::MessageLite::SerializePartialAsCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 806 · prototype

```
absl::Cord google::protobuf::MessageLite::SerializePartialAsCord() const
```

Комментарий исходника

```
Like SerializeAsCord(), but allows missing required fields.
```

<a id="sym-1890920"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 810 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат AppendToString с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 810–812

```
811 Возвращает AppendToString(output)
```

<a id="sym-1890921"></a>

## google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 814 · function

```
google::protobuf::MessageLite::PROTOBUF_DEPRECATE_AND_INLINE()
```

Возвращает результат AppendPartialToString с аргументами output. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 814–817

```
816 Возвращает AppendPartialToString(output)
```

<a id="sym-1890922"></a>

## google::protobuf::MessageLite::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 825 · function

```
size_t google::protobuf::MessageLite::ByteSizeLong() const
```

Возвращает результат _class_data_->byte_size_long с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–825

```
825 Возвращает _class_data_->byte_size_long(*this)
```

<a id="sym-1890923"></a>

## google::protobuf::MessageLite::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 827 · prototype

```
size_t google::protobuf::MessageLite::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890922)

<a id="sym-1890924"></a>

## google::protobuf::MessageLite::ByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 831 · function

```
int google::protobuf::MessageLite::ByteSize() const
```

AST · строки 831–833

```
832 Возвращает internal::ToIntSize(ByteSizeLong())
```

<a id="sym-1890925"></a>

## google::protobuf::MessageLite::SerializeWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 838 · function

```
void google::protobuf::MessageLite::SerializeWithCachedSizes(io::CodedOutputStream * output) const
```

AST · строки 838–840

```
839 Вызывает output->SetCur(_InternalSerialize(output->Cur(), output->EpsCopy()))
```

<a id="sym-1890926"></a>

## google::protobuf::MessageLite::SerializeWithCachedSizesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 852 · prototype

```
uint8_t * google::protobuf::MessageLite::SerializeWithCachedSizesToArray(uint8_t * target) const
```

Комментарий исходника

```
Like SerializeWithCachedSizes, but writes directly to *target, returning
a pointer to the byte immediately after the last byte written.  "target"
must point at a byte array of at least ByteSize() bytes.  Whether to use
deterministic serialization, e.g., maps in sorted order, is determined by
CodedOutputStream::IsDefaultSerializationDeterministic().
```

<a id="sym-1890927"></a>

## google::protobuf::MessageLite::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 868 · function

```
int google::protobuf::MessageLite::GetCachedSize() const
```

AST · строки 868–868

```
868 Возвращает AccessCachedSize().Get()
```

<a id="sym-1890928"></a>

## google::protobuf::MessageLite::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 870 · prototype

```
int google::protobuf::MessageLite::GetCachedSize() const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890927)

<a id="sym-1890929"></a>

## google::protobuf::MessageLite::_InternalParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 873 · prototype

```
const char * google::protobuf::MessageLite::_InternalParse(const char * ptr,internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890930"></a>

## google::protobuf::MessageLite::OnDemandRegisterArenaDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 875 · prototype

```
void google::protobuf::MessageLite::OnDemandRegisterArenaDtor(Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890931"></a>

## google::protobuf::MessageLite::internal_visibility

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 879 · function

```
internal::InternalVisibility google::protobuf::MessageLite::internal_visibility()
```

AST · строки 879–881

```
880 Возвращает internal::InternalVisibility{}
```

<a id="sym-1890932"></a>

## google::protobuf::MessageLite::DefaultConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 884 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::MessageLite::DefaultConstruct(Arena * arena)
```

AST · строки 884–886

```
885 Возвращает static_cast<T*>(Arena::DefaultConstruct<T>(arena))
```

<a id="sym-1890933"></a>

## google::protobuf::MessageLite::NewImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 889 · function

```
void * google::protobuf::MessageLite::NewImpl(const void *,void * mem,Arena * arena)
```

AST · строки 889–891

```
890 Возвращает ::new (mem) T(arena)
```

<a id="sym-1890934"></a>

## google::protobuf::MessageLite::GetNewImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 893 · function

```
internal::MessageCreator google::protobuf::MessageLite::GetNewImpl()
```

AST файла с фрагментами · строки 893–1534

```
894 Ветка препроцессора — #if defined(__cpp_if_constexpr)
895   Если (internal::EnableCustomNewFor<T>())
896     Операция — #else
898     Если (internal::EnableCustomNewFor<T>())
899       Операция — #endif
900       Возвращает T::InternalNewImpl_()
901     Иначе
902       Возвращает internal::MessageCreator(&T::PlacementNew_, sizeof(T), alignof(T))
906   Ветка препроцессора — #if defined(PROTOBUF_CUSTOM_VTABLE)
907     Операция — template <typename T> static constexpr auto GetClearImpl() { return static_cast<void (MessageLite::*)()>(&T::Clear); }
911     Ветка препроцессора — #else // PROTOBUF_CUSTOM_VTABLE
914       Операция — template <typename T> using GetClearImpl = std::nullptr_t;
918   Операция — template <typename T> PROTOBUF_ALWAYS_INLINE static T* CopyConstruct(Arena* arena, const T& from) { return static_cast<T*>(Arena::CopyConstruct<T>(arena, &from)); }
924   Объявляет — static MessageLite* CopyConstruct(Arena* arena, const MessageLite& from);
926   Вложенное определение — PROTOBUF_ALWAYS_INLINE static Message* CopyConstruct(Arena* arena,
932   Вложенное определение — const internal::TcParseTableBase* GetTcParseTable() const {
945   Ветка препроцессора — #if defined(PROTOBUF_CUSTOM_VTABLE)
946     Вложенное определение — explicit constexpr MessageLite(const internal::ClassData* data)
948     Вложенное определение — explicit MessageLite(Arena* arena, const internal::ClassData* data)
950     Ветка препроцессора — #else // PROTOBUF_CUSTOM_VTABLE
951       Вложенное определение — constexpr MessageLite() {}
952       Вложенное определение — explicit MessageLite(Arena* arena) : _internal_metadata_(arena) {}
953       Вложенное определение — explicit constexpr MessageLite(const internal::ClassData*) {}
954       Вложенное определение — explicit MessageLite(Arena* arena, const internal::ClassData*)
965   Ветка препроцессора — #if defined(PROTOBUF_CUSTOM_VTABLE)
966     Вложенное определение — const internal::ClassData* GetClassData() const {
970     Ветка препроцессора — #else // PROTOBUF_CUSTOM_VTABLE
971       Объявляет — virtual const internal::ClassData* GetClassData() const = 0;
974   Объявляет — internal::InternalMetadata _internal_metadata_;
975   Ветка препроцессора — #if defined(PROTOBUF_CUSTOM_VTABLE)
976     Объявляет — const internal::ClassData* _class_data_;
981   Вложенное определение — const internal::CachedSize& AccessCachedSize() const {
987   Операция — public: enum ParseFlags { // Merge vs. Parse: // Merge: overwrites scalar fields but appends to repeated fields in the // destination; other fields in the destination remain untouched. // Parse: clears all fields in the destination before calling Merge. kMerge = 0, kParse = 1, // Default behaviour vs. Partial: // Default: a missing required field is deemed as parsing failure. // Partial: parse or merge will not give an error if input is missing // required fields. kMergePartial = 2, kParsePartial = 3, // Default behaviour vs. Aliasing: // Default: when merging, pointer is followed and expanded (deep-copy). // Aliasing: when merging, the destination message is allowed to retain // pointers to the original structure (shallow-copy). This mostly // is intended for use with STRING_PIECE. // NOTE: STRING_PIECE is not recommended for new usage. Prefer Cords. kMergeWithAliasing = 4, kParseWithAliasing = 5, kMergePartialWithAliasing = 6, kParsePartialWithAliasing = 7 };
1013   Операция — template <ParseFlags flags, typename T> bool ParseFrom(const T& input);
1018   Ветка препроцессора — #if defined(PROTOBUF_CUSTOM_VTABLE)
1019     Вложенное определение — uint8_t* _InternalSerialize(uint8_t* ptr,
1023     Ветка препроцессора — #else // PROTOBUF_CUSTOM_VTABLE
1024       Объявляет — virtual uint8_t* _InternalSerialize( uint8_t* ptr, io::EpsCopyOutputStream* stream) const = 0;
1029   Вложенное определение — bool IsInitializedWithErrors() const {
1035   Ветка препроцессора — #if defined(PROTOBUF_CUSTOM_VTABLE)
1036     Вложенное определение — void operator delete(MessageLite* msg, std::destroying_delete_t) {
1041   Операция — private: friend class FastReflectionMessageMutator;
1043   Объявляет — friend class AssignDescriptorsHelper;
1044   Объявляет — friend class FastReflectionStringSetter;
1045   Объявляет — friend class Message;
1046   Объявляет — friend class Reflection;
1047   Объявляет — friend class TypeId;
1048   Объявляет — friend class compiler::cpp::MessageTableTester;
1049   Объявляет — friend class internal::DescriptorPoolExtensionFinder;
1050   Объявляет — friend class internal::ExtensionSet;
1051   Объявляет — friend class internal::LazyField;
1052   Объявляет — friend class internal::SwapFieldHelper;
1053   Объявляет — friend class internal::TcParser;
1054   Объявляет — friend struct internal::TcParseTableBase;
1055   Объявляет — friend class internal::UntypedMapBase;
1056   Объявляет — friend class internal::WeakFieldMap;
1057   Объявляет — friend class internal::WireFormatLite;
1058   Объявляет — friend class internal::RustMapHelper;
1059   Объявляет — friend class internal::v2::TableDriven;
1060   Объявляет — friend internal::MessageCreator;
1062   Операция — template <typename Type> friend class Arena::InternalHelper;
1065   Объявляет — friend auto internal::GetClassData(const MessageLite& msg);
1067   Объявляет — void LogInitializationErrorMessage() const;
1069   Объявляет — bool MergeFromImpl(io::CodedInputStream* input, ParseFlags parse_flags);
1072   Объявляет — void DestroyInstance();
1075   Объявляет — void DeleteInstance();
1079   Операция — template <typename T> static uint32_t GetOneofCaseOffsetForTesting() { return offsetof(T, _impl_._oneof_case_); }
1083   Фрагмент с неоднозначным синтаксисом — }
1083   Операция — ;
1097   Операция — class TypeId { public: static TypeId Get(const MessageLite& msg) { return TypeId(msg.GetClassData()); } template <typename T> static TypeId Get() { return TypeId(internal::MessageTraits<T>::class_data()); } // Name of the message type. // Equivalent to `.GetTypeName()` on the message. absl::string_view name() const; friend constexpr bool operator==(TypeId a, TypeId b) { return a.data_ == b.data_; } friend constexpr bool operator!=(TypeId a, TypeId b) { return !(a == b); } friend constexpr bool operator<(TypeId a, TypeId b) { return a.data_ < b.data_; } friend constexpr bool operator>(TypeId a, TypeId b) { return a.data_ > b.data_; } friend constexpr bool operator<=(TypeId a, TypeId b) { return a.data_ <= b.data_; } friend constexpr bool operator>=(TypeId a, TypeId b) { return a.data_ >= b.data_; } #if defined(__cpp_impl_three_way_comparison) && \ __cpp_impl_three_way_comparison >= 201907L friend constexpr auto operator<=>(TypeId a, TypeId b) { return a.data_ <=> b.data_; } #endif template <typename H> friend H AbslHashValue(H state, TypeId id) { return H::combine(std::move(state), id.data_); } private: constexpr explicit TypeId(const internal::ClassData* data) : data_(data) {} const internal::ClassData* data_; }
1147   Операция — namespace internal { inline auto GetClassData(const MessageLite& msg) { return msg.GetClassData(); } template <bool alias> bool MergeFromImpl(absl::string_view input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE bool MergeFromImpl<false>( absl::string_view input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE bool MergeFromImpl<true>( absl::string_view input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); template <bool alias> bool MergeFromImpl(io::ZeroCopyInputStream* input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE bool MergeFromImpl<false>( io::ZeroCopyInputStream* input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE bool MergeFromImpl<true>( io::ZeroCopyInputStream* input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); struct BoundedZCIS { io::ZeroCopyInputStream* zcis; int limit; }; template <bool alias> bool MergeFromImpl(BoundedZCIS input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE bool MergeFromImpl<false>( BoundedZCIS input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE bool MergeFromImpl<true>( BoundedZCIS input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags); template <typename T> struct SourceWrapper; template <bool alias, typename T> bool MergeFromImpl(const SourceWrapper<T>& input, MessageLite* msg, const internal::TcParseTableBase* tc_table, MessageLite::ParseFlags parse_flags) { return input.template MergeInto<alias>(msg, tc_table, parse_flags); } }
1207   Операция — template <MessageLite::ParseFlags flags, typename T> bool MessageLite::ParseFrom(const T& input) { if (flags & kParse) Clear(); constexpr bool alias = (flags & kMergeWithAliasing) != 0; const internal::TcParseTableBase* tc_table; PROTOBUF_ALWAYS_INLINE_CALL tc_table = GetTcParseTable(); return internal::MergeFromImpl<alias>(input, this, tc_table, flags); }
1234   Объявляет — PROTOBUF_EXPORT void ShutdownProtobufLibrary();
1236   Операция — namespace internal { // Register a function to be called when ShutdownProtocolBuffers() is called. PROTOBUF_EXPORT void OnShutdown(void (*func)()); // Run an arbitrary function on an arg PROTOBUF_EXPORT void OnShutdownRun(void (*f)(const void*), const void* arg); template <typename T> T* OnShutdownDelete(T* p) { OnShutdownRun([](const void* pp) { delete static_cast<const T*>(pp); }, p); return p; } template <bool test_call, typename MessageLite> PROTOBUF_ALWAYS_INLINE MessageLite* MessageCreator::PlacementNew( const MessageLite* prototype_for_func, const MessageLite* prototype_for_copy, void* mem, Arena* arena) const { ABSL_DCHECK_EQ(reinterpret_cast<uintptr_t>(mem) % alignment_, 0u); const Tag as_tag = tag(); // When the feature is not enabled we skip the `as_tag` check since it is // unnecessary. Except for testing, where we want to test the copy logic even // when we can't use it for real messages.
  constexpr bool kMustBeFunc = !test_call && !internal::EnableCustomNew();
  static_assert(kFunc < 0 && !(kZeroInit < 0) && !(kMemcpy < 0),
                "Only kFunc must be the only negative value");
  if (ABSL_PREDICT_FALSE(kMustBeFunc || as_tag < 0)) {
    PROTOBUF_DEBUG_COUNTER("MessageCreator.Func").Inc();
    return static_cast<MessageLite*>(func_(prototype_for_func, mem, arena));
  }

  char* dst = static_cast<char*>(mem);
  const size_t size = allocation_size_;
  const char* src = reinterpret_cast<const char*>(prototype_for_copy);

  // These are a bit more efficient than calling normal memset/memcpy because:
  //  - We know the minimum size is 16. We have a fallback for when it is not.
  //  - We can "underflow" the buffer because those are the MessageLite bytes
  //    we will set later.
  if (as_tag == kZeroInit) {
    // Make sure the input is really all zeros.
    ABSL_DCHECK(std::all_of(src + sizeof(MessageLite), src + size,
                            [](auto c) { return c == 0; }));

    if (sizeof(MessageLite) != 16) {
      memset(dst, 0, size);
    } else if (size <= 32) {
      memset(dst + size - 16, 0, 16);
    } else if (size <= 64) {
      memset(dst + 16, 0, 16);
      memset(dst + size - 32, 0, 32);
    } else {
      for (size_t offset = 16; offset + 64 < size; offset += 64) {
        absl::PrefetchToLocalCacheForWrite(dst + offset + 64);
        memset(dst + offset, 0, 64);
      }
      memset(dst + size - 64, 0, 64);
    }
  } else {
    ABSL_DCHECK_EQ(+as_tag, +kMemcpy);

    if (sizeof(MessageLite) != 16) {
      memcpy(dst, src, size);
    } else if (size <= 32) {
      memcpy(dst + size - 16, src + size - 16, 16);
    } else if (size <= 64) {
      memcpy(dst + 16, src + 16, 16);
      memcpy(dst + size - 32, src + size - 32, 32);
    } else {
      for (size_t offset = 16; offset + 64 < size; offset += 64) {
        absl::PrefetchToLocalCache(src + offset + 64);
        absl::PrefetchToLocalCacheForWrite(dst + offset + 64);
        memcpy(dst + offset, src + offset, 64);
      }
      memcpy(dst + size - 64, src + size - 64, 64);
    }
  }

  if (arena_bits() != 0) {
    if (as_tag == kZeroInit) {
      PROTOBUF_DEBUG_COUNTER("MessageCreator.ZeroArena").Inc();
    } else {
      PROTOBUF_DEBUG_COUNTER("MessageCreator.McpyArena").Inc();
    }
  } else {
    if (as_tag == kZeroInit) {
      PROTOBUF_DEBUG_COUNTER("MessageCreator.Zero").Inc();
    } else {
      PROTOBUF_DEBUG_COUNTER("MessageCreator.Mcpy").Inc();
    }
  }

  if (internal::PerformDebugChecks() || arena != nullptr) {
    if (uintptr_t offsets = arena_bits()) {
      do {
        const size_t offset = absl::countr_zero(offsets) * sizeof(Arena*);
        ABSL_DCHECK_LE(offset + sizeof(Arena*), size);
        // Verify we are overwriting a null pointer. If we are not, there is a
        // bug somewhere.
        ABSL_DCHECK_EQ(*reinterpret_cast<Arena**>(dst + offset), nullptr);
        memcpy(dst + offset, &arena, sizeof(arena));
        offsets &= offsets - 1;
      } while (offsets != 0);
    }
  }

  // The second memcpy overwrites part of the first, but the compiler should
  // avoid the double-write. It's easier than trying to avoid the overlap. memcpy(dst, static_cast<const void*>(prototype_for_copy), sizeof(MessageLite)); memcpy(dst + PROTOBUF_FIELD_OFFSET(MessageLite, _internal_metadata_), &arena, sizeof(arena)); return Launder(reinterpret_cast<MessageLite*>(mem)); } template <bool test_call, typename MessageLite> PROTOBUF_ALWAYS_INLINE MessageLite* MessageCreator::New( const MessageLite* prototype_for_func, const MessageLite* prototype_for_copy, Arena* arena) const { return PlacementNew<test_call>(prototype_for_func, prototype_for_copy, arena != nullptr ? arena->AllocateAligned(allocation_size_) : ::operator new(allocation_size_), arena); } }
1363   Объявляет — std::string ShortFormat(const MessageLite& message_lite);
1364   Объявляет — std::string Utf8Format(const MessageLite& message_lite);
1382   Операция — template <typename T> const T* DynamicCastMessage(const MessageLite* from) { static_assert(std::is_base_of<MessageLite, T>::value, ""); // We might avoid the call to T::GetClassData() altogether if T were to // expose the class data pointer. if (from == nullptr || TypeId::Get<T>() != TypeId::Get(*from)) { return nullptr; } return static_cast<const T*>(from); }
1395   Операция — template <typename T> T* DynamicCastMessage(MessageLite* from) { return const_cast<T*>( DynamicCastMessage<T>(static_cast<const MessageLite*>(from))); }
1401   Операция — namespace internal { [[noreturn]] PROTOBUF_EXPORT void FailDynamicCast(const MessageLite& from, const MessageLite& to); }
1406   Операция — template <typename T> const T& DynamicCastMessage(const MessageLite& from) { const T* destination_message = DynamicCastMessage<T>(&from); if (ABSL_PREDICT_FALSE(destination_message == nullptr)) { // If exceptions are enabled, throw. // Otherwise, log a fatal error. #if defined(ABSL_HAVE_EXCEPTIONS) throw std::bad_cast(); #endif // Move the logging into an out-of-line function to reduce bloat in the // caller. internal::FailDynamicCast(from, T::default_instance()); } return *destination_message; }
1422   Операция — template <typename T> T& DynamicCastMessage(MessageLite& from) { return const_cast<T&>( DynamicCastMessage<T>(static_cast<const MessageLite&>(from))); }
1428   Операция — template <typename T> const T* DownCastMessage(const MessageLite* from) { internal::StrongReferenceToType<T>(); ABSL_DCHECK(DynamicCastMessage<T>(from) == from) << "Cannot downcast " << from->GetTypeName() << " to " << T::default_instance().GetTypeName(); return static_cast<const T*>(from); }
1437   Операция — template <typename T> T* DownCastMessage(MessageLite* from) { return const_cast<T*>( DownCastMessage<T>(static_cast<const MessageLite*>(from))); }
1443   Операция — template <typename T> const T& DownCastMessage(const MessageLite& from) { return *DownCastMessage<T>(&from); }
1448   Операция — template <typename T> T& DownCastMessage(MessageLite& from) { return *DownCastMessage<T>(&from); }
1453   Операция — template <> inline const MessageLite* DynamicCastMessage(const MessageLite* from) { return from; }
1457   Операция — template <> inline const MessageLite* DownCastMessage(const MessageLite* from) { return from; }
1464   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE() const
1466   Вложенное определение — T* DynamicCastToGenerated(const MessageLite* from) {
1470   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE()
1472   Вложенное определение — T* DynamicCastToGenerated(MessageLite* from) {
1476   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE() const
1478   Вложенное определение — T& DynamicCastToGenerated(const MessageLite& from) {
1482   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE()
1484   Вложенное определение — T& DynamicCastToGenerated(MessageLite& from) {
1488   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE() const
1490   Вложенное определение — T* DownCastToGenerated(const MessageLite* from) {
1494   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE()
1496   Вложенное определение — T* DownCastToGenerated(MessageLite* from) {
1500   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE() const
1502   Вложенное определение — T& DownCastToGenerated(const MessageLite& from) {
1506   Операция — template <typename T> PROTOBUF_DEPRECATE_AND_INLINE()
1508   Вложенное определение — T& DownCastToGenerated(MessageLite& from) {
1513   Операция — template <typename T> std::shared_ptr<T> DynamicCastMessage(std::shared_ptr<MessageLite> ptr) { if (auto* res = DynamicCastMessage<T>(ptr.get())) { // Use aliasing constructor to keep the same control block. return std::shared_ptr<T>(std::move(ptr), res); } else { return nullptr; } }
1523   Операция — template <typename T> std::shared_ptr<const T> DynamicCastMessage( std::shared_ptr<const MessageLite> ptr) { if (auto* res = DynamicCastMessage<T>(ptr.get())) { // Use aliasing constructor to keep the same control block. return std::shared_ptr<const T>(std::move(ptr), res); } else { return nullptr; } }
```

<a id="sym-1890935"></a>

## google::protobuf::MessageLite::GetClearImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 908 · function

```
auto google::protobuf::MessageLite::GetClearImpl()
```

AST с фрагментами · строки 908–910

```
909 Возвращает static_cast<void (MessageLite::*)()>(&T::Clear)
```

<a id="sym-1890936"></a>

## google::protobuf::MessageLite::CopyConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 919 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::MessageLite::CopyConstruct(Arena * arena,const T & from)
```

AST · строки 919–921

```
920 Возвращает static_cast<T*>(Arena::CopyConstruct<T>(arena, &from))
```

<a id="sym-1890937"></a>

## google::protobuf::MessageLite::CopyConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 924 · prototype

```
MessageLite * google::protobuf::MessageLite::CopyConstruct(Arena * arena,const MessageLite & from)
```

Комментарий исходника

```
As above, but for fields that use base class type. Eg foreign weak fields.
```

<a id="sym-1890938"></a>

## google::protobuf::MessageLite::CopyConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 926 · function

```
PROTOBUF_ALWAYS_INLINE Message * google::protobuf::MessageLite::CopyConstruct(Arena * arena,const Message & from)
```

AST · строки 926–930

```
928 Возвращает reinterpret_cast<Message*>( CopyConstruct(arena, reinterpret_cast<const MessageLite&>(from)))
```

<a id="sym-1890939"></a>

## google::protobuf::MessageLite::GetTcParseTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 932 · function

```
const internal::TcParseTableBase * google::protobuf::MessageLite::GetTcParseTable() const
```

AST · строки 932–942

```
933 Объявляет — auto* data = GetClassData();
934 Вызывает ABSL_DCHECK(data != nullptr)
936 Объявляет — auto* tc_table = data->tc_table;
937 Если (ABSL_PREDICT_FALSE(tc_table == nullptr))
938   Вызывает ABSL_DCHECK(!data->is_lite)
939   Возвращает data->full().descriptor_methods->get_tc_table(*this)
941 Возвращает tc_table
```

<a id="sym-1890940"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 946 · function

```
google::protobuf::MessageLite::MessageLite(const internal::ClassData * data)
```

AST · строки 946–947

```
947 Инициализирует — : _class_data_(data)
947 Пустое тело функции.
```

<a id="sym-1890941"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 948 · function

```
google::protobuf::MessageLite::MessageLite(Arena * arena,const internal::ClassData * data)
```

AST · строки 948–949

```
949 Инициализирует — : _internal_metadata_(arena), _class_data_(data)
949 Пустое тело функции.
```

<a id="sym-1890942"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 951 · function

```
google::protobuf::MessageLite::MessageLite()
```

AST · строки 951–951

```
951 Пустое тело функции.
```

<a id="sym-1890943"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 952 · function

```
google::protobuf::MessageLite::MessageLite(Arena * arena)
```

AST · строки 952–952

```
952 Инициализирует — : _internal_metadata_(arena)
952 Пустое тело функции.
```

<a id="sym-1890944"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 953 · function

```
google::protobuf::MessageLite::MessageLite(const internal::ClassData *)
```

AST · строки 953–953

```
953 Пустое тело функции.
```

<a id="sym-1890945"></a>

## google::protobuf::MessageLite::MessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 954 · function

```
google::protobuf::MessageLite::MessageLite(Arena * arena,const internal::ClassData *)
```

AST · строки 954–955

```
955 Инициализирует — : _internal_metadata_(arena)
955 Пустое тело функции.
```

<a id="sym-1890946"></a>

## google::protobuf::MessageLite::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 966 · function

```
const internal::ClassData * google::protobuf::MessageLite::GetClassData() const
```

AST · строки 966–969

```
967 Вызывает ::absl::PrefetchToLocalCache(_class_data_)
968 Возвращает _class_data_
```

<a id="sym-1890947"></a>

## google::protobuf::MessageLite::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 971 · prototype

```
const internal::ClassData * google::protobuf::MessageLite::GetClassData() const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890946)

<a id="sym-1890948"></a>

## google::protobuf::MessageLite::AccessCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 981 · function

```
const internal::CachedSize & google::protobuf::MessageLite::AccessCachedSize() const
```

Границы Ctags · строки 981–985

```
982 Возвращает *reinterpret_cast<const internal::CachedSize*>( reinterpret_cast<const char*>(this) + GetClassData()->cached_size_offset)
```

<a id="sym-1890949"></a>

## google::protobuf::MessageLite::ParseFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1014 · prototype

```
bool google::protobuf::MessageLite::ParseFrom(const T & input)
```

[Разбор связанной реализации](symbols-1891.md#sym-1890982)

<a id="sym-1890950"></a>

## google::protobuf::MessageLite::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1019 · function

```
uint8_t * google::protobuf::MessageLite::_InternalSerialize(uint8_t * ptr,io::EpsCopyOutputStream * stream) const
```

Возвращает результат _class_data_->serialize с аргументами *this, ptr, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает _class_data_->serialize(*this, ptr, stream)
```

<a id="sym-1890951"></a>

## google::protobuf::MessageLite::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1024 · prototype

```
uint8_t * google::protobuf::MessageLite::_InternalSerialize(uint8_t * ptr,io::EpsCopyOutputStream * stream) const
```

[Разбор связанной реализации](symbols-1891.md#sym-1890950)

<a id="sym-1890952"></a>

## google::protobuf::MessageLite::IsInitializedWithErrors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1029 · function

```
bool google::protobuf::MessageLite::IsInitializedWithErrors() const
```

AST · строки 1029–1033

```
1030 Если (IsInitialized())
1030   Возвращает true
1031 Вызывает LogInitializationErrorMessage()
1032 Возвращает false
```

<a id="sym-1890953"></a>

## google::protobuf::MessageLite::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1036 · function

```
void google::protobuf::MessageLite::operator delete(MessageLite * msg,std::destroying_delete_t)
```

Передаёт управление msg->DeleteInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1036–1038

```
1037 Вызывает msg->DeleteInstance()
```

<a id="sym-1890954"></a>

## google::protobuf::MessageLite::LogInitializationErrorMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1067 · prototype

```
void google::protobuf::MessageLite::LogInitializationErrorMessage() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1031](symbols-1891.md#sym-1890952)

<a id="sym-1890955"></a>

## google::protobuf::MessageLite::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1069 · prototype

```
bool google::protobuf::MessageLite::MergeFromImpl(io::CodedInputStream * input,ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890956"></a>

## google::protobuf::MessageLite::DestroyInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1072 · prototype

```
void google::protobuf::MessageLite::DestroyInstance()
```

Комментарий исходника

```
Runs the destructor for this instance.
```

<a id="sym-1890957"></a>

## google::protobuf::MessageLite::DeleteInstance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1075 · prototype

```
void google::protobuf::MessageLite::DeleteInstance()
```

Комментарий исходника

```
Runs the destructor for this instance and deletes the memory via
`operator delete`
```

<a id="sym-1890958"></a>

## google::protobuf::MessageLite::GetOneofCaseOffsetForTesting

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1080 · function

```
uint32_t google::protobuf::MessageLite::GetOneofCaseOffsetForTesting()
```

Возвращает результат offsetof с аргументами T, _impl_._oneof_case_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 1080–1082

```
1081 Возвращает offsetof(T, _impl_._oneof_case_)
```

<a id="sym-1890959"></a>

## google::protobuf::TypeId::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1099 · function

```
TypeId google::protobuf::TypeId::Get(const MessageLite & msg)
```

AST · строки 1099–1101

```
1100 Возвращает TypeId(msg.GetClassData())
```

<a id="sym-1890960"></a>

## google::protobuf::TypeId::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1104 · function

```
TypeId google::protobuf::TypeId::Get()
```

AST · строки 1104–1106

```
1105 Возвращает TypeId(internal::MessageTraits<T>::class_data())
```

<a id="sym-1890961"></a>

## google::protobuf::TypeId::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1110 · prototype

```
absl::string_view google::protobuf::TypeId::name() const
```

Комментарий исходника

```
Name of the message type.
Equivalent to `.GetTypeName()` on the message.
```

<a id="sym-1890962"></a>

## google::protobuf::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1112 · function

```
bool google::protobuf::operator ==(TypeId a,TypeId b)
```

Результат определяет оператор == для левого операнда a.data_ и правого операнда b.data_.

AST · строки 1112–1114

```
1113 Возвращает a.data_ == b.data_
```

<a id="sym-1890963"></a>

## google::protobuf::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1115 · function

```
bool google::protobuf::operator !=(TypeId a,TypeId b)
```

AST · строки 1115–1115

```
1115 Возвращает !(a == b)
```

<a id="sym-1890964"></a>

## google::protobuf::operator <

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1116 · function

```
bool google::protobuf::operator <(TypeId a,TypeId b)
```

Результат определяет оператор < для левого операнда a.data_ и правого операнда b.data_.

AST · строки 1116–1118

```
1117 Возвращает a.data_ < b.data_
```

<a id="sym-1890965"></a>

## google::protobuf::operator >

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1119 · function

```
bool google::protobuf::operator >(TypeId a,TypeId b)
```

Результат определяет оператор > для левого операнда a.data_ и правого операнда b.data_.

AST · строки 1119–1121

```
1120 Возвращает a.data_ > b.data_
```

<a id="sym-1890966"></a>

## google::protobuf::operator <=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1122 · function

```
bool google::protobuf::operator <=(TypeId a,TypeId b)
```

Результат определяет оператор <= для левого операнда a.data_ и правого операнда b.data_.

AST · строки 1122–1124

```
1123 Возвращает a.data_ <= b.data_
```

<a id="sym-1890967"></a>

## google::protobuf::operator >=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1125 · function

```
bool google::protobuf::operator >=(TypeId a,TypeId b)
```

Результат определяет оператор >= для левого операнда a.data_ и правого операнда b.data_.

AST · строки 1125–1127

```
1126 Возвращает a.data_ >= b.data_
```

<a id="sym-1890968"></a>

## google::protobuf::operator <=>

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1131 · function

```
auto google::protobuf::operator <=>(TypeId a,TypeId b)
```

AST · строки 1131–1133

```
1132 Возвращает a.data_ <=> b.data_
```

<a id="sym-1890969"></a>

## google::protobuf::AbslHashValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1137 · function

```
H google::protobuf::AbslHashValue(H state,TypeId id)
```

AST · строки 1137–1139

```
1138 Возвращает H::combine(std::move(state), id.data_)
```

<a id="sym-1890970"></a>

## google::protobuf::TypeId::TypeId

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1142 · function

```
google::protobuf::TypeId::TypeId(const internal::ClassData * data)
```

AST · строки 1142–1142

```
1142 Инициализирует — : data_(data)
1142 Пустое тело функции.
```

<a id="sym-1890971"></a>

## google::protobuf::internal::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1149 · function

```
auto google::protobuf::internal::GetClassData(const MessageLite & msg)
```

Возвращает результат msg.GetClassData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1149–1149

```
1149 Возвращает msg.GetClassData()
```

<a id="sym-1890972"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1152 · prototype

```
bool google::protobuf::internal::MergeFromImpl(absl::string_view input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890973"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1155 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE bool google::protobuf::internal::MergeFromImpl(absl::string_view input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890974"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1159 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE bool google::protobuf::internal::MergeFromImpl(absl::string_view input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890975"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1165 · prototype

```
bool google::protobuf::internal::MergeFromImpl(io::ZeroCopyInputStream * input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890976"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1168 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE bool google::protobuf::internal::MergeFromImpl(io::ZeroCopyInputStream * input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890977"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1172 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE bool google::protobuf::internal::MergeFromImpl(io::ZeroCopyInputStream * input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890978"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1183 · prototype

```
bool google::protobuf::internal::MergeFromImpl(BoundedZCIS input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890979"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1186 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE bool google::protobuf::internal::MergeFromImpl(BoundedZCIS input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890980"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1190 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE bool google::protobuf::internal::MergeFromImpl(BoundedZCIS input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890981"></a>

## google::protobuf::internal::MergeFromImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1199 · function

```
bool google::protobuf::internal::MergeFromImpl(const SourceWrapper<T> & input,MessageLite * msg,const internal::TcParseTableBase * tc_table,MessageLite::ParseFlags parse_flags)
```

AST · строки 1199–1203

```
1202 Возвращает input.template MergeInto<alias>(msg, tc_table, parse_flags)
```

<a id="sym-1890982"></a>

## google::protobuf::MessageLite::ParseFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1208 · function

```
bool google::protobuf::MessageLite::ParseFrom(const T & input)
```

AST · строки 1208–1214

```
1209 Если (flags & kParse)
1209   Вызывает Clear()
1210 Объявляет — constexpr bool alias = (flags & kMergeWithAliasing) != 0;
1211 Объявляет — const internal::TcParseTableBase* tc_table;
1212 Объявляет — PROTOBUF_ALWAYS_INLINE_CALL tc_table = GetTcParseTable();
1213 Возвращает internal::MergeFromImpl<alias>(input, this, tc_table, flags)
```

<a id="sym-1890983"></a>

## google::protobuf::ShutdownProtobufLibrary

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1234 · prototype

```
PROTOBUF_EXPORT void google::protobuf::ShutdownProtobufLibrary()
```

Комментарий исходника

```
Shut down the entire protocol buffers library, deleting all static-duration
objects allocated by the library or by generated .pb.cc files.

There are two reasons you might want to call this:
* You use a draconian definition of "memory leak" in which you expect
every single malloc() to have a corresponding free(), even for objects
which live until program exit.
* You are writing a dynamically-loaded library which needs to clean up
after itself when the library is unloaded.

It is safe to call this multiple times.  However, it is not safe to use
any other part of the protocol buffers library after
ShutdownProtobufLibrary() has been called. Furthermore this call is not
thread safe, user needs to synchronize multiple calls.
```

<a id="sym-1890984"></a>

## google::protobuf::internal::OnShutdown

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1239 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::OnShutdown(void (* func)())
```

Комментарий исходника

```
Register a function to be called when ShutdownProtocolBuffers() is called.
```

<a id="sym-1890985"></a>

## google::protobuf::internal::OnShutdownRun

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1241 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::OnShutdownRun(void (* f)(const void *),const void * arg)
```

Комментарий исходника

```
Run an arbitrary function on an arg
```

<a id="sym-1890986"></a>

## google::protobuf::internal::OnShutdownDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1244 · function

```
T * google::protobuf::internal::OnShutdownDelete(T * p)
```

AST · строки 1244–1247

```
1245 Вызывает OnShutdownRun([](const void* pp) { delete static_cast<const T*>(pp); }, p)
1246 Возвращает p
```

<a id="sym-1890987"></a>

## google::protobuf::internal::OnShutdownDelete::__anonab3420760202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1245 · function

```
google::protobuf::internal::OnShutdownDelete::__anonab3420760202(const void* pp)
```

Лямбда AST · строки 1245–1245

```
1245 Захват лямбды — []
1245 Операция — delete static_cast<const T*>(pp)
```

<a id="sym-1890988"></a>

## google::protobuf::internal::MessageCreator::PlacementNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1250 · function

```
PROTOBUF_ALWAYS_INLINE MessageLite * google::protobuf::internal::MessageCreator::PlacementNew(const MessageLite * prototype_for_func,const MessageLite * prototype_for_copy,void * mem,Arena * arena) const
```

AST · строки 1250–1348

```
1253 Вызывает ABSL_DCHECK_EQ(reinterpret_cast<uintptr_t>(mem) % alignment_, 0u)
1254 Объявляет — const Tag as_tag = tag();
1258 Объявляет — constexpr bool kMustBeFunc = !test_call && !internal::EnableCustomNew();
1259 Операция — static_assert(kFunc < 0 && !(kZeroInit < 0) && !(kMemcpy < 0), "Only kFunc must be the only negative value");
1261 Если (ABSL_PREDICT_FALSE(kMustBeFunc || as_tag < 0))
1262   Вызывает PROTOBUF_DEBUG_COUNTER("MessageCreator.Func").Inc()
1263   Возвращает static_cast<MessageLite*>(func_(prototype_for_func, mem, arena))
1266 Объявляет — char* dst = static_cast<char*>(mem);
1267 Объявляет — const size_t size = allocation_size_;
1268 Объявляет — const char* src = reinterpret_cast<const char*>(prototype_for_copy);
1274 Если (as_tag == kZeroInit)
1276   Вызывает ABSL_DCHECK(std::all_of(src + sizeof(MessageLite), src + size, [](auto c) { return c == 0; }))
1279   Если (sizeof(MessageLite) != 16)
1280     Вызывает memset(dst, 0, size)
1281   Иначе
1281     Если (size <= 32)
1282       Вызывает memset(dst + size - 16, 0, 16)
1283     Иначе
1283       Если (size <= 64)
1284         Вызывает memset(dst + 16, 0, 16)
1285         Вызывает memset(dst + size - 32, 0, 32)
1286       Иначе
1287         Цикл — for (size_t offset = 16; offset + 64 < size; offset += 64)
1288           Вызывает absl::PrefetchToLocalCacheForWrite(dst + offset + 64)
1289           Вызывает memset(dst + offset, 0, 64)
1291         Вызывает memset(dst + size - 64, 0, 64)
1293 Иначе
1294   Вызывает ABSL_DCHECK_EQ(+as_tag, +kMemcpy)
1296   Если (sizeof(MessageLite) != 16)
1297     Вызывает memcpy(dst, src, size)
1298   Иначе
1298     Если (size <= 32)
1299       Вызывает memcpy(dst + size - 16, src + size - 16, 16)
1300     Иначе
1300       Если (size <= 64)
1301         Вызывает memcpy(dst + 16, src + 16, 16)
1302         Вызывает memcpy(dst + size - 32, src + size - 32, 32)
1303       Иначе
1304         Цикл — for (size_t offset = 16; offset + 64 < size; offset += 64)
1305           Вызывает absl::PrefetchToLocalCache(src + offset + 64)
1306           Вызывает absl::PrefetchToLocalCacheForWrite(dst + offset + 64)
1307           Вызывает memcpy(dst + offset, src + offset, 64)
1309         Вызывает memcpy(dst + size - 64, src + size - 64, 64)
1313 Если (arena_bits() != 0)
1314   Если (as_tag == kZeroInit)
1315     Вызывает PROTOBUF_DEBUG_COUNTER("MessageCreator.ZeroArena").Inc()
1316   Иначе
1317     Вызывает PROTOBUF_DEBUG_COUNTER("MessageCreator.McpyArena").Inc()
1319 Иначе
1320   Если (as_tag == kZeroInit)
1321     Вызывает PROTOBUF_DEBUG_COUNTER("MessageCreator.Zero").Inc()
1322   Иначе
1323     Вызывает PROTOBUF_DEBUG_COUNTER("MessageCreator.Mcpy").Inc()
1327 Если (internal::PerformDebugChecks() || arena != nullptr)
1328   Если (uintptr_t offsets = arena_bits())
1329     Тело цикла — do
1330       Объявляет — const size_t offset = absl::countr_zero(offsets) * sizeof(Arena*);
1331       Вызывает ABSL_DCHECK_LE(offset + sizeof(Arena*), size)
1334       Вызывает ABSL_DCHECK_EQ(*reinterpret_cast<Arena**>(dst + offset), nullptr)
1335       Вызывает memcpy(dst + offset, &arena, sizeof(arena))
1336       Обновляет offsets операцией &= с offsets - 1
1329     Условие продолжения — (offsets != 0)
1343 Вызывает memcpy(dst, static_cast<const void*>(prototype_for_copy), sizeof(MessageLite))
1345 Вызывает memcpy(dst + PROTOBUF_FIELD_OFFSET(MessageLite, _internal_metadata_), &arena, sizeof(arena))
1347 Возвращает Launder(reinterpret_cast<MessageLite*>(mem))
```

<a id="sym-1890989"></a>

## google::protobuf::internal::MessageCreator::PlacementNew::__anonab3420760302

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1277 · function

```
google::protobuf::internal::MessageCreator::PlacementNew::__anonab3420760302(auto c)
```

Лямбда AST · строки 1277–1277

```
1277 Захват лямбды — []
1277 Возвращает c == 0
```

<a id="sym-1890990"></a>

## google::protobuf::internal::MessageCreator::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1351 · function

```
PROTOBUF_ALWAYS_INLINE MessageLite * google::protobuf::internal::MessageCreator::New(const MessageLite * prototype_for_func,const MessageLite * prototype_for_copy,Arena * arena) const
```

AST · строки 1351–1359

```
1354 Возвращает PlacementNew<test_call>(prototype_for_func, prototype_for_copy, arena != nullptr ? arena->AllocateAligned(allocation_size_) : ::operator new(allocation_size_), arena)
```

<a id="sym-1890991"></a>

## google::protobuf::ShortFormat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1363 · prototype

```
std::string google::protobuf::ShortFormat(const MessageLite & message_lite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890992"></a>

## google::protobuf::Utf8Format

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1364 · prototype

```
std::string google::protobuf::Utf8Format(const MessageLite & message_lite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890993"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1383 · function

```
const T * google::protobuf::DynamicCastMessage(const MessageLite * from)
```

AST · строки 1383–1393

```
1384 Операция — static_assert(std::is_base_of<MessageLite, T>::value, "");
1388 Если (from == nullptr || TypeId::Get<T>() != TypeId::Get(*from))
1389   Возвращает nullptr
1392 Возвращает static_cast<const T*>(from)
```

<a id="sym-1890994"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1396 · function

```
T * google::protobuf::DynamicCastMessage(MessageLite * from)
```

AST · строки 1396–1399

```
1397 Возвращает const_cast<T*>( DynamicCastMessage<T>(static_cast<const MessageLite*>(from)))
```

<a id="sym-1890995"></a>

## google::protobuf::internal::FailDynamicCast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1402 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::FailDynamicCast(const MessageLite & from,const MessageLite & to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1890996"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1407 · function

```
const T & google::protobuf::DynamicCastMessage(const MessageLite & from)
```

Границы Ctags · строки 1407–1420

```
1408 Объявляет — const T* destination_message = DynamicCastMessage<T>(&from);
1409 Если (ABSL_PREDICT_FALSE(destination_message == nullptr))
1412   Ветка препроцессора — #if defined(ABSL_HAVE_EXCEPTIONS)
1413     Выбрасывает исключение — throw std::bad_cast();
1417   Вызывает internal::FailDynamicCast(from, T::default_instance())
1419 Возвращает *destination_message
```

<a id="sym-1890997"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1423 · function

```
T & google::protobuf::DynamicCastMessage(MessageLite & from)
```

Границы Ctags · строки 1423–1426

```
1424 Возвращает const_cast<T&>( DynamicCastMessage<T>(static_cast<const MessageLite&>(from)))
```

<a id="sym-1890998"></a>

## google::protobuf::DownCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1429 · function

```
const T * google::protobuf::DownCastMessage(const MessageLite * from)
```

AST · строки 1429–1435

```
1430 Вызывает internal::StrongReferenceToType<T>()
1431 Операция — ABSL_DCHECK(DynamicCastMessage<T>(from) == from) << "Cannot downcast " << from->GetTypeName() << " to " << T::default_instance().GetTypeName()
1434 Возвращает static_cast<const T*>(from)
```

<a id="sym-1890999"></a>

## google::protobuf::DownCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1438 · function

```
T * google::protobuf::DownCastMessage(MessageLite * from)
```

AST · строки 1438–1441

```
1439 Возвращает const_cast<T*>( DownCastMessage<T>(static_cast<const MessageLite*>(from)))
```

<a id="sym-1891000"></a>

## google::protobuf::DownCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1444 · function

```
const T & google::protobuf::DownCastMessage(const MessageLite & from)
```

Границы Ctags · строки 1444–1446

```
1445 Возвращает *DownCastMessage<T>(&from)
```

