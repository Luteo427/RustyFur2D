# Записи 1894001–1895000

[По модулям](README.md) · [Предыдущий том](symbols-1894.md) · [Следующий том](symbols-1896.md)

<a id="sym-1894001"></a>

## google::protobuf::operator /

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 242 · prototype

```
PROTOBUF_EXPORT int64_t google::protobuf::operator /(const Duration & d1,const Duration & d2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894002"></a>

## google::protobuf::operator %

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 244 · function

```
Duration google::protobuf::operator %(const Duration & d1,const Duration & d2)
```

AST · строки 244–247

```
245 Объявляет — Duration result = d1;
246 Возвращает result %= d2
```

<a id="sym-1894003"></a>

## google::protobuf::operator <<

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 249 · function

```
std::ostream & google::protobuf::operator <<(std::ostream & out,const Duration & d)
```

Границы Ctags · строки 249–252

```
250 Операция — out << google::protobuf::util::TimeUtil::ToString(d)
251 Возвращает out
```

<a id="sym-1894004"></a>

## google::protobuf::operator +=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 257 · prototype

```
PROTOBUF_EXPORT Timestamp & google::protobuf::operator +=(Timestamp & t,const Duration & d)
```

Комментарий исходника

```
Overloaded operators for Timestamp

Assignment operators.
```

<a id="sym-1894005"></a>

## google::protobuf::operator -=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 259 · prototype

```
PROTOBUF_EXPORT Timestamp & google::protobuf::operator -=(Timestamp & t,const Duration & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894006"></a>

## google::protobuf::operator <

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 262 · function

```
bool google::protobuf::operator <(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 262–267

```
263 Если (t1.seconds() == t2.seconds())
264   Возвращает t1.nanos() < t2.nanos()
266 Возвращает t1.seconds() < t2.seconds()
```

<a id="sym-1894007"></a>

## google::protobuf::operator >

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 268 · function

```
bool google::protobuf::operator >(const Timestamp & t1,const Timestamp & t2)
```

Результат определяет оператор < для левого операнда t2 и правого операнда t1.

AST · строки 268–270

```
269 Возвращает t2 < t1
```

<a id="sym-1894008"></a>

## google::protobuf::operator >=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 271 · function

```
bool google::protobuf::operator >=(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 271–273

```
272 Возвращает !(t1 < t2)
```

<a id="sym-1894009"></a>

## google::protobuf::operator <=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 274 · function

```
bool google::protobuf::operator <=(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 274–276

```
275 Возвращает !(t2 < t1)
```

<a id="sym-1894010"></a>

## google::protobuf::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 277 · function

```
bool google::protobuf::operator ==(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 277–279

```
278 Возвращает t1.seconds() == t2.seconds() && t1.nanos() == t2.nanos()
```

<a id="sym-1894011"></a>

## google::protobuf::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 280 · function

```
bool google::protobuf::operator !=(const Timestamp & t1,const Timestamp & t2)
```

AST · строки 280–282

```
281 Возвращает !(t1 == t2)
```

<a id="sym-1894012"></a>

## google::protobuf::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 284 · function

```
Timestamp google::protobuf::operator +(const Timestamp & t,const Duration & d)
```

AST · строки 284–287

```
285 Объявляет — Timestamp result = t;
286 Возвращает result += d
```

<a id="sym-1894013"></a>

## google::protobuf::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 288 · function

```
Timestamp google::protobuf::operator +(const Duration & d,const Timestamp & t)
```

AST · строки 288–291

```
289 Объявляет — Timestamp result = t;
290 Возвращает result += d
```

<a id="sym-1894014"></a>

## google::protobuf::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 292 · function

```
Timestamp google::protobuf::operator -(const Timestamp & t,const Duration & d)
```

AST · строки 292–295

```
293 Объявляет — Timestamp result = t;
294 Возвращает result -= d
```

<a id="sym-1894015"></a>

## google::protobuf::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 296 · prototype

```
PROTOBUF_EXPORT Duration google::protobuf::operator -(const Timestamp & t1,const Timestamp & t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894016"></a>

## google::protobuf::operator <<

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/time_util.h, строка 298 · function

```
std::ostream & google::protobuf::operator <<(std::ostream & out,const Timestamp & t)
```

Границы Ctags · строки 298–301

```
299 Операция — out << google::protobuf::util::TimeUtil::ToString(t)
300 Возвращает out
```

<a id="sym-1894017"></a>

## google::protobuf::util::TypeResolver::TypeResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver.h, строка 36 · function

```
google::protobuf::util::TypeResolver::TypeResolver()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1894018"></a>

## google::protobuf::util::TypeResolver::TypeResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver.h, строка 37 · prototype

```
google::protobuf::util::TypeResolver::TypeResolver(const TypeResolver &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1894019"></a>

## google::protobuf::util::TypeResolver::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver.h, строка 38 · prototype

```
TypeResolver & google::protobuf::util::TypeResolver::operator =(const TypeResolver &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1894020"></a>

## google::protobuf::util::TypeResolver::~TypeResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver.h, строка 39 · function

```
google::protobuf::util::TypeResolver::~TypeResolver()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1894021"></a>

## google::protobuf::util::TypeResolver::ResolveMessageType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver.h, строка 42 · prototype

```
absl::Status google::protobuf::util::TypeResolver::ResolveMessageType(const std::string & type_url,google::protobuf::Type * message_type)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1894022"></a>

## google::protobuf::util::TypeResolver::ResolveEnumType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver.h, строка 46 · prototype

```
absl::Status google::protobuf::util::TypeResolver::ResolveEnumType(const std::string & type_url,google::protobuf::Enum * enum_type)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1894023"></a>

## google::protobuf::util::NewTypeResolverForDescriptorPool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver_util.h, строка 28 · prototype

```
PROTOBUF_EXPORT TypeResolver * google::protobuf::util::NewTypeResolverForDescriptorPool(absl::string_view url_prefix,const DescriptorPool * pool)
```

Комментарий исходника

```
Creates a TypeResolver that serves type information in the given descriptor
pool. Caller takes ownership of the returned TypeResolver.
```

<a id="sym-1894024"></a>

## google::protobuf::util::ConvertDescriptorToType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver_util.h, строка 32 · prototype

```
PROTOBUF_EXPORT google::protobuf::Type google::protobuf::util::ConvertDescriptorToType(absl::string_view url_prefix,const Descriptor & descriptor)
```

Комментарий исходника

```
Performs a direct conversion from a descriptor to a type proto.
```

<a id="sym-1894025"></a>

## google::protobuf::util::ConvertDescriptorToType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/util/type_resolver_util.h, строка 36 · prototype

```
PROTOBUF_EXPORT google::protobuf::Enum google::protobuf::util::ConvertDescriptorToType(const EnumDescriptor & descriptor)
```

Комментарий исходника

```
Performs a direct conversion from an enum descriptor to a type proto.
```

<a id="sym-1894026"></a>

## google::protobuf::internal::VarintShlByte

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/varint_shuffle.h, строка 27 · function

```
PROTOBUF_ALWAYS_INLINE int64_t google::protobuf::internal::VarintShlByte(int8_t byte,int64_t ones)
```

AST · строки 27–30

```
28 Возвращает static_cast<int64_t>((static_cast<uint64_t>(byte) << n * 7) | (static_cast<uint64_t>(ones) >> (64 - n * 7)))
```

<a id="sym-1894027"></a>

## google::protobuf::internal::VarintShlAnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/varint_shuffle.h, строка 36 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::VarintShlAnd(int8_t byte,int64_t ones,int64_t & res)
```

AST · строки 36–40

```
38 Обновляет res операцией &= с VarintShlByte<n>(byte, ones)
39 Возвращает res >= 0
```

<a id="sym-1894028"></a>

## google::protobuf::internal::VarintShl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/varint_shuffle.h, строка 46 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::VarintShl(int8_t byte,int64_t ones,int64_t & res)
```

AST · строки 46–49

```
47 Записывает в res значение VarintShlByte<n>(byte, ones)
48 Возвращает res >= 0
```

<a id="sym-1894029"></a>

## google::protobuf::internal::ShiftMixParseVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/varint_shuffle.h, строка 52 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ShiftMixParseVarint(const char * p,int64_t & res1)
```

AST · строки 52–155

```
54 Операция — using Signed = std::make_signed_t<VarintType>;
55 Объявляет — constexpr bool kIs64BitVarint = std::is_same<Signed, int64_t>::value;
56 Объявляет — constexpr bool kIs32BitVarint = std::is_same<Signed, int32_t>::value;
57 Операция — static_assert(kIs64BitVarint || kIs32BitVarint, "");
77 Объявляет — const auto next = [&p] { return static_cast<const int8_t>(*p++); };
78 Объявляет — const auto last = [&p] { return static_cast<const int8_t>(p[-1]); };
80 Объявляет — int64_t res2, res3;
81 Записывает в res1 значение next()
82 Если (ABSL_PREDICT_TRUE(res1 >= 0))
82   Возвращает p
83 Если (limit <= 1)
83   Переходит к метке — goto limit0;
87 Если (ABSL_PREDICT_FALSE(VarintShl<1>(next(), res1, res2)))
87   Переходит к метке — goto done1;
88 Если (limit <= 2)
88   Переходит к метке — goto limit1;
89 Если (ABSL_PREDICT_FALSE(VarintShl<2>(next(), res1, res3)))
89   Переходит к метке — goto done2;
90 Если (limit <= 3)
90   Переходит к метке — goto limit2;
91 Если (ABSL_PREDICT_FALSE(VarintShlAnd<3>(next(), res1, res2)))
91   Переходит к метке — goto done2;
92 Если (limit <= 4)
92   Переходит к метке — goto limit2;
93 Если (ABSL_PREDICT_TRUE(VarintShlAnd<4>(next(), res1, res3)))
93   Переходит к метке — goto done2;
94 Если (limit <= 5)
94   Переходит к метке — goto limit2;
96 Если (kIs64BitVarint)
97   Если (ABSL_PREDICT_FALSE(VarintShlAnd<5>(next(), res1, res2)))
97     Переходит к метке — goto done2;
98   Если (limit <= 6)
98     Переходит к метке — goto limit2;
99   Если (ABSL_PREDICT_FALSE(VarintShlAnd<6>(next(), res1, res3)))
99     Переходит к метке — goto done2;
100   Если (limit <= 7)
100     Переходит к метке — goto limit2;
101   Если (ABSL_PREDICT_FALSE(VarintShlAnd<7>(next(), res1, res2)))
101     Переходит к метке — goto done2;
102   Если (limit <= 8)
102     Переходит к метке — goto limit2;
103   Если (ABSL_PREDICT_FALSE(VarintShlAnd<8>(next(), res1, res3)))
103     Переходит к метке — goto done2;
104   Если (limit <= 9)
104     Переходит к метке — goto limit2;
105 Иначе
107   Если (ABSL_PREDICT_FALSE(!(next() & 0x80)))
107     Переходит к метке — goto done2;
108   Если (limit <= 6)
108     Переходит к метке — goto limit2;
109   Если (ABSL_PREDICT_FALSE(!(next() & 0x80)))
109     Переходит к метке — goto done2;
110   Если (limit <= 7)
110     Переходит к метке — goto limit2;
111   Если (ABSL_PREDICT_FALSE(!(next() & 0x80)))
111     Переходит к метке — goto done2;
112   Если (limit <= 8)
112     Переходит к метке — goto limit2;
113   Если (ABSL_PREDICT_FALSE(!(next() & 0x80)))
113     Переходит к метке — goto done2;
114   Если (limit <= 9)
114     Переходит к метке — goto limit2;
120 Если (ABSL_PREDICT_TRUE(next() == 1))
120   Переходит к метке — goto done2;
122 Если (ABSL_PREDICT_FALSE(last() & 0x80))
124   Возвращает nullptr
131 Если (kIs64BitVarint && (last() & 1) == 0)
132   Объявляет — static constexpr int bits = 64 - 1;
133   Ветка препроцессора — #if defined(__GCC_ASM_FLAG_OUTPUTS__) && defined(__x86_64__)
135     Операция — asm("btc %[bits], %[res3]" : [res3] "+r"(res3) : [bits] "i"(bits))
136     Ветка препроцессора — #else
137       Обновляет res3 операцией ^= с int64_t{1} << bits
141 Операция — done2: res2 &= res3;
143 Операция — done1: res1 &= res2;
145 Вызывает PROTOBUF_ASSUME(p != nullptr)
146 Возвращает p
147 Операция — limit2: res2 &= res3;
149 Операция — limit1: res1 &= res2;
151 Операция — limit0: PROTOBUF_ASSUME(p != nullptr);
153 Вызывает PROTOBUF_ASSUME(res1 < 0)
154 Возвращает p
```

<a id="sym-1894030"></a>

## google::protobuf::internal::ShiftMixParseVarint::__anone251d9040102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/varint_shuffle.h, строка 77 · function

```
google::protobuf::internal::ShiftMixParseVarint::__anone251d9040102
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [&p]
77 Возвращает static_cast<const int8_t>(*p++)
```

<a id="sym-1894031"></a>

## google::protobuf::internal::ShiftMixParseVarint::__anone251d9040202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/varint_shuffle.h, строка 78 · function

```
google::protobuf::internal::ShiftMixParseVarint::__anone251d9040202
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [&p]
78 Возвращает static_cast<const int8_t>(p[-1])
```

<a id="sym-1894032"></a>

## google::protobuf::internal::WireFormat::WireFormat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 65 · prototype

```
google::protobuf::internal::WireFormat::WireFormat()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1894033"></a>

## google::protobuf::internal::WireFormat::WireTypeForField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 68 · prototype

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForField(const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894072)

Комментарий исходника

```
Given a field return its WireType
```

<a id="sym-1894034"></a>

## google::protobuf::internal::WireFormat::WireTypeForFieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 72 · prototype

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForFieldType(FieldDescriptor::Type type)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894073)

Комментарий исходника

```
Given a FieldDescriptor::Type return its WireType
```

<a id="sym-1894035"></a>

## google::protobuf::internal::WireFormat::TagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 77 · prototype

```
size_t google::protobuf::internal::WireFormat::TagSize(int field_number,FieldDescriptor::Type type)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894075)

Комментарий исходника

```
Compute the byte size of a tag.  For groups, this includes both the start
and end tags.
```

<a id="sym-1894036"></a>

## google::protobuf::internal::WireFormat::ParseAndMergePartial

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 95 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergePartial(io::CodedInputStream * input,Message * message)
```

Комментарий исходника

```
Read a message in protocol buffer wire format.

This procedure reads either to the end of the input stream or through
a WIRETYPE_END_GROUP tag ending the message, whichever comes first.
It returns false if the input is invalid.

Required fields are NOT checked by this method.  You must call
IsInitialized() on the resulting message yourself.
```

<a id="sym-1894037"></a>

## google::protobuf::internal::WireFormat::_InternalParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 100 · prototype

```
const char * google::protobuf::internal::WireFormat::_InternalParse(Message * msg,const char * ptr,internal::ParseContext * ctx)
```

Комментарий исходника

```
This is meant for internal protobuf use (WireFormat is an internal class).
This is the reflective implementation of the _InternalParse functionality.
```

<a id="sym-1894038"></a>

## google::protobuf::internal::WireFormat::SerializeWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 110 · function

```
void google::protobuf::internal::WireFormat::SerializeWithCachedSizes(const Message & message,int size,io::CodedOutputStream * output)
```

AST · строки 110–119

```
112 Объявляет — int expected_endpoint = output->ByteCount() + size;
113 Вызывает output->SetCur( _InternalSerialize(message, output->Cur(), output->EpsCopy()))
115 Операция — ABSL_CHECK_EQ(output->ByteCount(), expected_endpoint) << ": Protocol message serialized to a size different from what was " "originally expected.  Perhaps it was modified by another thread " "during serialization?"
```

<a id="sym-1894039"></a>

## google::protobuf::internal::WireFormat::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 120 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::_InternalSerialize(const Message & message,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894040"></a>

## google::protobuf::internal::WireFormat::ByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 128 · prototype

```
size_t google::protobuf::internal::WireFormat::ByteSize(const Message & message)
```

Комментарий исходника

```
Implements Message::ByteSize() via reflection.  WARNING:  The result
of this method is *not* cached anywhere.  However, all embedded messages
will have their ByteSize() methods called, so their sizes will be cached.
Therefore, calling this method is sufficient to allow you to call
WireFormat::SerializeWithCachedSizes() on the same object.
```

<a id="sym-1894041"></a>

## google::protobuf::internal::WireFormat::SkipField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 136 · prototype

```
bool google::protobuf::internal::WireFormat::SkipField(io::CodedInputStream * input,uint32_t tag,UnknownFieldSet * unknown_fields)
```

Комментарий исходника

```
Skips a field value of the given WireType.  The input should start
positioned immediately after the tag.  If unknown_fields is non-nullptr,
the contents of the field will be added to it.
```

<a id="sym-1894042"></a>

## google::protobuf::internal::WireFormat::SkipMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 141 · prototype

```
bool google::protobuf::internal::WireFormat::SkipMessage(io::CodedInputStream * input,UnknownFieldSet * unknown_fields)
```

Комментарий исходника

```
Reads and ignores a message from the input.  If unknown_fields is
non-nullptr, the contents will be added to it.
```

<a id="sym-1894043"></a>

## google::protobuf::internal::WireFormat::ReadPackedEnumPreserveUnknowns

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 147 · prototype

```
bool google::protobuf::internal::WireFormat::ReadPackedEnumPreserveUnknowns(io::CodedInputStream * input,uint32_t field_number,bool (* is_valid)(int),UnknownFieldSet * unknown_fields,RepeatedField<int> * values)
```

Комментарий исходника

```
Read a packed enum field. If the is_valid function is not nullptr, values
for which is_valid(value) returns false are appended to
unknown_fields_stream.
```

<a id="sym-1894044"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 154 · function

```
void google::protobuf::internal::WireFormat::SerializeUnknownFields(const UnknownFieldSet & unknown_fields,io::CodedOutputStream * output)
```

AST · строки 154–158

```
156 Вызывает output->SetCur(InternalSerializeUnknownFieldsToArray( unknown_fields, output->Cur(), output->EpsCopy()))
```

<a id="sym-1894045"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownFieldsToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 164 · function

```
uint8_t * google::protobuf::internal::WireFormat::SerializeUnknownFieldsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target)
```

AST · строки 164–171

```
166 Объявляет — io::EpsCopyOutputStream stream( target, static_cast<int>(ComputeUnknownFieldsSize(unknown_fields)), io::CodedOutputStream::IsDefaultSerializationDeterministic());
169 Возвращает InternalSerializeUnknownFieldsToArray(unknown_fields, target, &stream)
```

<a id="sym-1894046"></a>

## google::protobuf::internal::WireFormat::InternalSerializeUnknownFieldsToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 172 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeUnknownFieldsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 169](symbols-1895.md#sym-1894045)

<a id="sym-1894047"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItems

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 178 · function

```
void google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItems(const UnknownFieldSet & unknown_fields,io::CodedOutputStream * output)
```

AST · строки 178–182

```
180 Вызывает output->SetCur(InternalSerializeUnknownMessageSetItemsToArray( unknown_fields, output->Cur(), output->EpsCopy()))
```

<a id="sym-1894048"></a>

## google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItemsToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 188 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::SerializeUnknownMessageSetItemsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target)
```

Комментарий исходника

```
Same as above, except writing directly to the provided buffer.
Requires that the buffer have sufficient capacity for
ComputeUnknownMessageSetItemsSize(unknown_fields).

Returns a pointer past the last written byte.
```

<a id="sym-1894049"></a>

## google::protobuf::internal::WireFormat::InternalSerializeUnknownMessageSetItemsToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 190 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeUnknownMessageSetItemsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894050"></a>

## google::protobuf::internal::WireFormat::ComputeUnknownFieldsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 195 · prototype

```
size_t google::protobuf::internal::WireFormat::ComputeUnknownFieldsSize(const UnknownFieldSet & unknown_fields)
```

Комментарий исходника

```
Compute the size of the UnknownFieldSet on the wire.
```

<a id="sym-1894051"></a>

## google::protobuf::internal::WireFormat::ComputeUnknownMessageSetItemsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 199 · prototype

```
size_t google::protobuf::internal::WireFormat::ComputeUnknownMessageSetItemsSize(const UnknownFieldSet & unknown_fields)
```

Комментарий исходника

```
Same thing except for messages that have the message_set_wire_format
option.
```

<a id="sym-1894052"></a>

## google::protobuf::internal::WireFormat::MakeTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 207 · prototype

```
uint32_t google::protobuf::internal::WireFormat::MakeTag(const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894074)

Комментарий исходника

```
Helper functions for encoding and decoding tags.  (Inlined below and in
_inl.h)

This is different from MakeTag(field->number(), field->type()) in the
case of packed repeated fields.
```

<a id="sym-1894053"></a>

## google::protobuf::internal::WireFormat::ParseAndMergeField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 211 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergeField(uint32_t tag,const FieldDescriptor * field,Message * message,io::CodedInputStream * input)
```

Комментарий исходника

```
Parse a single field.  The input should start out positioned immediately
after the tag.
```

<a id="sym-1894054"></a>

## google::protobuf::internal::WireFormat::SerializeFieldWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 217 · function

```
void google::protobuf::internal::WireFormat::SerializeFieldWithCachedSizes(const FieldDescriptor * field,const Message & message,io::CodedOutputStream * output)
```

AST · строки 217–222

```
220 Вызывает output->SetCur(InternalSerializeField(field, message, output->Cur(), output->EpsCopy()))
```

<a id="sym-1894055"></a>

## google::protobuf::internal::WireFormat::InternalSerializeField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 223 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeField(const FieldDescriptor * field,const Message & message,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894056"></a>

## google::protobuf::internal::WireFormat::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 230 · prototype

```
size_t google::protobuf::internal::WireFormat::FieldByteSize(const FieldDescriptor * field,const Message & message)
```

Комментарий исходника

```
Compute size of a single field.  If the field is a message type, this
will call ByteSize() for the embedded message, insuring that it caches
its size.
```

<a id="sym-1894057"></a>

## google::protobuf::internal::WireFormat::ParseAndMergeMessageSetItem

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 235 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergeMessageSetItem(io::CodedInputStream * input,Message * message)
```

Комментарий исходника

```
Parse/serialize a MessageSet::Item group.  Used with messages that use
option message_set_wire_format = true.
```

<a id="sym-1894058"></a>

## google::protobuf::internal::WireFormat::SerializeMessageSetItemWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 237 · function

```
void google::protobuf::internal::WireFormat::SerializeMessageSetItemWithCachedSizes(const FieldDescriptor * field,const Message & message,io::CodedOutputStream * output)
```

AST · строки 237–242

```
240 Вызывает output->SetCur(InternalSerializeMessageSetItem( field, message, output->Cur(), output->EpsCopy()))
```

<a id="sym-1894059"></a>

## google::protobuf::internal::WireFormat::InternalSerializeMessageSetItem

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 243 · prototype

```
uint8_t * google::protobuf::internal::WireFormat::InternalSerializeMessageSetItem(const FieldDescriptor * field,const Message & message,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894060"></a>

## google::protobuf::internal::WireFormat::MessageSetItemByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 246 · prototype

```
size_t google::protobuf::internal::WireFormat::MessageSetItemByteSize(const FieldDescriptor * field,const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894061"></a>

## google::protobuf::internal::WireFormat::FieldDataOnlyByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 253 · prototype

```
size_t google::protobuf::internal::WireFormat::FieldDataOnlyByteSize(const FieldDescriptor * field,const Message & message)
```

Комментарий исходника

```
Computes the byte size of a field, excluding tags. For packed fields, it
only includes the size of the raw data, and not the size of the total
length, but for other length-prefixed types, the size of the length is
included.
```

<a id="sym-1894062"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8String

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 265 · prototype

```
void google::protobuf::internal::WireFormat::VerifyUTF8String(const char * data,int size,Operation op)
```

Комментарий исходника

```
Verifies that a string field is valid UTF8, logging an error if not.
This function will not be called by newly generated protobuf code
but remains present to support existing code.
```

<a id="sym-1894063"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 268 · prototype

```
void google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField(const char * data,int size,Operation op,absl::string_view field_name)
```

Комментарий исходника

```
The NamedField variant takes a field name in order to produce an
informative error message if verification fails.
```

<a id="sym-1894064"></a>

## google::protobuf::internal::WireFormat::SkipMessageSetField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 276 · prototype

```
bool google::protobuf::internal::WireFormat::SkipMessageSetField(io::CodedInputStream * input,uint32_t field_number,UnknownFieldSet * unknown_fields)
```

Комментарий исходника

```
Skip a MessageSet field.
```

<a id="sym-1894065"></a>

## google::protobuf::internal::WireFormat::ParseAndMergeMessageSetField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 281 · prototype

```
bool google::protobuf::internal::WireFormat::ParseAndMergeMessageSetField(uint32_t field_number,const FieldDescriptor * field,Message * message,io::CodedInputStream * input)
```

Комментарий исходника

```
Parse a MessageSet field.
```

<a id="sym-1894066"></a>

## google::protobuf::internal::WireFormat::_InternalParseAndMergeField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 286 · prototype

```
const char * google::protobuf::internal::WireFormat::_InternalParseAndMergeField(Message * msg,const char * ptr,internal::ParseContext * ctx,uint64_t tag,const Reflection * reflection,const FieldDescriptor * field)
```

Комментарий исходника

```
Parses the value from the wire that belongs to tag.
```

<a id="sym-1894067"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::UnknownFieldSetFieldSkipper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 296 · function

```
google::protobuf::internal::UnknownFieldSetFieldSkipper::UnknownFieldSetFieldSkipper(UnknownFieldSet * unknown_fields)
```

AST · строки 296–297

```
297 Инициализирует — : unknown_fields_(unknown_fields)
297 Пустое тело функции.
```

<a id="sym-1894068"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::~UnknownFieldSetFieldSkipper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 298 · prototype

```
google::protobuf::internal::UnknownFieldSetFieldSkipper::~UnknownFieldSetFieldSkipper()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1894069"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 301 · prototype

```
bool google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
implements FieldSkipper -----------------------------------------
```

<a id="sym-1894070"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 302 · prototype

```
bool google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipMessage(io::CodedInputStream * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894071"></a>

## google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipUnknownEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 303 · prototype

```
void google::protobuf::internal::UnknownFieldSetFieldSkipper::SkipUnknownEnum(int field_number,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894072"></a>

## google::protobuf::internal::WireFormat::WireTypeForField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 311 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForField(const FieldDescriptor * field)
```

AST · строки 311–318

```
313 Если (field->is_packed())
314   Возвращает WireFormatLite::WIRETYPE_LENGTH_DELIMITED
315 Иначе
316   Возвращает WireTypeForFieldType(field->type())
```

<a id="sym-1894073"></a>

## google::protobuf::internal::WireFormat::WireTypeForFieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 320 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormat::WireTypeForFieldType(FieldDescriptor::Type type)
```

AST · строки 320–326

```
324 Возвращает WireFormatLite::WireTypeForFieldType( static_cast<WireFormatLite::FieldType>(absl::implicit_cast<int>(type)))
```

<a id="sym-1894074"></a>

## google::protobuf::internal::WireFormat::MakeTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 328 · function

```
uint32_t google::protobuf::internal::WireFormat::MakeTag(const FieldDescriptor * field)
```

AST · строки 328–330

```
329 Возвращает WireFormatLite::MakeTag(field->number(), WireTypeForField(field))
```

<a id="sym-1894075"></a>

## google::protobuf::internal::WireFormat::TagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 332 · function

```
size_t google::protobuf::internal::WireFormat::TagSize(int field_number,FieldDescriptor::Type type)
```

AST · строки 332–339

```
336 Возвращает WireFormatLite::TagSize( field_number, static_cast<WireFormatLite::FieldType>(absl::implicit_cast<int>(type)))
```

<a id="sym-1894076"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8String

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 341 · function

```
void google::protobuf::internal::WireFormat::VerifyUTF8String(const char * data,int size,WireFormat::Operation op)
```

AST · строки 341–353

```
343 Ветка препроцессора — #ifdef GOOGLE_PROTOBUF_UTF8_VALIDATION_ENABLED
344   Вызывает WireFormatLite::VerifyUtf8String(data, size, static_cast<WireFormatLite::Operation>(op), /* field_name = */ "")
347   Ветка препроцессора — #else
349     Операция — (void)data
350     Операция — (void)size
351     Операция — (void)op
```

<a id="sym-1894077"></a>

## google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 355 · function

```
void google::protobuf::internal::WireFormat::VerifyUTF8StringNamedField(const char * data,int size,WireFormat::Operation op,const absl::string_view field_name)
```

AST · строки 355–368

```
358 Ветка препроцессора — #ifdef GOOGLE_PROTOBUF_UTF8_VALIDATION_ENABLED
359   Вызывает WireFormatLite::VerifyUtf8String( data, size, static_cast<WireFormatLite::Operation>(op), field_name)
361   Ветка препроцессора — #else
363     Операция — (void)data
364     Операция — (void)size
365     Операция — (void)op
366     Операция — (void)field_name
```

<a id="sym-1894078"></a>

## google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 371 · function

```
uint8_t * google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray(const UnknownFieldSet & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Возвращает результат WireFormat::InternalSerializeUnknownMessageSetItemsToArray с аргументами  unknown_fields, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–376

```
374 Возвращает WireFormat::InternalSerializeUnknownMessageSetItemsToArray( unknown_fields, target, stream)
```

<a id="sym-1894079"></a>

## google::protobuf::internal::ComputeUnknownMessageSetItemsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 378 · function

```
size_t google::protobuf::internal::ComputeUnknownMessageSetItemsSize(const UnknownFieldSet & unknown_fields)
```

Возвращает результат WireFormat::ComputeUnknownMessageSetItemsSize с аргументами unknown_fields. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает WireFormat::ComputeUnknownMessageSetItemsSize(unknown_fields)
```

<a id="sym-1894080"></a>

## google::protobuf::internal::ComputeUnknownFieldsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 385 · prototype

```
PROTOBUF_EXPORT size_t google::protobuf::internal::ComputeUnknownFieldsSize(const InternalMetadata & metadata,size_t size,CachedSize * cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894081"></a>

## google::protobuf::internal::MapKeyDataOnlyByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 388 · prototype

```
size_t google::protobuf::internal::MapKeyDataOnlyByteSize(const FieldDescriptor * field,const MapKey & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894082"></a>

## google::protobuf::internal::SerializeMapKeyWithCachedSizes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format.h, строка 391 · prototype

```
uint8_t * google::protobuf::internal::SerializeMapKeyWithCachedSizes(const FieldDescriptor * field,const MapKey & value,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894083"></a>

## google::protobuf::internal::WireFormatLite::WireFormatLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 70 · prototype

```
google::protobuf::internal::WireFormatLite::WireFormatLite()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1894084"></a>

## google::protobuf::internal::WireFormatLite::FieldTypeToCppType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 138 · prototype

```
CppType google::protobuf::internal::WireFormatLite::FieldTypeToCppType(FieldType type)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894289)

Комментарий исходника

```
Helper method to get the CppType for a particular Type.
```

<a id="sym-1894085"></a>

## google::protobuf::internal::WireFormatLite::WireTypeForFieldType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 141 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormatLite::WireTypeForFieldType(WireFormatLite::FieldType type)
```

Возвращает результат индексирования kWireTypeForFieldType значением type. Проверка допустимости индекса внутри оператора [] зависит от типа kWireTypeForFieldType.

AST · строки 141–144

```
143 Возвращает kWireTypeForFieldType[type]
```

<a id="sym-1894086"></a>

## google::protobuf::internal::WireFormatLite::MakeTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 156 · prototype

```
uint32_t google::protobuf::internal::WireFormatLite::MakeTag(int field_number,WireType type)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894290)

Комментарий исходника

```
Helper functions for encoding and decoding tags.  (Inlined below and in
_inl.h)

This is different from MakeTag(field->number(), field->type()) in the
case of packed repeated fields.
```

<a id="sym-1894087"></a>

## google::protobuf::internal::WireFormatLite::GetTagWireType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 157 · prototype

```
WireType google::protobuf::internal::WireFormatLite::GetTagWireType(uint32_t tag)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894291)

<a id="sym-1894088"></a>

## google::protobuf::internal::WireFormatLite::GetTagFieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 158 · prototype

```
int google::protobuf::internal::WireFormatLite::GetTagFieldNumber(uint32_t tag)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894292)

<a id="sym-1894089"></a>

## google::protobuf::internal::WireFormatLite::TagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 162 · prototype

```
size_t google::protobuf::internal::WireFormatLite::TagSize(int field_number,WireFormatLite::FieldType type)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894293)

Комментарий исходника

```
Compute the byte size of a tag.  For groups, this includes both the start
and end tags.
```

<a id="sym-1894090"></a>

## google::protobuf::internal::WireFormatLite::SkipField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 169 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
Skips a field value with the given tag.  The input should start
positioned immediately after the tag.  Skipped values are simply
discarded, not recorded anywhere.  See WireFormat::SkipField() for a
version that records to an UnknownFieldSet.
```

<a id="sym-1894091"></a>

## google::protobuf::internal::WireFormatLite::SkipField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 174 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipField(io::CodedInputStream * input,uint32_t tag,io::CodedOutputStream * output)
```

Комментарий исходника

```
Skips a field value with the given tag.  The input should start
positioned immediately after the tag. Skipped values are recorded to a
CodedOutputStream.
```

<a id="sym-1894092"></a>

## google::protobuf::internal::WireFormatLite::SkipMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 180 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipMessage(io::CodedInputStream * input)
```

Комментарий исходника

```
Reads and ignores a message from the input.  Skipped values are simply
discarded, not recorded anywhere.  See WireFormat::SkipMessage() for a
version that records to an UnknownFieldSet.
```

<a id="sym-1894093"></a>

## google::protobuf::internal::WireFormatLite::SkipMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 184 · prototype

```
bool google::protobuf::internal::WireFormatLite::SkipMessage(io::CodedInputStream * input,io::CodedOutputStream * output)
```

Комментарий исходника

```
Reads and ignores a message from the input.  Skipped values are recorded
to a CodedOutputStream.
```

<a id="sym-1894094"></a>

## google::protobuf::internal::WireFormatLite::EncodeFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 219 · prototype

```
uint32_t google::protobuf::internal::WireFormatLite::EncodeFloat(float value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894294)

Комментарий исходника

```
Helper functions for converting between floats/doubles and IEEE-754
uint32s/uint64s so that they can be written.  (Assumes your platform
uses IEEE-754 floats.)
```

<a id="sym-1894095"></a>

## google::protobuf::internal::WireFormatLite::DecodeFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 220 · prototype

```
float google::protobuf::internal::WireFormatLite::DecodeFloat(uint32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894295)

<a id="sym-1894096"></a>

## google::protobuf::internal::WireFormatLite::EncodeDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 221 · prototype

```
uint64_t google::protobuf::internal::WireFormatLite::EncodeDouble(double value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894296)

<a id="sym-1894097"></a>

## google::protobuf::internal::WireFormatLite::DecodeDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 222 · prototype

```
double google::protobuf::internal::WireFormatLite::DecodeDouble(uint64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894297)

<a id="sym-1894098"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 230 · prototype

```
uint32_t google::protobuf::internal::WireFormatLite::ZigZagEncode32(int32_t n)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894298)

Комментарий исходника

```
Helper functions for mapping signed integers to unsigned integers in
such a way that numbers with small magnitudes will encode to smaller
varints.  If you simply static_cast a negative number to an unsigned
number and varint-encode it, it will always take 10 bytes, defeating
the purpose of varint.  So, for the "sint32" and "sint64" field types,
we ZigZag-encode the values.
```

<a id="sym-1894099"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 231 · prototype

```
int32_t google::protobuf::internal::WireFormatLite::ZigZagDecode32(uint32_t n)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894299)

<a id="sym-1894100"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 232 · prototype

```
uint64_t google::protobuf::internal::WireFormatLite::ZigZagEncode64(int64_t n)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894300)

<a id="sym-1894101"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 233 · prototype

```
int64_t google::protobuf::internal::WireFormatLite::ZigZagDecode64(uint64_t n)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894301)

<a id="sym-1894102"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 245 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,CType * value)
```

Комментарий исходника

```
For primitive fields, we just use a templatized routine parameterized by
the represented type and the FieldType. These are specialized with the
appropriate definition for each declared type.
```

<a id="sym-1894103"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 252 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Reads repeated primitive values, with optimizations for repeats.
tag_size and tag should both be compile-time constants provided by the
protocol compiler.
```

<a id="sym-1894104"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitiveNoInline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 259 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitiveNoInline(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Identical to ReadRepeatedPrimitive, except will not inline the
implementation.
```

<a id="sym-1894105"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 269 · prototype

```
PROTOBUF_NDEBUG_INLINE const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,CType * value)
```

Комментарий исходника

```
Reads a primitive value directly from the provided buffer. It returns a
pointer past the segment of data that was read.

This is only implemented for the types with fixed wire size, e.g.
float, double, and the (s)fixed* types.
```

<a id="sym-1894106"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 276 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadPackedPrimitive(io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Reads a primitive packed field.

This is only implemented for packable types.
```

<a id="sym-1894107"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedPrimitiveNoInline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 282 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadPackedPrimitiveNoInline(io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Identical to ReadPackedPrimitive, except will not inline the
implementation.
```

<a id="sym-1894108"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedEnumNoInline

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 287 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadPackedEnumNoInline(io::CodedInputStream * input,bool (* is_valid)(int),RepeatedField<int> * values)
```

Комментарий исходника

```
Read a packed enum field. If the is_valid function is not nullptr, values
for which is_valid(value) returns false are silently dropped.
```

<a id="sym-1894109"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedEnumPreserveUnknowns

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 294 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadPackedEnumPreserveUnknowns(io::CodedInputStream * input,int field_number,bool (* is_valid)(int),io::CodedOutputStream * unknown_fields_stream,RepeatedField<int> * values)
```

Комментарий исходника

```
Read a packed enum field. If the is_valid function is not nullptr, values
for which is_valid(value) returns false are appended to
unknown_fields_stream.
```

<a id="sym-1894110"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 300 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string * value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894302)

Комментарий исходника

```
Read a string.  ReadString(..., std::string* value) requires an
existing std::string.
```

<a id="sym-1894111"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 307 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string ** p)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894303)

Комментарий исходника

```
ReadString(..., std::string** p) is internal-only, and should only be
called from generated code. It starts by setting *p to "new std::string" if
*p == &GetEmptyStringAlreadyInited().  It then invokes
ReadString(io::CodedInputStream* input, *p).  This is useful for reducing
code size.
```

<a id="sym-1894112"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 309 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,std::string * value)
```

Употребления имени в той же области · [строка 920](symbols-1895.md#sym-1894302) · [строка 925](symbols-1895.md#sym-1894303)

Комментарий исходника

```
Analogous to ReadString().
```

<a id="sym-1894113"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 310 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,std::string ** p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 920](symbols-1895.md#sym-1894302) · [строка 925](symbols-1895.md#sym-1894303)

<a id="sym-1894114"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 312 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,absl::Cord * value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894332)

<a id="sym-1894115"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 313 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,absl::Cord ** p)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894333)

<a id="sym-1894116"></a>

## google::protobuf::internal::WireFormatLite::VerifyUtf8String

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 321 · prototype

```
bool google::protobuf::internal::WireFormatLite::VerifyUtf8String(const char * data,int size,Operation op,absl::string_view field_name)
```

Комментарий исходника

```
Returns true if the data is valid UTF-8.
```

<a id="sym-1894117"></a>

## google::protobuf::internal::WireFormatLite::ReadGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 325 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadGroup(int field_number,io::CodedInputStream * input,MessageType * value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894334)

<a id="sym-1894118"></a>

## google::protobuf::internal::WireFormatLite::ReadMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 329 · prototype

```
bool google::protobuf::internal::WireFormatLite::ReadMessage(io::CodedInputStream * input,MessageType * value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894335)

<a id="sym-1894119"></a>

## google::protobuf::internal::WireFormatLite::ReadMessageNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 333 · function

```
bool google::protobuf::internal::WireFormatLite::ReadMessageNoVirtual(io::CodedInputStream * input,MessageType * value)
```

Возвращает результат ReadMessage с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает ReadMessage(input, value)
```

<a id="sym-1894120"></a>

## google::protobuf::internal::WireFormatLite::WriteTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 341 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteTag(int field_number,WireType type,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write a tag.  The Write*() functions typically include the tag, so
normally there's no need to call this unless using the Write*NoTag()
variants.
```

<a id="sym-1894121"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 345 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write fields, without tags.
```

<a id="sym-1894122"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 347 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894123"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 349 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteUInt32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894124"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 351 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteUInt64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894125"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 353 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894126"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 355 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894127"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 357 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteFixed32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894128"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 359 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteFixed64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894129"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 361 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag(int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894130"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 363 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag(int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894131"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 365 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteFloatNoTag(float value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894132"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 367 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteDoubleNoTag(double value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894133"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 369 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteBoolNoTag(bool value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894134"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 371 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::WireFormatLite::WriteEnumNoTag(int value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894135"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 375 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFloatArray(const float * a,int n,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write array of primitive fields, without tags
```

<a id="sym-1894136"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 377 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteDoubleArray(const double * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894137"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32Array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 379 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed32Array(const uint32_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894138"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64Array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 381 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed64Array(const uint64_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894139"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32Array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 383 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed32Array(const int32_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894140"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64Array

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 385 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed64Array(const int64_t * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894141"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 387 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBoolArray(const bool * a,int n,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894142"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 391 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteInt32(int field_number,int32_t value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Write fields, including tags.
```

<a id="sym-1894143"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 393 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteInt64(int field_number,int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894144"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 395 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteUInt32(int field_number,uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894145"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 397 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteUInt64(int field_number,uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894146"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 399 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSInt32(int field_number,int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894147"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 401 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSInt64(int field_number,int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894148"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 403 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed32(int field_number,uint32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894149"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 405 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFixed64(int field_number,uint64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894150"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 407 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed32(int field_number,int32_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894151"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 409 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSFixed64(int field_number,int64_t value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894152"></a>

## google::protobuf::internal::WireFormatLite::WriteFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 411 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteFloat(int field_number,float value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894153"></a>

## google::protobuf::internal::WireFormatLite::WriteDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 413 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteDouble(int field_number,double value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894154"></a>

## google::protobuf::internal::WireFormatLite::WriteBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 415 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBool(int field_number,bool value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894155"></a>

## google::protobuf::internal::WireFormatLite::WriteEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 417 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteEnum(int field_number,int value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894156"></a>

## google::protobuf::internal::WireFormatLite::WriteString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 420 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteString(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894157"></a>

## google::protobuf::internal::WireFormatLite::WriteBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 422 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBytes(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894158"></a>

## google::protobuf::internal::WireFormatLite::WriteStringMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 424 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteStringMaybeAliased(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894159"></a>

## google::protobuf::internal::WireFormatLite::WriteBytesMaybeAliased

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 427 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteBytesMaybeAliased(int field_number,const std::string & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894160"></a>

## google::protobuf::internal::WireFormatLite::WriteGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 430 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteGroup(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894161"></a>

## google::protobuf::internal::WireFormatLite::WriteMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 432 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteMessage(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894162"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupMaybeToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 436 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteGroupMaybeToArray(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Like above, but these will check if the output stream has enough
space to write directly to a flat array.
```

<a id="sym-1894163"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageMaybeToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 438 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteMessageMaybeToArray(int field_number,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894164"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 446 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual(int field_number,const MessageType & value,io::CodedOutputStream * output)
```

Комментарий исходника

```
Like above, but de-virtualize the call to SerializeWithCachedSizes().  The
pointer must point at an instance of MessageType, *not* a subclass (or
the subclass must not override SerializeWithCachedSizes()).
```

<a id="sym-1894165"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 450 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual(int field_number,const MessageType & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894166"></a>

## google::protobuf::internal::WireFormatLite::WriteTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 455 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteTagToArray(int field_number,WireType type,uint8_t * target)
```

Комментарий исходника

```
Like above, but use only *ToArray methods of CodedOutputStream.
```

<a id="sym-1894167"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 460 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(int32_t value,uint8_t * target)
```

Употребления имени в той же области · [строка 1581](symbols-1895.md#sym-1894384)

Комментарий исходника

```
Write fields, without tags.
```

<a id="sym-1894168"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 462 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1587](symbols-1895.md#sym-1894385)

<a id="sym-1894169"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 464 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1593](symbols-1895.md#sym-1894386)

<a id="sym-1894170"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 466 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1599](symbols-1895.md#sym-1894387)

<a id="sym-1894171"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 468 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1605](symbols-1895.md#sym-1894388)

<a id="sym-1894172"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 470 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1611](symbols-1895.md#sym-1894389)

<a id="sym-1894173"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 472 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1617](symbols-1895.md#sym-1894390)

<a id="sym-1894174"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 474 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1623](symbols-1895.md#sym-1894391)

<a id="sym-1894175"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 476 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1629](symbols-1895.md#sym-1894392)

<a id="sym-1894176"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 478 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1635](symbols-1895.md#sym-1894393)

<a id="sym-1894177"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 480 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(float value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1640](symbols-1895.md#sym-1894394)

<a id="sym-1894178"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 482 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(double value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1646](symbols-1895.md#sym-1894395)

<a id="sym-1894179"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 484 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(bool value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1651](symbols-1895.md#sym-1894396)

<a id="sym-1894180"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 486 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(int value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1656](symbols-1895.md#sym-1894397)

<a id="sym-1894181"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 491 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

Комментарий исходника

```
Write fields, without tags.  These require that value.size() > 0.
```

<a id="sym-1894182"></a>

## google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 495 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1546](symbols-1895.md#sym-1894376) · [строка 1550](symbols-1895.md#sym-1894377) · [строка 1554](symbols-1895.md#sym-1894378) · [строка 1558](symbols-1895.md#sym-1894379)

<a id="sym-1894183"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 499 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1581](symbols-1895.md#sym-1894384)

<a id="sym-1894184"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 501 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1587](symbols-1895.md#sym-1894385)

<a id="sym-1894185"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 503 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1593](symbols-1895.md#sym-1894386)

<a id="sym-1894186"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 505 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1599](symbols-1895.md#sym-1894387)

<a id="sym-1894187"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 507 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1605](symbols-1895.md#sym-1894388)

<a id="sym-1894188"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 509 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1611](symbols-1895.md#sym-1894389)

<a id="sym-1894189"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 511 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1617](symbols-1895.md#sym-1894390)

<a id="sym-1894190"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 513 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1623](symbols-1895.md#sym-1894391)

<a id="sym-1894191"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 515 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1629](symbols-1895.md#sym-1894392)

<a id="sym-1894192"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 517 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1635](symbols-1895.md#sym-1894393)

<a id="sym-1894193"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 519 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(const RepeatedField<float> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1640](symbols-1895.md#sym-1894394)

<a id="sym-1894194"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 521 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(const RepeatedField<double> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1646](symbols-1895.md#sym-1894395)

<a id="sym-1894195"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 523 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(const RepeatedField<bool> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1651](symbols-1895.md#sym-1894396)

<a id="sym-1894196"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 525 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(const RepeatedField<int> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1656](symbols-1895.md#sym-1894397)

<a id="sym-1894197"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArrayWithField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 530 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArrayWithField(::google::protobuf::io::EpsCopyOutputStream * stream,int32_t value,uint8_t * target)
```

AST · строки 530–535

```
533 Записывает в target значение stream->EnsureSpace(target)
534 Возвращает WriteInt32ToArray(field_number, value, target)
```

<a id="sym-1894198"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArrayWithField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 538 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArrayWithField(::google::protobuf::io::EpsCopyOutputStream * stream,int64_t value,uint8_t * target)
```

AST · строки 538–543

```
541 Записывает в target значение stream->EnsureSpace(target)
542 Возвращает WriteInt64ToArray(field_number, value, target)
```

<a id="sym-1894199"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArrayWithField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 546 · function

```
PROTOBUF_NOINLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArrayWithField(::google::protobuf::io::EpsCopyOutputStream * stream,int value,uint8_t * target)
```

AST · строки 546–550

```
548 Записывает в target значение stream->EnsureSpace(target)
549 Возвращает WriteEnumToArray(field_number, value, target)
```

<a id="sym-1894200"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 552 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 534](symbols-1895.md#sym-1894197)

<a id="sym-1894201"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 555 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 542](symbols-1895.md#sym-1894198)

<a id="sym-1894202"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 558 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894203"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 561 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894204"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 564 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894205"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 567 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894206"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 570 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,uint32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894207"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 573 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,uint64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894208"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 576 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,int32_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894209"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 579 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,int64_t value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894210"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 582 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,float value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894211"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 585 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,double value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894212"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 588 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,bool value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894213"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 591 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,int value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 549](symbols-1895.md#sym-1894199)

<a id="sym-1894214"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 596 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveToArray(int field_number,const RepeatedField<T> & value,uint8_t * (* Writer)(int,T,uint8_t *),uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1679](symbols-1895.md#sym-1894399) · [строка 1683](symbols-1895.md#sym-1894400) · [строка 1687](symbols-1895.md#sym-1894401) · [строка 1691](symbols-1895.md#sym-1894402)

<a id="sym-1894215"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 600 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 534](symbols-1895.md#sym-1894197)

<a id="sym-1894216"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 602 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 542](symbols-1895.md#sym-1894198)

<a id="sym-1894217"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 604 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894218"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 606 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894219"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 608 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894220"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 610 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894221"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 612 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894222"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 614 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894223"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 616 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894224"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 618 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894225"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 620 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,const RepeatedField<float> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894226"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 622 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,const RepeatedField<double> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894227"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 624 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,const RepeatedField<bool> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894228"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 626 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,const RepeatedField<int> & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 549](symbols-1895.md#sym-1894199)

<a id="sym-1894229"></a>

## google::protobuf::internal::WireFormatLite::WriteStringToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 629 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteStringToArray(int field_number,const std::string & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894230"></a>

## google::protobuf::internal::WireFormatLite::WriteBytesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 631 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteBytesToArray(int field_number,const std::string & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894231"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 639 · prototype

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteGroup(int field_number,const MessageLite & value,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Комментарий исходника

```
Whether to serialize deterministically (e.g., map keys are
sorted) is a property of a CodedOutputStream, and in the process
of serialization, the "ToArray" variants may be invoked.  But they don't
have a CodedOutputStream available, so they get an additional parameter
telling them whether to serialize deterministically.
```

<a id="sym-1894232"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 642 · prototype

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteMessage(int field_number,const MessageLite & value,int cached_size,uint8_t * target,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 676](symbols-1895.md#sym-1894236)

<a id="sym-1894233"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 649 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray(int field_number,const MessageType & value,uint8_t * target)
```

Комментарий исходника

```
Like above, but de-virtualize the call to SerializeWithCachedSizes().
```

<a id="sym-1894234"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 652 · prototype

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray(int field_number,const MessageType & value,uint8_t * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894235"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 657 · function

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteGroupToArray(int field_number,const MessageLite & value,uint8_t * target)
```

AST · строки 657–666

```
659 Объявляет — io::EpsCopyOutputStream stream( target, value.GetCachedSize() + static_cast<int>(2 * io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(field_number) << 3)), io::CodedOutputStream::IsDefaultSerializationDeterministic());
665 Возвращает InternalWriteGroup(field_number, value, target, &stream)
```

<a id="sym-1894236"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 667 · function

```
PROTOBUF_NDEBUG_INLINE uint8_t * google::protobuf::internal::WireFormatLite::WriteMessageToArray(int field_number,const MessageLite & value,uint8_t * target)
```

AST · строки 667–678

```
669 Объявляет — int size = value.GetCachedSize();
670 Объявляет — io::EpsCopyOutputStream stream( target, size + static_cast<int>(io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(field_number) << 3) + io::CodedOutputStream::VarintSize32(size)), io::CodedOutputStream::IsDefaultSerializationDeterministic());
676 Возвращает InternalWriteMessage(field_number, value, value.GetCachedSize(), target, &stream)
```

<a id="sym-1894237"></a>

## google::protobuf::internal::WireFormatLite::Int32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 684 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32Size(int32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894417)

Комментарий исходника

```
Compute the byte size of a field.  The XxSize() functions do NOT include
the tag, so you must also call TagSize().  (This is because, for repeated
fields, you should only call TagSize() once and multiply it by the element
count, but you may have to call XxSize() for each individual element.)
```

<a id="sym-1894238"></a>

## google::protobuf::internal::WireFormatLite::Int64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 685 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64Size(int64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894418)

<a id="sym-1894239"></a>

## google::protobuf::internal::WireFormatLite::UInt32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 686 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32Size(uint32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894419)

<a id="sym-1894240"></a>

## google::protobuf::internal::WireFormatLite::UInt64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 687 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64Size(uint64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894420)

<a id="sym-1894241"></a>

## google::protobuf::internal::WireFormatLite::SInt32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 688 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32Size(int32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894421)

<a id="sym-1894242"></a>

## google::protobuf::internal::WireFormatLite::SInt64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 689 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64Size(int64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894422)

<a id="sym-1894243"></a>

## google::protobuf::internal::WireFormatLite::EnumSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 690 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSize(int value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894423)

<a id="sym-1894244"></a>

## google::protobuf::internal::WireFormatLite::Int32SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 691 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32SizePlusOne(int32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894424)

<a id="sym-1894245"></a>

## google::protobuf::internal::WireFormatLite::Int64SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 692 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64SizePlusOne(int64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894425)

<a id="sym-1894246"></a>

## google::protobuf::internal::WireFormatLite::UInt32SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 693 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32SizePlusOne(uint32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894426)

<a id="sym-1894247"></a>

## google::protobuf::internal::WireFormatLite::UInt64SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 694 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64SizePlusOne(uint64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894427)

<a id="sym-1894248"></a>

## google::protobuf::internal::WireFormatLite::SInt32SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 695 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32SizePlusOne(int32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894428)

<a id="sym-1894249"></a>

## google::protobuf::internal::WireFormatLite::SInt64SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 696 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64SizePlusOne(int64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894429)

<a id="sym-1894250"></a>

## google::protobuf::internal::WireFormatLite::EnumSizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 697 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSizePlusOne(int value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894430)

<a id="sym-1894251"></a>

## google::protobuf::internal::WireFormatLite::Int32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 699 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32Size(const RepeatedField<int32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894252"></a>

## google::protobuf::internal::WireFormatLite::Int64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 700 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64Size(const RepeatedField<int64_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894253"></a>

## google::protobuf::internal::WireFormatLite::UInt32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 701 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32Size(const RepeatedField<uint32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894254"></a>

## google::protobuf::internal::WireFormatLite::UInt64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 702 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64Size(const RepeatedField<uint64_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894255"></a>

## google::protobuf::internal::WireFormatLite::SInt32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 703 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32Size(const RepeatedField<int32_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894256"></a>

## google::protobuf::internal::WireFormatLite::SInt64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 704 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64Size(const RepeatedField<int64_t> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894257"></a>

## google::protobuf::internal::WireFormatLite::EnumSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 705 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSize(const RepeatedField<int> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894258"></a>

## google::protobuf::internal::WireFormatLite::Int32SizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 707 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int32SizeWithPackedTagSize(const RepeatedField<int32_t> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894259"></a>

## google::protobuf::internal::WireFormatLite::Int64SizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 710 · prototype

```
size_t google::protobuf::internal::WireFormatLite::Int64SizeWithPackedTagSize(const RepeatedField<int64_t> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894260"></a>

## google::protobuf::internal::WireFormatLite::UInt32SizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 713 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt32SizeWithPackedTagSize(const RepeatedField<uint32_t> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894261"></a>

## google::protobuf::internal::WireFormatLite::UInt64SizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 716 · prototype

```
size_t google::protobuf::internal::WireFormatLite::UInt64SizeWithPackedTagSize(const RepeatedField<uint64_t> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894262"></a>

## google::protobuf::internal::WireFormatLite::SInt32SizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 719 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt32SizeWithPackedTagSize(const RepeatedField<int32_t> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894263"></a>

## google::protobuf::internal::WireFormatLite::SInt64SizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 722 · prototype

```
size_t google::protobuf::internal::WireFormatLite::SInt64SizeWithPackedTagSize(const RepeatedField<int64_t> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894264"></a>

## google::protobuf::internal::WireFormatLite::EnumSizeWithPackedTagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 725 · prototype

```
size_t google::protobuf::internal::WireFormatLite::EnumSizeWithPackedTagSize(const RepeatedField<int> & value,size_t tag_size,const internal::CachedSize & cached_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894265"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 738 · prototype

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const std::string & value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894431)

<a id="sym-1894266"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 739 · prototype

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const absl::Cord & value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894434)

<a id="sym-1894267"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 740 · prototype

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const std::string & value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894432)

<a id="sym-1894268"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 741 · prototype

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const absl::Cord & value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894433)

<a id="sym-1894269"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 742 · prototype

```
size_t google::protobuf::internal::WireFormatLite::StringSize(absl::string_view value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894435)

<a id="sym-1894270"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 743 · prototype

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(absl::string_view value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894436)

<a id="sym-1894271"></a>

## google::protobuf::internal::WireFormatLite::GroupSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 746 · prototype

```
size_t google::protobuf::internal::WireFormatLite::GroupSize(const MessageType & value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894437)

<a id="sym-1894272"></a>

## google::protobuf::internal::WireFormatLite::MessageSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 748 · prototype

```
size_t google::protobuf::internal::WireFormatLite::MessageSize(const MessageType & value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894438)

<a id="sym-1894273"></a>

## google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 754 · prototype

```
size_t google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual(const MessageType & value)
```

Комментарий исходника

```
Like above, but de-virtualize the call to ByteSize().  The
pointer must point at an instance of MessageType, *not* a subclass (or
the subclass must not override ByteSize()).
```

<a id="sym-1894274"></a>

## google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 756 · prototype

```
size_t google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual(const MessageType & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894275"></a>

## google::protobuf::internal::WireFormatLite::LengthDelimitedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 760 · prototype

```
size_t google::protobuf::internal::WireFormatLite::LengthDelimitedSize(size_t length)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894441)

Комментарий исходника

```
Given the length of data, calculate the byte size of the data on the
wire if we encode the data as a length delimited field.
```

<a id="sym-1894276"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 767 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
A helper method for the repeated primitive reader. This method has
optimizations for primitive types that have fixed size on the wire, and
can be read using potentially faster paths.
```

<a id="sym-1894277"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 773 · prototype

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive(io::CodedInputStream * input,RepeatedField<CType> * value)
```

Комментарий исходника

```
Like ReadRepeatedFixedSizePrimitive but for packed primitive fields.
```

<a id="sym-1894278"></a>

## google::protobuf::internal::WireFormatLite::WriteSubMessageMaybeToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 778 · prototype

```
void google::protobuf::internal::WireFormatLite::WriteSubMessageMaybeToArray(int size,const MessageLite & value,io::CodedOutputStream * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894279"></a>

## google::protobuf::internal::FieldSkipper::FieldSkipper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 788 · prototype

```
google::protobuf::internal::FieldSkipper::FieldSkipper()
```

Явное объявление · строки 788–788

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1894280"></a>

## google::protobuf::internal::FieldSkipper::~FieldSkipper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 789 · prototype

```
google::protobuf::internal::FieldSkipper::~FieldSkipper()
```

Явное объявление · строки 789–789

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1894281"></a>

## google::protobuf::internal::FieldSkipper::SkipField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 792 · prototype

```
bool google::protobuf::internal::FieldSkipper::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
Skip a field whose tag has already been consumed.
```

<a id="sym-1894282"></a>

## google::protobuf::internal::FieldSkipper::SkipMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 796 · prototype

```
bool google::protobuf::internal::FieldSkipper::SkipMessage(io::CodedInputStream * input)
```

Комментарий исходника

```
Skip an entire message or group, up to an end-group tag (which is consumed)
or end-of-stream.
```

<a id="sym-1894283"></a>

## google::protobuf::internal::FieldSkipper::SkipUnknownEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 801 · prototype

```
void google::protobuf::internal::FieldSkipper::SkipUnknownEnum(int field_number,int value)
```

Комментарий исходника

```
Deal with an already-parsed unrecognized enum value.  The default
implementation does nothing, but the UnknownFieldSet-based implementation
saves it as an unknown varint.
```

<a id="sym-1894284"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::CodedOutputStreamFieldSkipper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 808 · function

```
google::protobuf::internal::CodedOutputStreamFieldSkipper::CodedOutputStreamFieldSkipper(io::CodedOutputStream * unknown_fields)
```

AST · строки 808–809

```
809 Инициализирует — : unknown_fields_(unknown_fields)
809 Пустое тело функции.
```

<a id="sym-1894285"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::~CodedOutputStreamFieldSkipper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 810 · prototype

```
google::protobuf::internal::CodedOutputStreamFieldSkipper::~CodedOutputStreamFieldSkipper()
```

Явное объявление · строки 810–810

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1894286"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 813 · prototype

```
bool google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipField(io::CodedInputStream * input,uint32_t tag)
```

Комментарий исходника

```
implements FieldSkipper -----------------------------------------
```

<a id="sym-1894287"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 814 · prototype

```
bool google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipMessage(io::CodedInputStream * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894288"></a>

## google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipUnknownEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 815 · prototype

```
void google::protobuf::internal::CodedOutputStreamFieldSkipper::SkipUnknownEnum(int field_number,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894289"></a>

## google::protobuf::internal::WireFormatLite::FieldTypeToCppType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 823 · function

```
WireFormatLite::CppType google::protobuf::internal::WireFormatLite::FieldTypeToCppType(FieldType type)
```

Возвращает результат индексирования kFieldTypeToCppTypeMap значением type. Проверка допустимости индекса внутри оператора [] зависит от типа kFieldTypeToCppTypeMap.

AST · строки 823–826

```
825 Возвращает kFieldTypeToCppTypeMap[type]
```

<a id="sym-1894290"></a>

## google::protobuf::internal::WireFormatLite::MakeTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 828 · function

```
uint32_t google::protobuf::internal::WireFormatLite::MakeTag(int field_number,WireType type)
```

Возвращает результат GOOGLE_PROTOBUF_WIRE_FORMAT_MAKE_TAG с аргументами field_number, type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает GOOGLE_PROTOBUF_WIRE_FORMAT_MAKE_TAG(field_number, type)
```

<a id="sym-1894291"></a>

## google::protobuf::internal::WireFormatLite::GetTagWireType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 833 · function

```
WireFormatLite::WireType google::protobuf::internal::WireFormatLite::GetTagWireType(uint32_t tag)
```

AST · строки 833–835

```
834 Возвращает static_cast<WireType>(tag & kTagTypeMask)
```

<a id="sym-1894292"></a>

## google::protobuf::internal::WireFormatLite::GetTagFieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 837 · function

```
int google::protobuf::internal::WireFormatLite::GetTagFieldNumber(uint32_t tag)
```

AST · строки 837–839

```
838 Возвращает static_cast<int>(tag >> kTagTypeBits)
```

<a id="sym-1894293"></a>

## google::protobuf::internal::WireFormatLite::TagSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 841 · function

```
size_t google::protobuf::internal::WireFormatLite::TagSize(int field_number,WireFormatLite::FieldType type)
```

AST · строки 841–851

```
843 Объявляет — size_t result = io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(field_number << kTagTypeBits));
845 Если (type == TYPE_GROUP)
847   Возвращает result * 2
848 Иначе
849   Возвращает result
```

<a id="sym-1894294"></a>

## google::protobuf::internal::WireFormatLite::EncodeFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 853 · function

```
uint32_t google::protobuf::internal::WireFormatLite::EncodeFloat(float value)
```

AST · строки 853–855

```
854 Возвращает absl::bit_cast<uint32_t>(value)
```

<a id="sym-1894295"></a>

## google::protobuf::internal::WireFormatLite::DecodeFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 857 · function

```
float google::protobuf::internal::WireFormatLite::DecodeFloat(uint32_t value)
```

AST · строки 857–859

```
858 Возвращает absl::bit_cast<float>(value)
```

<a id="sym-1894296"></a>

## google::protobuf::internal::WireFormatLite::EncodeDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 861 · function

```
uint64_t google::protobuf::internal::WireFormatLite::EncodeDouble(double value)
```

AST · строки 861–863

```
862 Возвращает absl::bit_cast<uint64_t>(value)
```

<a id="sym-1894297"></a>

## google::protobuf::internal::WireFormatLite::DecodeDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 865 · function

```
double google::protobuf::internal::WireFormatLite::DecodeDouble(uint64_t value)
```

AST · строки 865–867

```
866 Возвращает absl::bit_cast<double>(value)
```

<a id="sym-1894298"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 893 · function

```
uint32_t google::protobuf::internal::WireFormatLite::ZigZagEncode32(int32_t n)
```

AST · строки 893–897

```
896 Возвращает (static_cast<uint32_t>(n) << 1) ^ static_cast<uint32_t>(n >> 31)
```

<a id="sym-1894299"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 899 · function

```
int32_t google::protobuf::internal::WireFormatLite::ZigZagDecode32(uint32_t n)
```

AST · строки 899–902

```
901 Возвращает static_cast<int32_t>((n >> 1) ^ (~(n & 1) + 1))
```

<a id="sym-1894300"></a>

## google::protobuf::internal::WireFormatLite::ZigZagEncode64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 904 · function

```
uint64_t google::protobuf::internal::WireFormatLite::ZigZagEncode64(int64_t n)
```

AST · строки 904–908

```
907 Возвращает (static_cast<uint64_t>(n) << 1) ^ static_cast<uint64_t>(n >> 63)
```

<a id="sym-1894301"></a>

## google::protobuf::internal::WireFormatLite::ZigZagDecode64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 910 · function

```
int64_t google::protobuf::internal::WireFormatLite::ZigZagDecode64(uint64_t n)
```

AST · строки 910–913

```
912 Возвращает static_cast<int64_t>((n >> 1) ^ (~(n & 1) + 1))
```

<a id="sym-1894302"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 918 · function

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string * value)
```

Возвращает результат ReadBytes с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает ReadBytes(input, value)
```

<a id="sym-1894303"></a>

## google::protobuf::internal::WireFormatLite::ReadString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 923 · function

```
bool google::protobuf::internal::WireFormatLite::ReadString(io::CodedInputStream * input,std::string ** p)
```

Возвращает результат ReadBytes с аргументами input, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–926

```
925 Возвращает ReadBytes(input, p)
```

<a id="sym-1894304"></a>

## google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 928 · function

```
uint8_t * google::protobuf::internal::InternalSerializeUnknownMessageSetItemsToArray(const std::string & unknown_fields,uint8_t * target,io::EpsCopyOutputStream * stream)
```

AST · строки 928–933

```
931 Возвращает stream->WriteRaw(unknown_fields.data(), static_cast<int>(unknown_fields.size()), target)
```

<a id="sym-1894305"></a>

## google::protobuf::internal::ComputeUnknownMessageSetItemsSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 935 · function

```
size_t google::protobuf::internal::ComputeUnknownMessageSetItemsSize(const std::string & unknown_fields)
```

Возвращает результат unknown_fields.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–938

```
937 Возвращает unknown_fields.size()
```

<a id="sym-1894306"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 943 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int32_t * value)
```

Границы Ctags · строки 943–949

```
945 Объявляет — uint32_t temp;
946 Если (!input->ReadVarint32(&temp))
946   Возвращает false
947 Записывает в *value значение static_cast<int32_t>(temp)
948 Возвращает true
```

<a id="sym-1894307"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 951 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int64_t * value)
```

Границы Ctags · строки 951–957

```
953 Объявляет — uint64_t temp;
954 Если (!input->ReadVarint64(&temp))
954   Возвращает false
955 Записывает в *value значение static_cast<int64_t>(temp)
956 Возвращает true
```

<a id="sym-1894308"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 960 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint32_t * value)
```

Возвращает результат input->ReadVarint32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 960–963

```
962 Возвращает input->ReadVarint32(value)
```

<a id="sym-1894309"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 966 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint64_t * value)
```

Возвращает результат input->ReadVarint64 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 966–969

```
968 Возвращает input->ReadVarint64(value)
```

<a id="sym-1894310"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 971 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int32_t * value)
```

Границы Ctags · строки 971–977

```
973 Объявляет — uint32_t temp;
974 Если (!input->ReadVarint32(&temp))
974   Возвращает false
975 Записывает в *value значение ZigZagDecode32(temp)
976 Возвращает true
```

<a id="sym-1894311"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 979 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int64_t * value)
```

Границы Ctags · строки 979–985

```
981 Объявляет — uint64_t temp;
982 Если (!input->ReadVarint64(&temp))
982   Возвращает false
983 Записывает в *value значение ZigZagDecode64(temp)
984 Возвращает true
```

<a id="sym-1894312"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 988 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint32_t * value)
```

Возвращает результат input->ReadLittleEndian32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 988–991

```
990 Возвращает input->ReadLittleEndian32(value)
```

<a id="sym-1894313"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 994 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,uint64_t * value)
```

Возвращает результат input->ReadLittleEndian64 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 994–997

```
996 Возвращает input->ReadLittleEndian64(value)
```

<a id="sym-1894314"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1000 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int32_t * value)
```

Границы Ctags · строки 1000–1006

```
1002 Объявляет — uint32_t temp;
1003 Если (!input->ReadLittleEndian32(&temp))
1003   Возвращает false
1004 Записывает в *value значение static_cast<int32_t>(temp)
1005 Возвращает true
```

<a id="sym-1894315"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1009 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int64_t * value)
```

Границы Ctags · строки 1009–1015

```
1011 Объявляет — uint64_t temp;
1012 Если (!input->ReadLittleEndian64(&temp))
1012   Возвращает false
1013 Записывает в *value значение static_cast<int64_t>(temp)
1014 Возвращает true
```

<a id="sym-1894316"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1017 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,float * value)
```

Границы Ctags · строки 1017–1023

```
1019 Объявляет — uint32_t temp;
1020 Если (!input->ReadLittleEndian32(&temp))
1020   Возвращает false
1021 Записывает в *value значение DecodeFloat(temp)
1022 Возвращает true
```

<a id="sym-1894317"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1025 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,double * value)
```

Границы Ctags · строки 1025–1031

```
1027 Объявляет — uint64_t temp;
1028 Если (!input->ReadLittleEndian64(&temp))
1028   Возвращает false
1029 Записывает в *value значение DecodeDouble(temp)
1030 Возвращает true
```

<a id="sym-1894318"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1033 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,bool * value)
```

Границы Ctags · строки 1033–1039

```
1035 Объявляет — uint64_t temp;
1036 Если (!input->ReadVarint64(&temp))
1036   Возвращает false
1037 Записывает в *value значение temp != 0
1038 Возвращает true
```

<a id="sym-1894319"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1041 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPrimitive(io::CodedInputStream * input,int * value)
```

Границы Ctags · строки 1041–1047

```
1043 Объявляет — uint32_t temp;
1044 Если (!input->ReadVarint32(&temp))
1044   Возвращает false
1045 Записывает в *value значение static_cast<int>(temp)
1046 Возвращает true
```

<a id="sym-1894320"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1051 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,uint32_t * value)
```

Возвращает результат io::CodedInputStream::ReadLittleEndian32FromArray с аргументами buffer, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1051–1054

```
1053 Возвращает io::CodedInputStream::ReadLittleEndian32FromArray(buffer, value)
```

<a id="sym-1894321"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1057 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,uint64_t * value)
```

Возвращает результат io::CodedInputStream::ReadLittleEndian64FromArray с аргументами buffer, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1057–1060

```
1059 Возвращает io::CodedInputStream::ReadLittleEndian64FromArray(buffer, value)
```

<a id="sym-1894322"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1063 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,int32_t * value)
```

Границы Ctags · строки 1063–1069

```
1065 Объявляет — uint32_t temp;
1066 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian32FromArray(buffer, &temp)
1067 Записывает в *value значение static_cast<int32_t>(temp)
1068 Возвращает buffer
```

<a id="sym-1894323"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1072 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,int64_t * value)
```

Границы Ctags · строки 1072–1078

```
1074 Объявляет — uint64_t temp;
1075 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian64FromArray(buffer, &temp)
1076 Записывает в *value значение static_cast<int64_t>(temp)
1077 Возвращает buffer
```

<a id="sym-1894324"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1081 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,float * value)
```

Границы Ctags · строки 1081–1087

```
1083 Объявляет — uint32_t temp;
1084 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian32FromArray(buffer, &temp)
1085 Записывает в *value значение DecodeFloat(temp)
1086 Возвращает buffer
```

<a id="sym-1894325"></a>

## google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1090 · function

```
const uint8_t * google::protobuf::internal::WireFormatLite::ReadPrimitiveFromArray(const uint8_t * buffer,double * value)
```

Границы Ctags · строки 1090–1096

```
1092 Объявляет — uint64_t temp;
1093 Записывает в buffer значение io::CodedInputStream::ReadLittleEndian64FromArray(buffer, &temp)
1094 Записывает в *value значение DecodeDouble(temp)
1095 Возвращает buffer
```

<a id="sym-1894326"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1099 · function

```
bool google::protobuf::internal::WireFormatLite::ReadRepeatedPrimitive(int,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1099–1112

```
1102 Объявляет — CType value;
1103 Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1103   Возвращает false
1104 Вызывает values->Add(value)
1105 Объявляет — int elements_already_reserved = values->Capacity() - values->size();
1106 Цикл с условием — while (elements_already_reserved > 0 && input->ExpectTag(tag))
1107   Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1107     Возвращает false
1108   Вызывает values->AddAlreadyReserved(value)
1109   Операция — elements_already_reserved--
1111 Возвращает true
```

<a id="sym-1894327"></a>

## google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1115 · function

```
bool google::protobuf::internal::WireFormatLite::ReadRepeatedFixedSizePrimitive(int tag_size,uint32_t tag,io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1115–1157

```
1118 Вызывает ABSL_DCHECK_EQ(UInt32Size(tag), static_cast<size_t>(tag_size))
1119 Объявляет — CType value;
1120 Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1120   Возвращает false
1121 Вызывает values->Add(value)
1132 Объявляет — const void* void_pointer;
1133 Объявляет — int size;
1134 Вызывает input->GetDirectBufferPointerInline(&void_pointer, &size)
1135 Если (size > 0)
1136   Объявляет — const uint8_t* buffer = reinterpret_cast<const uint8_t*>(void_pointer);
1138   Объявляет — const int per_value_size = tag_size + static_cast<int>(sizeof(value));
1141   Объявляет — int elements_available = (std::min)(values->Capacity() - values->size(), size / per_value_size);
1143   Объявляет — int num_read = 0;
1144   Цикл с условием — while (num_read < elements_available && (buffer = io::CodedInputStream::ExpectTagFromArray(buffer, tag)) != nullptr)
1147     Записывает в buffer значение ReadPrimitiveFromArray<CType, DeclaredType>(buffer, &value)
1148     Вызывает values->AddAlreadyReserved(value)
1149     Операция — ++num_read
1151   Объявляет — const int read_bytes = num_read * per_value_size;
1152   Если (read_bytes > 0)
1153     Вызывает input->Skip(read_bytes)
1156 Возвращает true
```

<a id="sym-1894328"></a>

## google::protobuf::internal::READ_REPEATED_FIXED_SIZE_PRIMITIVE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1172 · function

```
google::protobuf::internal::READ_REPEATED_FIXED_SIZE_PRIMITIVE(uint32_t,TYPE_FIXED32)
```

Границы Ctags · строки 1172–1187

```
1185 Возвращает ReadRepeatedPrimitive<CType, DeclaredType>(tag_size, tag, input, value)
```

<a id="sym-1894329"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1190 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPackedPrimitive(io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1190–1202

```
1192 Объявляет — int length;
1193 Если (!input->ReadVarintSizeAsInt(&length))
1193   Возвращает false
1194 Объявляет — io::CodedInputStream::Limit limit = input->PushLimit(length);
1195 Цикл с условием — while (input->BytesUntilLimit() > 0)
1196   Объявляет — CType value;
1197   Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1197     Возвращает false
1198   Вызывает values->Add(value)
1200 Вызывает input->PopLimit(limit)
1201 Возвращает true
```

<a id="sym-1894330"></a>

## google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1205 · function

```
bool google::protobuf::internal::WireFormatLite::ReadPackedFixedSizePrimitive(io::CodedInputStream * input,RepeatedField<CType> * values)
```

AST · строки 1205–1262

```
1207 Объявляет — int length;
1208 Если (!input->ReadVarintSizeAsInt(&length))
1208   Возвращает false
1209 Объявляет — const int old_entries = values->size();
1210 Объявляет — const int new_entries = length / static_cast<int>(sizeof(CType));
1211 Объявляет — const int new_bytes = new_entries * static_cast<int>(sizeof(CType));
1212 Если (new_bytes != length)
1212   Возвращает false
1225 Объявляет — int64_t bytes_limit = input->BytesUntilTotalBytesLimit();
1226 Если (bytes_limit == -1)
1227   Записывает в bytes_limit значение input->BytesUntilLimit()
1228 Иначе
1230   Записывает в bytes_limit значение (std::min)(bytes_limit, static_cast<int64_t>(input->BytesUntilLimit()))
1233 Если (bytes_limit >= new_bytes)
1235   Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN)
1236     Вызывает values->Resize(old_entries + new_entries, 0)
1238     Объявляет — void* dest = reinterpret_cast<void*>(values->mutable_data() + old_entries);
1239     Если (!input->ReadRaw(dest, new_bytes))
1240       Вызывает values->Truncate(old_entries)
1241       Возвращает false
1243     Ветка препроцессора — #else
1244       Вызывает values->Reserve(old_entries + new_entries)
1245       Объявляет — CType value;
1246       Цикл — for (int i = 0; i < new_entries; ++i)
1247         Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1247           Возвращает false
1248         Вызывает values->AddAlreadyReserved(value)
1251 Иначе
1255   Объявляет — CType value;
1256   Цикл — for (int i = 0; i < new_entries; ++i)
1257     Если (!ReadPrimitive<CType, DeclaredType>(input, &value))
1257       Возвращает false
1258     Вызывает values->Add(value)
1261 Возвращает true
```

<a id="sym-1894331"></a>

## google::protobuf::internal::READ_REPEATED_PACKED_FIXED_SIZE_PRIMITIVE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1276 · function

```
google::protobuf::internal::READ_REPEATED_PACKED_FIXED_SIZE_PRIMITIVE(uint32_t,TYPE_FIXED32)
```

Границы Ctags · строки 1276–1289

```
1288 Возвращает ReadPackedPrimitive<CType, DeclaredType>(input, values)
```

<a id="sym-1894332"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1291 · function

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,absl::Cord * value)
```

AST · строки 1291–1295

```
1293 Объявляет — int length;
1294 Возвращает input->ReadVarintSizeAsInt(&length) && input->ReadCord(value, length)
```

<a id="sym-1894333"></a>

## google::protobuf::internal::WireFormatLite::ReadBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1297 · function

```
bool google::protobuf::internal::WireFormatLite::ReadBytes(io::CodedInputStream * input,absl::Cord ** p)
```

Возвращает результат ReadBytes с аргументами input, *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1300

```
1299 Возвращает ReadBytes(input, *p)
```

<a id="sym-1894334"></a>

## google::protobuf::internal::WireFormatLite::ReadGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1304 · function

```
bool google::protobuf::internal::WireFormatLite::ReadGroup(int field_number,io::CodedInputStream * input,MessageType * value)
```

AST · строки 1304–1315

```
1307 Если (!input->IncrementRecursionDepth())
1307   Возвращает false
1308 Если (!value->MergePartialFromCodedStream(input))
1308   Возвращает false
1309 Вызывает input->UnsafeDecrementRecursionDepth()
1311 Если (!input->LastTagWas(MakeTag(field_number, WIRETYPE_END_GROUP)))
1312   Возвращает false
1314 Возвращает true
```

<a id="sym-1894335"></a>

## google::protobuf::internal::WireFormatLite::ReadMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1317 · function

```
bool google::protobuf::internal::WireFormatLite::ReadMessage(io::CodedInputStream * input,MessageType * value)
```

AST · строки 1317–1327

```
1319 Объявляет — int length;
1320 Если (!input->ReadVarintSizeAsInt(&length))
1320   Возвращает false
1321 Объявляет — std::pair<io::CodedInputStream::Limit, int> p = input->IncrementRecursionDepthAndPushLimit(length);
1323 Если (p.second < 0 || !value->MergePartialFromCodedStream(input))
1323   Возвращает false
1326 Возвращает input->DecrementRecursionDepthAndPopLimit(p.first)
```

<a id="sym-1894336"></a>

## google::protobuf::internal::WireFormatLite::WriteTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1331 · function

```
void google::protobuf::internal::WireFormatLite::WriteTag(int field_number,WireType type,io::CodedOutputStream * output)
```

AST · строки 1331–1334

```
1333 Вызывает output->WriteTag(MakeTag(field_number, type))
```

<a id="sym-1894337"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1336 · function

```
void google::protobuf::internal::WireFormatLite::WriteInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32SignExtended с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1336–1339

```
1338 Вызывает output->WriteVarint32SignExtended(value)
```

<a id="sym-1894338"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1340 · function

```
void google::protobuf::internal::WireFormatLite::WriteInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

AST · строки 1340–1343

```
1342 Вызывает output->WriteVarint64(static_cast<uint64_t>(value))
```

<a id="sym-1894339"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1344 · function

```
void google::protobuf::internal::WireFormatLite::WriteUInt32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1344–1347

```
1346 Вызывает output->WriteVarint32(value)
```

<a id="sym-1894340"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1348 · function

```
void google::protobuf::internal::WireFormatLite::WriteUInt64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint64 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1348–1351

```
1350 Вызывает output->WriteVarint64(value)
```

<a id="sym-1894341"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1352 · function

```
void google::protobuf::internal::WireFormatLite::WriteSInt32NoTag(int32_t value,io::CodedOutputStream * output)
```

AST · строки 1352–1355

```
1354 Вызывает output->WriteVarint32(ZigZagEncode32(value))
```

<a id="sym-1894342"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1356 · function

```
void google::protobuf::internal::WireFormatLite::WriteSInt64NoTag(int64_t value,io::CodedOutputStream * output)
```

AST · строки 1356–1359

```
1358 Вызывает output->WriteVarint64(ZigZagEncode64(value))
```

<a id="sym-1894343"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1360 · function

```
void google::protobuf::internal::WireFormatLite::WriteFixed32NoTag(uint32_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteLittleEndian32 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1360–1363

```
1362 Вызывает output->WriteLittleEndian32(value)
```

<a id="sym-1894344"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1364 · function

```
void google::protobuf::internal::WireFormatLite::WriteFixed64NoTag(uint64_t value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteLittleEndian64 с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1364–1367

```
1366 Вызывает output->WriteLittleEndian64(value)
```

<a id="sym-1894345"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1368 · function

```
void google::protobuf::internal::WireFormatLite::WriteSFixed32NoTag(int32_t value,io::CodedOutputStream * output)
```

AST · строки 1368–1371

```
1370 Вызывает output->WriteLittleEndian32(static_cast<uint32_t>(value))
```

<a id="sym-1894346"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1372 · function

```
void google::protobuf::internal::WireFormatLite::WriteSFixed64NoTag(int64_t value,io::CodedOutputStream * output)
```

AST · строки 1372–1375

```
1374 Вызывает output->WriteLittleEndian64(static_cast<uint64_t>(value))
```

<a id="sym-1894347"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1376 · function

```
void google::protobuf::internal::WireFormatLite::WriteFloatNoTag(float value,io::CodedOutputStream * output)
```

AST · строки 1376–1379

```
1378 Вызывает output->WriteLittleEndian32(EncodeFloat(value))
```

<a id="sym-1894348"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1380 · function

```
void google::protobuf::internal::WireFormatLite::WriteDoubleNoTag(double value,io::CodedOutputStream * output)
```

AST · строки 1380–1383

```
1382 Вызывает output->WriteLittleEndian64(EncodeDouble(value))
```

<a id="sym-1894349"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1384 · function

```
void google::protobuf::internal::WireFormatLite::WriteBoolNoTag(bool value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32 с аргументами value ? 1 : 0. Сам вызов записан как отдельная инструкция.

AST · строки 1384–1387

```
1386 Вызывает output->WriteVarint32(value ? 1 : 0)
```

<a id="sym-1894350"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1388 · function

```
void google::protobuf::internal::WireFormatLite::WriteEnumNoTag(int value,io::CodedOutputStream * output)
```

Передаёт управление output->WriteVarint32SignExtended с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1391

```
1390 Вызывает output->WriteVarint32SignExtended(value)
```

<a id="sym-1894351"></a>

## google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1396 · function

```
void google::protobuf::internal::WireFormatLite::WriteGroupNoVirtual(int field_number,const MessageType_WorkAroundCppLookupDefect & value,io::CodedOutputStream * output)
```

AST · строки 1396–1402

```
1399 Вызывает WriteTag(field_number, WIRETYPE_START_GROUP, output)
1400 Вызывает value.MessageType_WorkAroundCppLookupDefect::SerializeWithCachedSizes(output)
1401 Вызывает WriteTag(field_number, WIRETYPE_END_GROUP, output)
```

<a id="sym-1894352"></a>

## google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1404 · function

```
void google::protobuf::internal::WireFormatLite::WriteMessageNoVirtual(int field_number,const MessageType_WorkAroundCppLookupDefect & value,io::CodedOutputStream * output)
```

AST · строки 1404–1411

```
1407 Вызывает WriteTag(field_number, WIRETYPE_LENGTH_DELIMITED, output)
1408 Вызывает output->WriteVarint32( value.MessageType_WorkAroundCppLookupDefect::GetCachedSize())
1410 Вызывает value.MessageType_WorkAroundCppLookupDefect::SerializeWithCachedSizes(output)
```

<a id="sym-1894353"></a>

## google::protobuf::internal::WireFormatLite::WriteTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1415 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteTagToArray(int field_number,WireType type,uint8_t * target)
```

AST · строки 1415–1419

```
1417 Возвращает io::CodedOutputStream::WriteTagToArray(MakeTag(field_number, type), target)
```

<a id="sym-1894354"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1421 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(int32_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32SignExtendedToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает io::CodedOutputStream::WriteVarint32SignExtendedToArray(value, target)
```

<a id="sym-1894355"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1425 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(int64_t value,uint8_t * target)
```

AST · строки 1425–1429

```
1427 Возвращает io::CodedOutputStream::WriteVarint64ToArray( static_cast<uint64_t>(value), target)
```

<a id="sym-1894356"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1430 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(uint32_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1430–1433

```
1432 Возвращает io::CodedOutputStream::WriteVarint32ToArray(value, target)
```

<a id="sym-1894357"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1434 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(uint64_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint64ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1434–1437

```
1436 Возвращает io::CodedOutputStream::WriteVarint64ToArray(value, target)
```

<a id="sym-1894358"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1438 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(int32_t value,uint8_t * target)
```

AST · строки 1438–1442

```
1440 Возвращает io::CodedOutputStream::WriteVarint32ToArray(ZigZagEncode32(value), target)
```

<a id="sym-1894359"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1443 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(int64_t value,uint8_t * target)
```

AST · строки 1443–1447

```
1445 Возвращает io::CodedOutputStream::WriteVarint64ToArray(ZigZagEncode64(value), target)
```

<a id="sym-1894360"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1448 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(uint32_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteLittleEndian32ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1448–1451

```
1450 Возвращает io::CodedOutputStream::WriteLittleEndian32ToArray(value, target)
```

<a id="sym-1894361"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1452 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(uint64_t value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteLittleEndian64ToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1452–1455

```
1454 Возвращает io::CodedOutputStream::WriteLittleEndian64ToArray(value, target)
```

<a id="sym-1894362"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1456 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(int32_t value,uint8_t * target)
```

AST · строки 1456–1460

```
1458 Возвращает io::CodedOutputStream::WriteLittleEndian32ToArray( static_cast<uint32_t>(value), target)
```

<a id="sym-1894363"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1461 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(int64_t value,uint8_t * target)
```

AST · строки 1461–1465

```
1463 Возвращает io::CodedOutputStream::WriteLittleEndian64ToArray( static_cast<uint64_t>(value), target)
```

<a id="sym-1894364"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1466 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(float value,uint8_t * target)
```

AST · строки 1466–1470

```
1468 Возвращает io::CodedOutputStream::WriteLittleEndian32ToArray(EncodeFloat(value), target)
```

<a id="sym-1894365"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1471 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(double value,uint8_t * target)
```

AST · строки 1471–1475

```
1473 Возвращает io::CodedOutputStream::WriteLittleEndian64ToArray(EncodeDouble(value), target)
```

<a id="sym-1894366"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1476 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(bool value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32ToArray с аргументами value ? 1 : 0, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1476–1479

```
1478 Возвращает io::CodedOutputStream::WriteVarint32ToArray(value ? 1 : 0, target)
```

<a id="sym-1894367"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1480 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(int value,uint8_t * target)
```

Возвращает результат io::CodedOutputStream::WriteVarint32SignExtendedToArray с аргументами value, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1480–1483

```
1482 Возвращает io::CodedOutputStream::WriteVarint32SignExtendedToArray(value, target)
```

<a id="sym-1894368"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1486 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

AST · строки 1486–1499

```
1489 Объявляет — const int n = value.size();
1490 Вызывает ABSL_DCHECK_GT(n, 0)
1492 Объявляет — const T* ii = value.data();
1493 Объявляет — int i = 0;
1494 Тело цикла — do
1495   Записывает в target значение Writer(ii[i], target)
1494 Условие продолжения — (++i < n)
1498 Возвращает target
```

<a id="sym-1894369"></a>

## google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1502 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixedNoTagToArray(const RepeatedField<T> & value,uint8_t * (* Writer)(T,uint8_t *),uint8_t * target)
```

AST · строки 1502–1518

```
1505 Ветка препроцессора — #if defined(ABSL_IS_LITTLE_ENDIAN)
1506   Операция — (void)Writer
1508   Объявляет — const int n = value.size();
1509   Вызывает ABSL_DCHECK_GT(n, 0)
1511   Объявляет — const T* ii = value.data();
1512   Объявляет — const int bytes = n * static_cast<int>(sizeof(ii[0]));
1513   Вызывает memcpy(target, ii, static_cast<size_t>(bytes))
1514   Возвращает target + bytes
1515   Ветка препроцессора — #else
1516     Возвращает WritePrimitiveNoTagToArray(value, Writer, target)
```

<a id="sym-1894370"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1520 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteInt32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1520–1523

```
1522 Возвращает WritePrimitiveNoTagToArray(value, WriteInt32NoTagToArray, target)
```

<a id="sym-1894371"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1524 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteInt64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1524–1527

```
1526 Возвращает WritePrimitiveNoTagToArray(value, WriteInt64NoTagToArray, target)
```

<a id="sym-1894372"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1528 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteUInt32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1528–1531

```
1530 Возвращает WritePrimitiveNoTagToArray(value, WriteUInt32NoTagToArray, target)
```

<a id="sym-1894373"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1532 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteUInt64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1532–1535

```
1534 Возвращает WritePrimitiveNoTagToArray(value, WriteUInt64NoTagToArray, target)
```

<a id="sym-1894374"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1536 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteSInt32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1536–1539

```
1538 Возвращает WritePrimitiveNoTagToArray(value, WriteSInt32NoTagToArray, target)
```

<a id="sym-1894375"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1540 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteSInt64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1540–1543

```
1542 Возвращает WritePrimitiveNoTagToArray(value, WriteSInt64NoTagToArray, target)
```

<a id="sym-1894376"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1544 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32NoTagToArray(const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteFixed32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1544–1547

```
1546 Возвращает WriteFixedNoTagToArray(value, WriteFixed32NoTagToArray, target)
```

<a id="sym-1894377"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1548 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64NoTagToArray(const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteFixed64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1548–1551

```
1550 Возвращает WriteFixedNoTagToArray(value, WriteFixed64NoTagToArray, target)
```

<a id="sym-1894378"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1552 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32NoTagToArray(const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteSFixed32NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1552–1555

```
1554 Возвращает WriteFixedNoTagToArray(value, WriteSFixed32NoTagToArray, target)
```

<a id="sym-1894379"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1556 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64NoTagToArray(const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteSFixed64NoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1556–1559

```
1558 Возвращает WriteFixedNoTagToArray(value, WriteSFixed64NoTagToArray, target)
```

<a id="sym-1894380"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1560 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatNoTagToArray(const RepeatedField<float> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteFloatNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1560–1563

```
1562 Возвращает WriteFixedNoTagToArray(value, WriteFloatNoTagToArray, target)
```

<a id="sym-1894381"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1564 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleNoTagToArray(const RepeatedField<double> & value,uint8_t * target)
```

Возвращает результат WriteFixedNoTagToArray с аргументами value, WriteDoubleNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1564–1567

```
1566 Возвращает WriteFixedNoTagToArray(value, WriteDoubleNoTagToArray, target)
```

<a id="sym-1894382"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1568 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolNoTagToArray(const RepeatedField<bool> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteBoolNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1568–1571

```
1570 Возвращает WritePrimitiveNoTagToArray(value, WriteBoolNoTagToArray, target)
```

<a id="sym-1894383"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1572 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumNoTagToArray(const RepeatedField<int> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveNoTagToArray с аргументами value, WriteEnumNoTagToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1572–1575

```
1574 Возвращает WritePrimitiveNoTagToArray(value, WriteEnumNoTagToArray, target)
```

<a id="sym-1894384"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1577 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

AST · строки 1577–1582

```
1580 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1581 Возвращает WriteInt32NoTagToArray(value, target)
```

<a id="sym-1894385"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1583 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

AST · строки 1583–1588

```
1586 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1587 Возвращает WriteInt64NoTagToArray(value, target)
```

<a id="sym-1894386"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1589 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,uint32_t value,uint8_t * target)
```

AST · строки 1589–1594

```
1592 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1593 Возвращает WriteUInt32NoTagToArray(value, target)
```

<a id="sym-1894387"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1595 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,uint64_t value,uint8_t * target)
```

AST · строки 1595–1600

```
1598 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1599 Возвращает WriteUInt64NoTagToArray(value, target)
```

<a id="sym-1894388"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1601 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,int32_t value,uint8_t * target)
```

AST · строки 1601–1606

```
1604 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1605 Возвращает WriteSInt32NoTagToArray(value, target)
```

<a id="sym-1894389"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1607 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,int64_t value,uint8_t * target)
```

AST · строки 1607–1612

```
1610 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1611 Возвращает WriteSInt64NoTagToArray(value, target)
```

<a id="sym-1894390"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1613 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,uint32_t value,uint8_t * target)
```

AST · строки 1613–1618

```
1616 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED32, target)
1617 Возвращает WriteFixed32NoTagToArray(value, target)
```

<a id="sym-1894391"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1619 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,uint64_t value,uint8_t * target)
```

AST · строки 1619–1624

```
1622 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED64, target)
1623 Возвращает WriteFixed64NoTagToArray(value, target)
```

<a id="sym-1894392"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1625 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,int32_t value,uint8_t * target)
```

AST · строки 1625–1630

```
1628 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED32, target)
1629 Возвращает WriteSFixed32NoTagToArray(value, target)
```

<a id="sym-1894393"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1631 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,int64_t value,uint8_t * target)
```

AST · строки 1631–1636

```
1634 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED64, target)
1635 Возвращает WriteSFixed64NoTagToArray(value, target)
```

<a id="sym-1894394"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1637 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,float value,uint8_t * target)
```

AST · строки 1637–1641

```
1639 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED32, target)
1640 Возвращает WriteFloatNoTagToArray(value, target)
```

<a id="sym-1894395"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1642 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,double value,uint8_t * target)
```

AST · строки 1642–1647

```
1645 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_FIXED64, target)
1646 Возвращает WriteDoubleNoTagToArray(value, target)
```

<a id="sym-1894396"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1648 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,bool value,uint8_t * target)
```

AST · строки 1648–1652

```
1650 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1651 Возвращает WriteBoolNoTagToArray(value, target)
```

<a id="sym-1894397"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1653 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,int value,uint8_t * target)
```

AST · строки 1653–1657

```
1655 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_VARINT, target)
1656 Возвращает WriteEnumNoTagToArray(value, target)
```

<a id="sym-1894398"></a>

## google::protobuf::internal::WireFormatLite::WritePrimitiveToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1660 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WritePrimitiveToArray(int field_number,const RepeatedField<T> & value,uint8_t * (* Writer)(int,T,uint8_t *),uint8_t * target)
```

AST · строки 1660–1675

```
1663 Объявляет — const int n = value.size();
1664 Если (n == 0)
1665   Возвращает target
1668 Объявляет — const T* ii = value.data();
1669 Объявляет — int i = 0;
1670 Тело цикла — do
1671   Записывает в target значение Writer(field_number, ii[i], target)
1670 Условие продолжения — (++i < n)
1674 Возвращает target
```

<a id="sym-1894399"></a>

## google::protobuf::internal::WireFormatLite::WriteInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1677 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteInt32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1677–1680

```
1679 Возвращает WritePrimitiveToArray(field_number, value, WriteInt32ToArray, target)
```

<a id="sym-1894400"></a>

## google::protobuf::internal::WireFormatLite::WriteInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1681 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteInt64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1681–1684

```
1683 Возвращает WritePrimitiveToArray(field_number, value, WriteInt64ToArray, target)
```

<a id="sym-1894401"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1685 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteUInt32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1685–1688

```
1687 Возвращает WritePrimitiveToArray(field_number, value, WriteUInt32ToArray, target)
```

<a id="sym-1894402"></a>

## google::protobuf::internal::WireFormatLite::WriteUInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1689 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteUInt64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteUInt64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1689–1692

```
1691 Возвращает WritePrimitiveToArray(field_number, value, WriteUInt64ToArray, target)
```

<a id="sym-1894403"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1693 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSInt32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1693–1696

```
1695 Возвращает WritePrimitiveToArray(field_number, value, WriteSInt32ToArray, target)
```

<a id="sym-1894404"></a>

## google::protobuf::internal::WireFormatLite::WriteSInt64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1697 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSInt64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSInt64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1697–1700

```
1699 Возвращает WritePrimitiveToArray(field_number, value, WriteSInt64ToArray, target)
```

<a id="sym-1894405"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1701 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed32ToArray(int field_number,const RepeatedField<uint32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteFixed32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1701–1705

```
1703 Возвращает WritePrimitiveToArray(field_number, value, WriteFixed32ToArray, target)
```

<a id="sym-1894406"></a>

## google::protobuf::internal::WireFormatLite::WriteFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1706 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFixed64ToArray(int field_number,const RepeatedField<uint64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteFixed64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1706–1710

```
1708 Возвращает WritePrimitiveToArray(field_number, value, WriteFixed64ToArray, target)
```

<a id="sym-1894407"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1711 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed32ToArray(int field_number,const RepeatedField<int32_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSFixed32ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1711–1715

```
1713 Возвращает WritePrimitiveToArray(field_number, value, WriteSFixed32ToArray, target)
```

<a id="sym-1894408"></a>

## google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1716 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteSFixed64ToArray(int field_number,const RepeatedField<int64_t> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteSFixed64ToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1716–1720

```
1718 Возвращает WritePrimitiveToArray(field_number, value, WriteSFixed64ToArray, target)
```

<a id="sym-1894409"></a>

## google::protobuf::internal::WireFormatLite::WriteFloatToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1721 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteFloatToArray(int field_number,const RepeatedField<float> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteFloatToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1724

```
1723 Возвращает WritePrimitiveToArray(field_number, value, WriteFloatToArray, target)
```

<a id="sym-1894410"></a>

## google::protobuf::internal::WireFormatLite::WriteDoubleToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1725 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteDoubleToArray(int field_number,const RepeatedField<double> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteDoubleToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1725–1728

```
1727 Возвращает WritePrimitiveToArray(field_number, value, WriteDoubleToArray, target)
```

<a id="sym-1894411"></a>

## google::protobuf::internal::WireFormatLite::WriteBoolToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1729 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBoolToArray(int field_number,const RepeatedField<bool> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteBoolToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1729–1732

```
1731 Возвращает WritePrimitiveToArray(field_number, value, WriteBoolToArray, target)
```

<a id="sym-1894412"></a>

## google::protobuf::internal::WireFormatLite::WriteEnumToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1733 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteEnumToArray(int field_number,const RepeatedField<int> & value,uint8_t * target)
```

Возвращает результат WritePrimitiveToArray с аргументами field_number, value, WriteEnumToArray, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1733–1736

```
1735 Возвращает WritePrimitiveToArray(field_number, value, WriteEnumToArray, target)
```

<a id="sym-1894413"></a>

## google::protobuf::internal::WireFormatLite::WriteStringToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1737 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteStringToArray(int field_number,const std::string & value,uint8_t * target)
```

AST · строки 1737–1746

```
1744 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_LENGTH_DELIMITED, target)
1745 Возвращает io::CodedOutputStream::WriteStringWithSizeToArray(value, target)
```

<a id="sym-1894414"></a>

## google::protobuf::internal::WireFormatLite::WriteBytesToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1747 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::WriteBytesToArray(int field_number,const std::string & value,uint8_t * target)
```

AST · строки 1747–1752

```
1750 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_LENGTH_DELIMITED, target)
1751 Возвращает io::CodedOutputStream::WriteStringWithSizeToArray(value, target)
```

<a id="sym-1894415"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1758 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteGroupNoVirtualToArray(int field_number,const MessageType_WorkAroundCppLookupDefect & value,uint8_t * target)
```

AST · строки 1758–1765

```
1761 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_START_GROUP, target)
1762 Записывает в target значение value.MessageType_WorkAroundCppLookupDefect:: SerializeWithCachedSizesToArray(target)
1764 Возвращает WriteTagToArray(field_number, WIRETYPE_END_GROUP, target)
```

<a id="sym-1894416"></a>

## google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1767 · function

```
uint8_t * google::protobuf::internal::WireFormatLite::InternalWriteMessageNoVirtualToArray(int field_number,const MessageType_WorkAroundCppLookupDefect & value,uint8_t * target)
```

AST · строки 1767–1778

```
1770 Записывает в target значение WriteTagToArray(field_number, WIRETYPE_LENGTH_DELIMITED, target)
1771 Записывает в target значение io::CodedOutputStream::WriteVarint32ToArray( static_cast<uint32_t>( value.MessageType_WorkAroundCppLookupDefect::GetCachedSize()), target)
1775 Возвращает value .MessageType_WorkAroundCppLookupDefect::SerializeWithCachedSizesToArray( target)
```

<a id="sym-1894417"></a>

## google::protobuf::internal::WireFormatLite::Int32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1782 · function

```
size_t google::protobuf::internal::WireFormatLite::Int32Size(int32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtended с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1782–1784

```
1783 Возвращает io::CodedOutputStream::VarintSize32SignExtended(value)
```

<a id="sym-1894418"></a>

## google::protobuf::internal::WireFormatLite::Int64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1785 · function

```
size_t google::protobuf::internal::WireFormatLite::Int64Size(int64_t value)
```

AST · строки 1785–1787

```
1786 Возвращает io::CodedOutputStream::VarintSize64(static_cast<uint64_t>(value))
```

<a id="sym-1894419"></a>

## google::protobuf::internal::WireFormatLite::UInt32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1788 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt32Size(uint32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1788–1790

```
1789 Возвращает io::CodedOutputStream::VarintSize32(value)
```

<a id="sym-1894420"></a>

## google::protobuf::internal::WireFormatLite::UInt64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1791 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt64Size(uint64_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize64 с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1791–1793

```
1792 Возвращает io::CodedOutputStream::VarintSize64(value)
```

<a id="sym-1894421"></a>

## google::protobuf::internal::WireFormatLite::SInt32Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1794 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt32Size(int32_t value)
```

AST · строки 1794–1796

```
1795 Возвращает io::CodedOutputStream::VarintSize32(ZigZagEncode32(value))
```

<a id="sym-1894422"></a>

## google::protobuf::internal::WireFormatLite::SInt64Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1797 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt64Size(int64_t value)
```

AST · строки 1797–1799

```
1798 Возвращает io::CodedOutputStream::VarintSize64(ZigZagEncode64(value))
```

<a id="sym-1894423"></a>

## google::protobuf::internal::WireFormatLite::EnumSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1800 · function

```
size_t google::protobuf::internal::WireFormatLite::EnumSize(int value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtended с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1800–1802

```
1801 Возвращает io::CodedOutputStream::VarintSize32SignExtended(value)
```

<a id="sym-1894424"></a>

## google::protobuf::internal::WireFormatLite::Int32SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1803 · function

```
size_t google::protobuf::internal::WireFormatLite::Int32SizePlusOne(int32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtendedPlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1803–1805

```
1804 Возвращает io::CodedOutputStream::VarintSize32SignExtendedPlusOne(value)
```

<a id="sym-1894425"></a>

## google::protobuf::internal::WireFormatLite::Int64SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1806 · function

```
size_t google::protobuf::internal::WireFormatLite::Int64SizePlusOne(int64_t value)
```

AST · строки 1806–1809

```
1807 Возвращает io::CodedOutputStream::VarintSize64PlusOne( static_cast<uint64_t>(value))
```

<a id="sym-1894426"></a>

## google::protobuf::internal::WireFormatLite::UInt32SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1810 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt32SizePlusOne(uint32_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize32PlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1810–1812

```
1811 Возвращает io::CodedOutputStream::VarintSize32PlusOne(value)
```

<a id="sym-1894427"></a>

## google::protobuf::internal::WireFormatLite::UInt64SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1813 · function

```
size_t google::protobuf::internal::WireFormatLite::UInt64SizePlusOne(uint64_t value)
```

Возвращает результат io::CodedOutputStream::VarintSize64PlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1813–1815

```
1814 Возвращает io::CodedOutputStream::VarintSize64PlusOne(value)
```

<a id="sym-1894428"></a>

## google::protobuf::internal::WireFormatLite::SInt32SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1816 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt32SizePlusOne(int32_t value)
```

AST · строки 1816–1818

```
1817 Возвращает io::CodedOutputStream::VarintSize32PlusOne(ZigZagEncode32(value))
```

<a id="sym-1894429"></a>

## google::protobuf::internal::WireFormatLite::SInt64SizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1819 · function

```
size_t google::protobuf::internal::WireFormatLite::SInt64SizePlusOne(int64_t value)
```

AST · строки 1819–1821

```
1820 Возвращает io::CodedOutputStream::VarintSize64PlusOne(ZigZagEncode64(value))
```

<a id="sym-1894430"></a>

## google::protobuf::internal::WireFormatLite::EnumSizePlusOne

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1822 · function

```
size_t google::protobuf::internal::WireFormatLite::EnumSizePlusOne(int value)
```

Возвращает результат io::CodedOutputStream::VarintSize32SignExtendedPlusOne с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1822–1824

```
1823 Возвращает io::CodedOutputStream::VarintSize32SignExtendedPlusOne(value)
```

<a id="sym-1894431"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1826 · function

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const std::string & value)
```

AST · строки 1826–1828

```
1827 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-1894432"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1829 · function

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const std::string & value)
```

AST · строки 1829–1831

```
1830 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-1894433"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1833 · function

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const absl::Cord & value)
```

AST · строки 1833–1835

```
1834 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-1894434"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1837 · function

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const absl::Cord & value)
```

AST · строки 1837–1839

```
1838 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-1894435"></a>

## google::protobuf::internal::WireFormatLite::StringSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1841 · function

```
size_t google::protobuf::internal::WireFormatLite::StringSize(const absl::string_view value)
```

AST · строки 1841–1846

```
1845 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-1894436"></a>

## google::protobuf::internal::WireFormatLite::BytesSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1847 · function

```
size_t google::protobuf::internal::WireFormatLite::BytesSize(const absl::string_view value)
```

AST · строки 1847–1849

```
1848 Возвращает LengthDelimitedSize(value.size())
```

<a id="sym-1894437"></a>

## google::protobuf::internal::WireFormatLite::GroupSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1852 · function

```
size_t google::protobuf::internal::WireFormatLite::GroupSize(const MessageType & value)
```

Возвращает результат value.ByteSizeLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1852–1854

```
1853 Возвращает value.ByteSizeLong()
```

<a id="sym-1894438"></a>

## google::protobuf::internal::WireFormatLite::MessageSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1856 · function

```
size_t google::protobuf::internal::WireFormatLite::MessageSize(const MessageType & value)
```

AST · строки 1856–1858

```
1857 Возвращает LengthDelimitedSize(value.ByteSizeLong())
```

<a id="sym-1894439"></a>

## google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1863 · function

```
size_t google::protobuf::internal::WireFormatLite::GroupSizeNoVirtual(const MessageType_WorkAroundCppLookupDefect & value)
```

Возвращает результат value.MessageType_WorkAroundCppLookupDefect::ByteSizeLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1863–1866

```
1865 Возвращает value.MessageType_WorkAroundCppLookupDefect::ByteSizeLong()
```

<a id="sym-1894440"></a>

## google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1868 · function

```
size_t google::protobuf::internal::WireFormatLite::MessageSizeNoVirtual(const MessageType_WorkAroundCppLookupDefect & value)
```

AST · строки 1868–1872

```
1870 Возвращает LengthDelimitedSize( value.MessageType_WorkAroundCppLookupDefect::ByteSizeLong())
```

<a id="sym-1894441"></a>

## google::protobuf::internal::WireFormatLite::LengthDelimitedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1874 · function

```
size_t google::protobuf::internal::WireFormatLite::LengthDelimitedSize(size_t length)
```

AST · строки 1874–1881

```
1879 Возвращает length + io::CodedOutputStream::VarintSize32(static_cast<uint32_t>(length))
```

<a id="sym-1894442"></a>

## google::protobuf::internal::ParseMessageSetItemImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wire_format_lite.h, строка 1884 · function

```
bool google::protobuf::internal::ParseMessageSetItemImpl(io::CodedInputStream * input,MS ms)
```

AST · строки 1884–1962

```
1889 Объявляет — uint32_t last_type_id = 0;
1893 Объявляет — std::string message_data;
1895 Операция — enum class State { kNoTag, kHasType, kHasPayload, kDone }
1896 Объявляет — State state = State::kNoTag;
1898 Цикл с условием — while (true)
1899   Объявляет — const uint32_t tag = input->ReadTagNoLastTag();
1900   Если (tag == 0)
1900     Возвращает false
1902   Выбор ветви — switch (tag)
1903     Ветка WireFormatLite::kMessageSetTypeIdTag
1904       Объявляет — uint32_t type_id;
1906       Если (!input->ReadVarint32(&type_id) || type_id == 0)
1906         Возвращает false
1907       Если (state == State::kNoTag)
1908         Записывает в last_type_id значение type_id
1909         Записывает в state значение State::kHasType
1910       Иначе
1910         Если (state == State::kHasPayload)
1913           Объявляет — io::CodedInputStream sub_input( reinterpret_cast<const uint8_t*>(message_data.data()), static_cast<int>(message_data.size()));
1916           Вызывает sub_input.SetRecursionLimit(input->RecursionBudget())
1917           Если (!ms.ParseField(type_id, &sub_input))
1918             Возвращает false
1920           Вызывает message_data.clear()
1921           Записывает в state значение State::kDone
1924       Выходит из ближайшего цикла или switch — break;
1927     Ветка WireFormatLite::kMessageSetMessageTag
1928       Если (state == State::kHasType)
1930         Если (!ms.ParseField(last_type_id, input))
1931           Возвращает false
1933         Записывает в state значение State::kDone
1934       Иначе
1934         Если (state == State::kNoTag)
1936           Объявляет — uint32_t length;
1937           Если (!input->ReadVarint32(&length))
1937             Возвращает false
1938           Если (static_cast<int32_t>(length) < 0)
1938             Возвращает false
1939           Объявляет — uint32_t size = static_cast<uint32_t>( length + io::CodedOutputStream::VarintSize32(length));
1941           Вызывает message_data.resize(size)
1942           Объявляет — auto ptr = reinterpret_cast<uint8_t*>(&message_data[0]);
1943           Записывает в ptr значение io::CodedOutputStream::WriteVarint32ToArray(length, ptr)
1944           Если (!input->ReadRaw(ptr, length))
1944             Возвращает false
1945           Записывает в state значение State::kHasPayload
1946         Иначе
1947           Если (!ms.SkipField(tag, input))
1947             Возвращает false
1950       Выходит из ближайшего цикла или switch — break;
1953     Ветка WireFormatLite::kMessageSetItemEndTag
1954       Возвращает true
1957     Ветка default
1958       Если (!ms.SkipField(tag, input))
1958         Возвращает false
```

<a id="sym-1894443"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 43 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1894444"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 107 · function

```
google::protobuf::UInt64Value::UInt64Value()
```

AST · строки 107–107

```
107 Инициализирует — : UInt64Value(nullptr)
107 Пустое тело функции.
```

<a id="sym-1894445"></a>

## google::protobuf::UInt64Value::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 111 · function

```
void google::protobuf::UInt64Value::operator delete(UInt64Value * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 111–114

```
112 Вызывает SharedDtor(*msg)
113 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(UInt64Value))
```

<a id="sym-1894446"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 118 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::UInt64Value::UInt64Value(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894447"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 120 · function

```
google::protobuf::UInt64Value::UInt64Value(const UInt64Value & from)
```

AST · строки 120–120

```
120 Инициализирует — : UInt64Value(nullptr, from)
120 Пустое тело функции.
```

<a id="sym-1894448"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 121 · function

```
google::protobuf::UInt64Value::UInt64Value(UInt64Value && from)
```

AST · строки 121–122

```
122 Инициализирует — : UInt64Value(nullptr, std::move(from))
122 Пустое тело функции.
```

<a id="sym-1894449"></a>

## google::protobuf::UInt64Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 123 · function

```
UInt64Value & google::protobuf::UInt64Value::operator =(const UInt64Value & from)
```

Границы Ctags · строки 123–126

```
124 Вызывает CopyFrom(from)
125 Возвращает *this
```

<a id="sym-1894450"></a>

## google::protobuf::UInt64Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 127 · function

```
UInt64Value & google::protobuf::UInt64Value::operator =(UInt64Value && from)
```

Границы Ctags · строки 127–135

```
128 Если (this == &from)
128   Возвращает *this
129 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
130   Вызывает InternalSwap(&from)
131 Иначе
132   Вызывает CopyFrom(from)
134 Возвращает *this
```

<a id="sym-1894451"></a>

## google::protobuf::UInt64Value::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 137 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::UInt64Value::unknown_fields() const
```

Границы Ctags · строки 137–140

```
139 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894452"></a>

## google::protobuf::UInt64Value::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 141 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::UInt64Value::mutable_unknown_fields()
```

AST · строки 141–144

```
143 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894453"></a>

## google::protobuf::UInt64Value::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 146 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::UInt64Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает GetDescriptor()
```

<a id="sym-1894454"></a>

## google::protobuf::UInt64Value::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 149 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::UInt64Value::GetDescriptor()
```

AST · строки 149–151

```
150 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894455"></a>

## google::protobuf::UInt64Value::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 152 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::UInt64Value::GetReflection()
```

AST · строки 152–154

```
153 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894456"></a>

## google::protobuf::UInt64Value::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 155 · function

```
const UInt64Value & google::protobuf::UInt64Value::default_instance()
```

Границы Ctags · строки 155–158

```
156 Возвращает *reinterpret_cast<const UInt64Value*>( &_UInt64Value_default_instance_)
```

<a id="sym-1894457"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 160 · function

```
void google::protobuf::swap(UInt64Value & a,UInt64Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает a.Swap(&b)
```

<a id="sym-1894458"></a>

## google::protobuf::UInt64Value::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 161 · function

```
void google::protobuf::UInt64Value::Swap(UInt64Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 161–168

```
162 Если (other == this)
162   Завершает вызов без значения
163 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
164   Вызывает InternalSwap(other)
165 Иначе
166   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894459"></a>

## google::protobuf::UInt64Value::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 169 · function

```
void google::protobuf::UInt64Value::UnsafeArenaSwap(UInt64Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 169–173

```
170 Если (other == this)
170   Завершает вызов без значения
171 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
172 Вызывает InternalSwap(other)
```

<a id="sym-1894460"></a>

## google::protobuf::UInt64Value::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 177 · function

```
UInt64Value * PROTOBUF_NONNULL google::protobuf::UInt64Value::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 177–179

```
178 Возвращает ::google::protobuf::Message::DefaultConstruct<UInt64Value>(arena)
```

<a id="sym-1894461"></a>

## google::protobuf::UInt64Value::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 181 · prototype

```
void google::protobuf::UInt64Value::CopyFrom(const UInt64Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 124](symbols-1895.md#sym-1894449) · [строка 132](symbols-1895.md#sym-1894450)

<a id="sym-1894462"></a>

## google::protobuf::UInt64Value::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 183 · function

```
void google::protobuf::UInt64Value::MergeFrom(const UInt64Value & from)
```

Передаёт управление UInt64Value::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает UInt64Value::MergeImpl(*this, from)
```

<a id="sym-1894463"></a>

## google::protobuf::UInt64Value::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 186 · prototype

```
void google::protobuf::UInt64Value::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894464"></a>

## google::protobuf::UInt64Value::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 190 · function

```
bool google::protobuf::UInt64Value::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–192

```
191 Возвращает true
```

<a id="sym-1894465"></a>

## google::protobuf::UInt64Value::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 193 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::UInt64Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894466"></a>

## google::protobuf::UInt64Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 196 · prototype

```
::size_t google::protobuf::UInt64Value::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894467"></a>

## google::protobuf::UInt64Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 197 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UInt64Value::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894468"></a>

## google::protobuf::UInt64Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 202 · function

```
::size_t google::protobuf::UInt64Value::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894469"></a>

## google::protobuf::UInt64Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 203 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UInt64Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–207

```
206 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894470"></a>

## google::protobuf::UInt64Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 209 · prototype

```
::size_t google::protobuf::UInt64Value::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894468)

<a id="sym-1894471"></a>

## google::protobuf::UInt64Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 210 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UInt64Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894469)

<a id="sym-1894472"></a>

## google::protobuf::UInt64Value::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 214 · function

```
int google::protobuf::UInt64Value::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894473"></a>

## google::protobuf::UInt64Value::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 217 · prototype

```
void google::protobuf::UInt64Value::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894474"></a>

## google::protobuf::UInt64Value::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 218 · prototype

```
void google::protobuf::UInt64Value::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 112](symbols-1895.md#sym-1894445)

<a id="sym-1894475"></a>

## google::protobuf::UInt64Value::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 219 · prototype

```
void google::protobuf::UInt64Value::InternalSwap(UInt64Value * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 130](symbols-1895.md#sym-1894450) · [строка 164](symbols-1895.md#sym-1894458) · [строка 172](symbols-1895.md#sym-1894459)

<a id="sym-1894476"></a>

## google::protobuf::UInt64Value::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 223 · function

```
::absl::string_view google::protobuf::UInt64Value::FullMessageName()
```

AST · строки 223–223

```
223 Возвращает "google.protobuf.UInt64Value"
```

<a id="sym-1894477"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 226 · prototype

```
google::protobuf::UInt64Value::UInt64Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894478"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 227 · prototype

```
google::protobuf::UInt64Value::UInt64Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const UInt64Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894479"></a>

## google::protobuf::UInt64Value::UInt64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 228 · function

```
google::protobuf::UInt64Value::UInt64Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,UInt64Value && from)
```

Границы Ctags · строки 228–232

```
231 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894480"></a>

## google::protobuf::UInt64Value::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 233 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::UInt64Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894481"></a>

## google::protobuf::UInt64Value::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 234 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::UInt64Value::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894482"></a>

## google::protobuf::UInt64Value::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 237 · prototype

```
auto google::protobuf::UInt64Value::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894483"></a>

## google::protobuf::UInt64Value::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 240 · prototype

```
auto google::protobuf::UInt64Value::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894484"></a>

## google::protobuf::UInt64Value::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 242 · prototype

```
::google::protobuf::Metadata google::protobuf::UInt64Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894485"></a>

## google::protobuf::UInt64Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 250 · prototype

```
void google::protobuf::UInt64Value::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894908)

Комментарий исходника

```
uint64 value = 1;
```

<a id="sym-1894486"></a>

## google::protobuf::UInt64Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 251 · prototype

```
::uint64_t google::protobuf::UInt64Value::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894909)

<a id="sym-1894487"></a>

## google::protobuf::UInt64Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 252 · prototype

```
void google::protobuf::UInt64Value::set_value(::uint64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894910)

<a id="sym-1894488"></a>

## google::protobuf::UInt64Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 255 · prototype

```
::uint64_t google::protobuf::UInt64Value::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894911)

<a id="sym-1894489"></a>

## google::protobuf::UInt64Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 256 · prototype

```
void google::protobuf::UInt64Value::_internal_set_value(::uint64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894912)

<a id="sym-1894490"></a>

## google::protobuf::UInt64Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 275 · prototype

```
google::protobuf::UInt64Value::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894491"></a>

## google::protobuf::UInt64Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 276 · prototype

```
google::protobuf::UInt64Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894492"></a>

## google::protobuf::UInt64Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 279 · prototype

```
google::protobuf::UInt64Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const UInt64Value & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894493"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 298 · function

```
google::protobuf::UInt32Value::UInt32Value()
```

AST · строки 298–298

```
298 Инициализирует — : UInt32Value(nullptr)
298 Пустое тело функции.
```

<a id="sym-1894494"></a>

## google::protobuf::UInt32Value::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 302 · function

```
void google::protobuf::UInt32Value::operator delete(UInt32Value * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 302–305

```
303 Вызывает SharedDtor(*msg)
304 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(UInt32Value))
```

<a id="sym-1894495"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 309 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::UInt32Value::UInt32Value(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894496"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 311 · function

```
google::protobuf::UInt32Value::UInt32Value(const UInt32Value & from)
```

AST · строки 311–311

```
311 Инициализирует — : UInt32Value(nullptr, from)
311 Пустое тело функции.
```

<a id="sym-1894497"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 312 · function

```
google::protobuf::UInt32Value::UInt32Value(UInt32Value && from)
```

AST · строки 312–313

```
313 Инициализирует — : UInt32Value(nullptr, std::move(from))
313 Пустое тело функции.
```

<a id="sym-1894498"></a>

## google::protobuf::UInt32Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 314 · function

```
UInt32Value & google::protobuf::UInt32Value::operator =(const UInt32Value & from)
```

Границы Ctags · строки 314–317

```
315 Вызывает CopyFrom(from)
316 Возвращает *this
```

<a id="sym-1894499"></a>

## google::protobuf::UInt32Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 318 · function

```
UInt32Value & google::protobuf::UInt32Value::operator =(UInt32Value && from)
```

Границы Ctags · строки 318–326

```
319 Если (this == &from)
319   Возвращает *this
320 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
321   Вызывает InternalSwap(&from)
322 Иначе
323   Вызывает CopyFrom(from)
325 Возвращает *this
```

<a id="sym-1894500"></a>

## google::protobuf::UInt32Value::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 328 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::UInt32Value::unknown_fields() const
```

Границы Ctags · строки 328–331

```
330 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894501"></a>

## google::protobuf::UInt32Value::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 332 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::UInt32Value::mutable_unknown_fields()
```

AST · строки 332–335

```
334 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894502"></a>

## google::protobuf::UInt32Value::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 337 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::UInt32Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает GetDescriptor()
```

<a id="sym-1894503"></a>

## google::protobuf::UInt32Value::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 340 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::UInt32Value::GetDescriptor()
```

AST · строки 340–342

```
341 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894504"></a>

## google::protobuf::UInt32Value::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 343 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::UInt32Value::GetReflection()
```

AST · строки 343–345

```
344 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894505"></a>

## google::protobuf::UInt32Value::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 346 · function

```
const UInt32Value & google::protobuf::UInt32Value::default_instance()
```

Границы Ctags · строки 346–349

```
347 Возвращает *reinterpret_cast<const UInt32Value*>( &_UInt32Value_default_instance_)
```

<a id="sym-1894506"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 351 · function

```
void google::protobuf::swap(UInt32Value & a,UInt32Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 351–351

```
351 Вызывает a.Swap(&b)
```

<a id="sym-1894507"></a>

## google::protobuf::UInt32Value::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 352 · function

```
void google::protobuf::UInt32Value::Swap(UInt32Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 352–359

```
353 Если (other == this)
353   Завершает вызов без значения
354 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
355   Вызывает InternalSwap(other)
356 Иначе
357   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894508"></a>

## google::protobuf::UInt32Value::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 360 · function

```
void google::protobuf::UInt32Value::UnsafeArenaSwap(UInt32Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 360–364

```
361 Если (other == this)
361   Завершает вызов без значения
362 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
363 Вызывает InternalSwap(other)
```

<a id="sym-1894509"></a>

## google::protobuf::UInt32Value::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 368 · function

```
UInt32Value * PROTOBUF_NONNULL google::protobuf::UInt32Value::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 368–370

```
369 Возвращает ::google::protobuf::Message::DefaultConstruct<UInt32Value>(arena)
```

<a id="sym-1894510"></a>

## google::protobuf::UInt32Value::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 372 · prototype

```
void google::protobuf::UInt32Value::CopyFrom(const UInt32Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 315](symbols-1895.md#sym-1894498) · [строка 323](symbols-1895.md#sym-1894499)

<a id="sym-1894511"></a>

## google::protobuf::UInt32Value::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 374 · function

```
void google::protobuf::UInt32Value::MergeFrom(const UInt32Value & from)
```

Передаёт управление UInt32Value::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 374–374

```
374 Вызывает UInt32Value::MergeImpl(*this, from)
```

<a id="sym-1894512"></a>

## google::protobuf::UInt32Value::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 377 · prototype

```
void google::protobuf::UInt32Value::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894513"></a>

## google::protobuf::UInt32Value::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 381 · function

```
bool google::protobuf::UInt32Value::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 381–383

```
382 Возвращает true
```

<a id="sym-1894514"></a>

## google::protobuf::UInt32Value::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 384 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::UInt32Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894515"></a>

## google::protobuf::UInt32Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 387 · prototype

```
::size_t google::protobuf::UInt32Value::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894516"></a>

## google::protobuf::UInt32Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 388 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UInt32Value::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894517"></a>

## google::protobuf::UInt32Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 393 · function

```
::size_t google::protobuf::UInt32Value::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894518"></a>

## google::protobuf::UInt32Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 394 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UInt32Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–398

```
397 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894519"></a>

## google::protobuf::UInt32Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 400 · prototype

```
::size_t google::protobuf::UInt32Value::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894517)

<a id="sym-1894520"></a>

## google::protobuf::UInt32Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 401 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::UInt32Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894518)

<a id="sym-1894521"></a>

## google::protobuf::UInt32Value::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 405 · function

```
int google::protobuf::UInt32Value::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894522"></a>

## google::protobuf::UInt32Value::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 408 · prototype

```
void google::protobuf::UInt32Value::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894523"></a>

## google::protobuf::UInt32Value::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 409 · prototype

```
void google::protobuf::UInt32Value::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-1895.md#sym-1894494)

<a id="sym-1894524"></a>

## google::protobuf::UInt32Value::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 410 · prototype

```
void google::protobuf::UInt32Value::InternalSwap(UInt32Value * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 321](symbols-1895.md#sym-1894499) · [строка 355](symbols-1895.md#sym-1894507) · [строка 363](symbols-1895.md#sym-1894508)

<a id="sym-1894525"></a>

## google::protobuf::UInt32Value::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 414 · function

```
::absl::string_view google::protobuf::UInt32Value::FullMessageName()
```

AST · строки 414–414

```
414 Возвращает "google.protobuf.UInt32Value"
```

<a id="sym-1894526"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 417 · prototype

```
google::protobuf::UInt32Value::UInt32Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894527"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 418 · prototype

```
google::protobuf::UInt32Value::UInt32Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const UInt32Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894528"></a>

## google::protobuf::UInt32Value::UInt32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 419 · function

```
google::protobuf::UInt32Value::UInt32Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,UInt32Value && from)
```

Границы Ctags · строки 419–423

```
422 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894529"></a>

## google::protobuf::UInt32Value::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 424 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::UInt32Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894530"></a>

## google::protobuf::UInt32Value::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 425 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::UInt32Value::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894531"></a>

## google::protobuf::UInt32Value::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 428 · prototype

```
auto google::protobuf::UInt32Value::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894532"></a>

## google::protobuf::UInt32Value::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 431 · prototype

```
auto google::protobuf::UInt32Value::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894533"></a>

## google::protobuf::UInt32Value::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 433 · prototype

```
::google::protobuf::Metadata google::protobuf::UInt32Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894534"></a>

## google::protobuf::UInt32Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 441 · prototype

```
void google::protobuf::UInt32Value::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894918)

Комментарий исходника

```
uint32 value = 1;
```

<a id="sym-1894535"></a>

## google::protobuf::UInt32Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 442 · prototype

```
::uint32_t google::protobuf::UInt32Value::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894919)

<a id="sym-1894536"></a>

## google::protobuf::UInt32Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 443 · prototype

```
void google::protobuf::UInt32Value::set_value(::uint32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894920)

<a id="sym-1894537"></a>

## google::protobuf::UInt32Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 446 · prototype

```
::uint32_t google::protobuf::UInt32Value::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894921)

<a id="sym-1894538"></a>

## google::protobuf::UInt32Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 447 · prototype

```
void google::protobuf::UInt32Value::_internal_set_value(::uint32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894922)

<a id="sym-1894539"></a>

## google::protobuf::UInt32Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 466 · prototype

```
google::protobuf::UInt32Value::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894540"></a>

## google::protobuf::UInt32Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 467 · prototype

```
google::protobuf::UInt32Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894541"></a>

## google::protobuf::UInt32Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 470 · prototype

```
google::protobuf::UInt32Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const UInt32Value & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894542"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 489 · function

```
google::protobuf::StringValue::StringValue()
```

AST · строки 489–489

```
489 Инициализирует — : StringValue(nullptr)
489 Пустое тело функции.
```

<a id="sym-1894543"></a>

## google::protobuf::StringValue::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 493 · function

```
void google::protobuf::StringValue::operator delete(StringValue * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 493–496

```
494 Вызывает SharedDtor(*msg)
495 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(StringValue))
```

<a id="sym-1894544"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 500 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::StringValue::StringValue(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894545"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 502 · function

```
google::protobuf::StringValue::StringValue(const StringValue & from)
```

AST · строки 502–502

```
502 Инициализирует — : StringValue(nullptr, from)
502 Пустое тело функции.
```

<a id="sym-1894546"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 503 · function

```
google::protobuf::StringValue::StringValue(StringValue && from)
```

AST · строки 503–504

```
504 Инициализирует — : StringValue(nullptr, std::move(from))
504 Пустое тело функции.
```

<a id="sym-1894547"></a>

## google::protobuf::StringValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 505 · function

```
StringValue & google::protobuf::StringValue::operator =(const StringValue & from)
```

Границы Ctags · строки 505–508

```
506 Вызывает CopyFrom(from)
507 Возвращает *this
```

<a id="sym-1894548"></a>

## google::protobuf::StringValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 509 · function

```
StringValue & google::protobuf::StringValue::operator =(StringValue && from)
```

Границы Ctags · строки 509–517

```
510 Если (this == &from)
510   Возвращает *this
511 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
512   Вызывает InternalSwap(&from)
513 Иначе
514   Вызывает CopyFrom(from)
516 Возвращает *this
```

<a id="sym-1894549"></a>

## google::protobuf::StringValue::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 519 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::StringValue::unknown_fields() const
```

Границы Ctags · строки 519–522

```
521 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894550"></a>

## google::protobuf::StringValue::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 523 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::StringValue::mutable_unknown_fields()
```

AST · строки 523–526

```
525 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894551"></a>

## google::protobuf::StringValue::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 528 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::StringValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–530

```
529 Возвращает GetDescriptor()
```

<a id="sym-1894552"></a>

## google::protobuf::StringValue::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 531 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::StringValue::GetDescriptor()
```

AST · строки 531–533

```
532 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894553"></a>

## google::protobuf::StringValue::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 534 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::StringValue::GetReflection()
```

AST · строки 534–536

```
535 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894554"></a>

## google::protobuf::StringValue::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 537 · function

```
const StringValue & google::protobuf::StringValue::default_instance()
```

Границы Ctags · строки 537–540

```
538 Возвращает *reinterpret_cast<const StringValue*>( &_StringValue_default_instance_)
```

<a id="sym-1894555"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 542 · function

```
void google::protobuf::swap(StringValue & a,StringValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 542–542

```
542 Вызывает a.Swap(&b)
```

<a id="sym-1894556"></a>

## google::protobuf::StringValue::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 543 · function

```
void google::protobuf::StringValue::Swap(StringValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 543–550

```
544 Если (other == this)
544   Завершает вызов без значения
545 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
546   Вызывает InternalSwap(other)
547 Иначе
548   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894557"></a>

## google::protobuf::StringValue::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 551 · function

```
void google::protobuf::StringValue::UnsafeArenaSwap(StringValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 551–555

```
552 Если (other == this)
552   Завершает вызов без значения
553 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
554 Вызывает InternalSwap(other)
```

<a id="sym-1894558"></a>

## google::protobuf::StringValue::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 559 · function

```
StringValue * PROTOBUF_NONNULL google::protobuf::StringValue::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 559–561

```
560 Возвращает ::google::protobuf::Message::DefaultConstruct<StringValue>(arena)
```

<a id="sym-1894559"></a>

## google::protobuf::StringValue::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 563 · prototype

```
void google::protobuf::StringValue::CopyFrom(const StringValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 506](symbols-1895.md#sym-1894547) · [строка 514](symbols-1895.md#sym-1894548)

<a id="sym-1894560"></a>

## google::protobuf::StringValue::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 565 · function

```
void google::protobuf::StringValue::MergeFrom(const StringValue & from)
```

Передаёт управление StringValue::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 565–565

```
565 Вызывает StringValue::MergeImpl(*this, from)
```

<a id="sym-1894561"></a>

## google::protobuf::StringValue::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 568 · prototype

```
void google::protobuf::StringValue::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894562"></a>

## google::protobuf::StringValue::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 572 · function

```
bool google::protobuf::StringValue::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 572–574

```
573 Возвращает true
```

<a id="sym-1894563"></a>

## google::protobuf::StringValue::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 575 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::StringValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894564"></a>

## google::protobuf::StringValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 578 · prototype

```
::size_t google::protobuf::StringValue::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894565"></a>

## google::protobuf::StringValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 579 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::StringValue::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894566"></a>

## google::protobuf::StringValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 584 · function

```
::size_t google::protobuf::StringValue::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–584

```
584 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894567"></a>

## google::protobuf::StringValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 585 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::StringValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–589

```
588 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894568"></a>

## google::protobuf::StringValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 591 · prototype

```
::size_t google::protobuf::StringValue::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894566)

<a id="sym-1894569"></a>

## google::protobuf::StringValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 592 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::StringValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894567)

<a id="sym-1894570"></a>

## google::protobuf::StringValue::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 596 · function

```
int google::protobuf::StringValue::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–596

```
596 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894571"></a>

## google::protobuf::StringValue::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 599 · prototype

```
void google::protobuf::StringValue::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894572"></a>

## google::protobuf::StringValue::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 600 · prototype

```
void google::protobuf::StringValue::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 494](symbols-1895.md#sym-1894543)

<a id="sym-1894573"></a>

## google::protobuf::StringValue::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 601 · prototype

```
void google::protobuf::StringValue::InternalSwap(StringValue * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 512](symbols-1895.md#sym-1894548) · [строка 546](symbols-1895.md#sym-1894556) · [строка 554](symbols-1895.md#sym-1894557)

<a id="sym-1894574"></a>

## google::protobuf::StringValue::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 605 · function

```
::absl::string_view google::protobuf::StringValue::FullMessageName()
```

AST · строки 605–605

```
605 Возвращает "google.protobuf.StringValue"
```

<a id="sym-1894575"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 608 · prototype

```
google::protobuf::StringValue::StringValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894576"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 609 · prototype

```
google::protobuf::StringValue::StringValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const StringValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894577"></a>

## google::protobuf::StringValue::StringValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 610 · function

```
google::protobuf::StringValue::StringValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,StringValue && from)
```

Границы Ctags · строки 610–614

```
613 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894578"></a>

## google::protobuf::StringValue::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 615 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::StringValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894579"></a>

## google::protobuf::StringValue::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 616 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::StringValue::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894580"></a>

## google::protobuf::StringValue::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 619 · prototype

```
auto google::protobuf::StringValue::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894581"></a>

## google::protobuf::StringValue::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 622 · prototype

```
auto google::protobuf::StringValue::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894582"></a>

## google::protobuf::StringValue::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 624 · prototype

```
::google::protobuf::Metadata google::protobuf::StringValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894583"></a>

## google::protobuf::StringValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 632 · prototype

```
void google::protobuf::StringValue::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894928)

Комментарий исходника

```
string value = 1;
```

<a id="sym-1894584"></a>

## google::protobuf::StringValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 633 · prototype

```
const std::string & google::protobuf::StringValue::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894929)

<a id="sym-1894585"></a>

## google::protobuf::StringValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 635 · prototype

```
void google::protobuf::StringValue::set_value(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894586"></a>

## google::protobuf::StringValue::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 636 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::StringValue::mutable_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894931)

<a id="sym-1894587"></a>

## google::protobuf::StringValue::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 637 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::StringValue::release_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894935)

<a id="sym-1894588"></a>

## google::protobuf::StringValue::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 638 · prototype

```
void google::protobuf::StringValue::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894936)

<a id="sym-1894589"></a>

## google::protobuf::StringValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 641 · prototype

```
const std::string & google::protobuf::StringValue::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894932)

<a id="sym-1894590"></a>

## google::protobuf::StringValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 642 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::StringValue::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894591"></a>

## google::protobuf::StringValue::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 643 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::StringValue::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894934)

<a id="sym-1894592"></a>

## google::protobuf::StringValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 662 · prototype

```
google::protobuf::StringValue::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894593"></a>

## google::protobuf::StringValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 663 · prototype

```
google::protobuf::StringValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894594"></a>

## google::protobuf::StringValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 666 · prototype

```
google::protobuf::StringValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const StringValue & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894595"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 685 · function

```
google::protobuf::Int64Value::Int64Value()
```

AST · строки 685–685

```
685 Инициализирует — : Int64Value(nullptr)
685 Пустое тело функции.
```

<a id="sym-1894596"></a>

## google::protobuf::Int64Value::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 689 · function

```
void google::protobuf::Int64Value::operator delete(Int64Value * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 689–692

```
690 Вызывает SharedDtor(*msg)
691 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Int64Value))
```

<a id="sym-1894597"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 696 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Int64Value::Int64Value(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894598"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 698 · function

```
google::protobuf::Int64Value::Int64Value(const Int64Value & from)
```

AST · строки 698–698

```
698 Инициализирует — : Int64Value(nullptr, from)
698 Пустое тело функции.
```

<a id="sym-1894599"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 699 · function

```
google::protobuf::Int64Value::Int64Value(Int64Value && from)
```

AST · строки 699–700

```
700 Инициализирует — : Int64Value(nullptr, std::move(from))
700 Пустое тело функции.
```

<a id="sym-1894600"></a>

## google::protobuf::Int64Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 701 · function

```
Int64Value & google::protobuf::Int64Value::operator =(const Int64Value & from)
```

Границы Ctags · строки 701–704

```
702 Вызывает CopyFrom(from)
703 Возвращает *this
```

<a id="sym-1894601"></a>

## google::protobuf::Int64Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 705 · function

```
Int64Value & google::protobuf::Int64Value::operator =(Int64Value && from)
```

Границы Ctags · строки 705–713

```
706 Если (this == &from)
706   Возвращает *this
707 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
708   Вызывает InternalSwap(&from)
709 Иначе
710   Вызывает CopyFrom(from)
712 Возвращает *this
```

<a id="sym-1894602"></a>

## google::protobuf::Int64Value::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 715 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Int64Value::unknown_fields() const
```

Границы Ctags · строки 715–718

```
717 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894603"></a>

## google::protobuf::Int64Value::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 719 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Int64Value::mutable_unknown_fields()
```

AST · строки 719–722

```
721 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894604"></a>

## google::protobuf::Int64Value::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 724 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Int64Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–726

```
725 Возвращает GetDescriptor()
```

<a id="sym-1894605"></a>

## google::protobuf::Int64Value::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 727 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Int64Value::GetDescriptor()
```

AST · строки 727–729

```
728 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894606"></a>

## google::protobuf::Int64Value::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 730 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Int64Value::GetReflection()
```

AST · строки 730–732

```
731 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894607"></a>

## google::protobuf::Int64Value::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 733 · function

```
const Int64Value & google::protobuf::Int64Value::default_instance()
```

Границы Ctags · строки 733–736

```
734 Возвращает *reinterpret_cast<const Int64Value*>( &_Int64Value_default_instance_)
```

<a id="sym-1894608"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 738 · function

```
void google::protobuf::swap(Int64Value & a,Int64Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 738–738

```
738 Вызывает a.Swap(&b)
```

<a id="sym-1894609"></a>

## google::protobuf::Int64Value::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 739 · function

```
void google::protobuf::Int64Value::Swap(Int64Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 739–746

```
740 Если (other == this)
740   Завершает вызов без значения
741 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
742   Вызывает InternalSwap(other)
743 Иначе
744   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894610"></a>

## google::protobuf::Int64Value::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 747 · function

```
void google::protobuf::Int64Value::UnsafeArenaSwap(Int64Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 747–751

```
748 Если (other == this)
748   Завершает вызов без значения
749 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
750 Вызывает InternalSwap(other)
```

<a id="sym-1894611"></a>

## google::protobuf::Int64Value::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 755 · function

```
Int64Value * PROTOBUF_NONNULL google::protobuf::Int64Value::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 755–757

```
756 Возвращает ::google::protobuf::Message::DefaultConstruct<Int64Value>(arena)
```

<a id="sym-1894612"></a>

## google::protobuf::Int64Value::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 759 · prototype

```
void google::protobuf::Int64Value::CopyFrom(const Int64Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 702](symbols-1895.md#sym-1894600) · [строка 710](symbols-1895.md#sym-1894601)

<a id="sym-1894613"></a>

## google::protobuf::Int64Value::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 761 · function

```
void google::protobuf::Int64Value::MergeFrom(const Int64Value & from)
```

Передаёт управление Int64Value::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 761–761

```
761 Вызывает Int64Value::MergeImpl(*this, from)
```

<a id="sym-1894614"></a>

## google::protobuf::Int64Value::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 764 · prototype

```
void google::protobuf::Int64Value::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894615"></a>

## google::protobuf::Int64Value::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 768 · function

```
bool google::protobuf::Int64Value::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 768–770

```
769 Возвращает true
```

<a id="sym-1894616"></a>

## google::protobuf::Int64Value::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 771 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Int64Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894617"></a>

## google::protobuf::Int64Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 774 · prototype

```
::size_t google::protobuf::Int64Value::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894618"></a>

## google::protobuf::Int64Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 775 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Int64Value::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894619"></a>

## google::protobuf::Int64Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 780 · function

```
::size_t google::protobuf::Int64Value::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894620"></a>

## google::protobuf::Int64Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 781 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Int64Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–785

```
784 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894621"></a>

## google::protobuf::Int64Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 787 · prototype

```
::size_t google::protobuf::Int64Value::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894619)

<a id="sym-1894622"></a>

## google::protobuf::Int64Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 788 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Int64Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894620)

<a id="sym-1894623"></a>

## google::protobuf::Int64Value::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 792 · function

```
int google::protobuf::Int64Value::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–792

```
792 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894624"></a>

## google::protobuf::Int64Value::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 795 · prototype

```
void google::protobuf::Int64Value::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894625"></a>

## google::protobuf::Int64Value::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 796 · prototype

```
void google::protobuf::Int64Value::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 690](symbols-1895.md#sym-1894596)

<a id="sym-1894626"></a>

## google::protobuf::Int64Value::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 797 · prototype

```
void google::protobuf::Int64Value::InternalSwap(Int64Value * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 708](symbols-1895.md#sym-1894601) · [строка 742](symbols-1895.md#sym-1894609) · [строка 750](symbols-1895.md#sym-1894610)

<a id="sym-1894627"></a>

## google::protobuf::Int64Value::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 801 · function

```
::absl::string_view google::protobuf::Int64Value::FullMessageName()
```

AST · строки 801–801

```
801 Возвращает "google.protobuf.Int64Value"
```

<a id="sym-1894628"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 804 · prototype

```
google::protobuf::Int64Value::Int64Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894629"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 805 · prototype

```
google::protobuf::Int64Value::Int64Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Int64Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894630"></a>

## google::protobuf::Int64Value::Int64Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 806 · function

```
google::protobuf::Int64Value::Int64Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Int64Value && from)
```

Границы Ctags · строки 806–810

```
809 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894631"></a>

## google::protobuf::Int64Value::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 811 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Int64Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894632"></a>

## google::protobuf::Int64Value::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 812 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Int64Value::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894633"></a>

## google::protobuf::Int64Value::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 815 · prototype

```
auto google::protobuf::Int64Value::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894634"></a>

## google::protobuf::Int64Value::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 818 · prototype

```
auto google::protobuf::Int64Value::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894635"></a>

## google::protobuf::Int64Value::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 820 · prototype

```
::google::protobuf::Metadata google::protobuf::Int64Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894636"></a>

## google::protobuf::Int64Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 828 · prototype

```
void google::protobuf::Int64Value::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894903)

Комментарий исходника

```
int64 value = 1;
```

<a id="sym-1894637"></a>

## google::protobuf::Int64Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 829 · prototype

```
::int64_t google::protobuf::Int64Value::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894904)

<a id="sym-1894638"></a>

## google::protobuf::Int64Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 830 · prototype

```
void google::protobuf::Int64Value::set_value(::int64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894905)

<a id="sym-1894639"></a>

## google::protobuf::Int64Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 833 · prototype

```
::int64_t google::protobuf::Int64Value::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894906)

<a id="sym-1894640"></a>

## google::protobuf::Int64Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 834 · prototype

```
void google::protobuf::Int64Value::_internal_set_value(::int64_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894907)

<a id="sym-1894641"></a>

## google::protobuf::Int64Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 853 · prototype

```
google::protobuf::Int64Value::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894642"></a>

## google::protobuf::Int64Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 854 · prototype

```
google::protobuf::Int64Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894643"></a>

## google::protobuf::Int64Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 857 · prototype

```
google::protobuf::Int64Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Int64Value & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894644"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 876 · function

```
google::protobuf::Int32Value::Int32Value()
```

AST · строки 876–876

```
876 Инициализирует — : Int32Value(nullptr)
876 Пустое тело функции.
```

<a id="sym-1894645"></a>

## google::protobuf::Int32Value::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 880 · function

```
void google::protobuf::Int32Value::operator delete(Int32Value * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 880–883

```
881 Вызывает SharedDtor(*msg)
882 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Int32Value))
```

<a id="sym-1894646"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 887 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Int32Value::Int32Value(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894647"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 889 · function

```
google::protobuf::Int32Value::Int32Value(const Int32Value & from)
```

AST · строки 889–889

```
889 Инициализирует — : Int32Value(nullptr, from)
889 Пустое тело функции.
```

<a id="sym-1894648"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 890 · function

```
google::protobuf::Int32Value::Int32Value(Int32Value && from)
```

AST · строки 890–891

```
891 Инициализирует — : Int32Value(nullptr, std::move(from))
891 Пустое тело функции.
```

<a id="sym-1894649"></a>

## google::protobuf::Int32Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 892 · function

```
Int32Value & google::protobuf::Int32Value::operator =(const Int32Value & from)
```

Границы Ctags · строки 892–895

```
893 Вызывает CopyFrom(from)
894 Возвращает *this
```

<a id="sym-1894650"></a>

## google::protobuf::Int32Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 896 · function

```
Int32Value & google::protobuf::Int32Value::operator =(Int32Value && from)
```

Границы Ctags · строки 896–904

```
897 Если (this == &from)
897   Возвращает *this
898 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
899   Вызывает InternalSwap(&from)
900 Иначе
901   Вызывает CopyFrom(from)
903 Возвращает *this
```

<a id="sym-1894651"></a>

## google::protobuf::Int32Value::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 906 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Int32Value::unknown_fields() const
```

Границы Ctags · строки 906–909

```
908 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894652"></a>

## google::protobuf::Int32Value::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 910 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Int32Value::mutable_unknown_fields()
```

AST · строки 910–913

```
912 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894653"></a>

## google::protobuf::Int32Value::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 915 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Int32Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–917

```
916 Возвращает GetDescriptor()
```

<a id="sym-1894654"></a>

## google::protobuf::Int32Value::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 918 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Int32Value::GetDescriptor()
```

AST · строки 918–920

```
919 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894655"></a>

## google::protobuf::Int32Value::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 921 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Int32Value::GetReflection()
```

AST · строки 921–923

```
922 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894656"></a>

## google::protobuf::Int32Value::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 924 · function

```
const Int32Value & google::protobuf::Int32Value::default_instance()
```

Границы Ctags · строки 924–927

```
925 Возвращает *reinterpret_cast<const Int32Value*>( &_Int32Value_default_instance_)
```

<a id="sym-1894657"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 929 · function

```
void google::protobuf::swap(Int32Value & a,Int32Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 929–929

```
929 Вызывает a.Swap(&b)
```

<a id="sym-1894658"></a>

## google::protobuf::Int32Value::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 930 · function

```
void google::protobuf::Int32Value::Swap(Int32Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 930–937

```
931 Если (other == this)
931   Завершает вызов без значения
932 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
933   Вызывает InternalSwap(other)
934 Иначе
935   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894659"></a>

## google::protobuf::Int32Value::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 938 · function

```
void google::protobuf::Int32Value::UnsafeArenaSwap(Int32Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 938–942

```
939 Если (other == this)
939   Завершает вызов без значения
940 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
941 Вызывает InternalSwap(other)
```

<a id="sym-1894660"></a>

## google::protobuf::Int32Value::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 946 · function

```
Int32Value * PROTOBUF_NONNULL google::protobuf::Int32Value::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 946–948

```
947 Возвращает ::google::protobuf::Message::DefaultConstruct<Int32Value>(arena)
```

<a id="sym-1894661"></a>

## google::protobuf::Int32Value::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 950 · prototype

```
void google::protobuf::Int32Value::CopyFrom(const Int32Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 893](symbols-1895.md#sym-1894649) · [строка 901](symbols-1895.md#sym-1894650)

<a id="sym-1894662"></a>

## google::protobuf::Int32Value::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 952 · function

```
void google::protobuf::Int32Value::MergeFrom(const Int32Value & from)
```

Передаёт управление Int32Value::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 952–952

```
952 Вызывает Int32Value::MergeImpl(*this, from)
```

<a id="sym-1894663"></a>

## google::protobuf::Int32Value::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 955 · prototype

```
void google::protobuf::Int32Value::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894664"></a>

## google::protobuf::Int32Value::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 959 · function

```
bool google::protobuf::Int32Value::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 959–961

```
960 Возвращает true
```

<a id="sym-1894665"></a>

## google::protobuf::Int32Value::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 962 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Int32Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894666"></a>

## google::protobuf::Int32Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 965 · prototype

```
::size_t google::protobuf::Int32Value::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894667"></a>

## google::protobuf::Int32Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 966 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Int32Value::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894668"></a>

## google::protobuf::Int32Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 971 · function

```
::size_t google::protobuf::Int32Value::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894669"></a>

## google::protobuf::Int32Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 972 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Int32Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 972–976

```
975 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894670"></a>

## google::protobuf::Int32Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 978 · prototype

```
::size_t google::protobuf::Int32Value::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894668)

<a id="sym-1894671"></a>

## google::protobuf::Int32Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 979 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Int32Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894669)

<a id="sym-1894672"></a>

## google::protobuf::Int32Value::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 983 · function

```
int google::protobuf::Int32Value::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–983

```
983 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894673"></a>

## google::protobuf::Int32Value::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 986 · prototype

```
void google::protobuf::Int32Value::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894674"></a>

## google::protobuf::Int32Value::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 987 · prototype

```
void google::protobuf::Int32Value::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 881](symbols-1895.md#sym-1894645)

<a id="sym-1894675"></a>

## google::protobuf::Int32Value::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 988 · prototype

```
void google::protobuf::Int32Value::InternalSwap(Int32Value * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 899](symbols-1895.md#sym-1894650) · [строка 933](symbols-1895.md#sym-1894658) · [строка 941](symbols-1895.md#sym-1894659)

<a id="sym-1894676"></a>

## google::protobuf::Int32Value::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 992 · function

```
::absl::string_view google::protobuf::Int32Value::FullMessageName()
```

AST · строки 992–992

```
992 Возвращает "google.protobuf.Int32Value"
```

<a id="sym-1894677"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 995 · prototype

```
google::protobuf::Int32Value::Int32Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894678"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 996 · prototype

```
google::protobuf::Int32Value::Int32Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Int32Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894679"></a>

## google::protobuf::Int32Value::Int32Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 997 · function

```
google::protobuf::Int32Value::Int32Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Int32Value && from)
```

Границы Ctags · строки 997–1001

```
1000 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894680"></a>

## google::protobuf::Int32Value::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1002 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Int32Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894681"></a>

## google::protobuf::Int32Value::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1003 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Int32Value::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894682"></a>

## google::protobuf::Int32Value::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1006 · prototype

```
auto google::protobuf::Int32Value::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894683"></a>

## google::protobuf::Int32Value::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1009 · prototype

```
auto google::protobuf::Int32Value::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894684"></a>

## google::protobuf::Int32Value::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1011 · prototype

```
::google::protobuf::Metadata google::protobuf::Int32Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894685"></a>

## google::protobuf::Int32Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1019 · prototype

```
void google::protobuf::Int32Value::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894913)

Комментарий исходника

```
int32 value = 1;
```

<a id="sym-1894686"></a>

## google::protobuf::Int32Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1020 · prototype

```
::int32_t google::protobuf::Int32Value::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894914)

<a id="sym-1894687"></a>

## google::protobuf::Int32Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1021 · prototype

```
void google::protobuf::Int32Value::set_value(::int32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894915)

<a id="sym-1894688"></a>

## google::protobuf::Int32Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1024 · prototype

```
::int32_t google::protobuf::Int32Value::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894916)

<a id="sym-1894689"></a>

## google::protobuf::Int32Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1025 · prototype

```
void google::protobuf::Int32Value::_internal_set_value(::int32_t value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894917)

<a id="sym-1894690"></a>

## google::protobuf::Int32Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1044 · prototype

```
google::protobuf::Int32Value::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894691"></a>

## google::protobuf::Int32Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1045 · prototype

```
google::protobuf::Int32Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894692"></a>

## google::protobuf::Int32Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1048 · prototype

```
google::protobuf::Int32Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Int32Value & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894693"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1067 · function

```
google::protobuf::FloatValue::FloatValue()
```

AST · строки 1067–1067

```
1067 Инициализирует — : FloatValue(nullptr)
1067 Пустое тело функции.
```

<a id="sym-1894694"></a>

## google::protobuf::FloatValue::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1071 · function

```
void google::protobuf::FloatValue::operator delete(FloatValue * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1071–1074

```
1072 Вызывает SharedDtor(*msg)
1073 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(FloatValue))
```

<a id="sym-1894695"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1078 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::FloatValue::FloatValue(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894696"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1080 · function

```
google::protobuf::FloatValue::FloatValue(const FloatValue & from)
```

AST · строки 1080–1080

```
1080 Инициализирует — : FloatValue(nullptr, from)
1080 Пустое тело функции.
```

<a id="sym-1894697"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1081 · function

```
google::protobuf::FloatValue::FloatValue(FloatValue && from)
```

AST · строки 1081–1082

```
1082 Инициализирует — : FloatValue(nullptr, std::move(from))
1082 Пустое тело функции.
```

<a id="sym-1894698"></a>

## google::protobuf::FloatValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1083 · function

```
FloatValue & google::protobuf::FloatValue::operator =(const FloatValue & from)
```

Границы Ctags · строки 1083–1086

```
1084 Вызывает CopyFrom(from)
1085 Возвращает *this
```

<a id="sym-1894699"></a>

## google::protobuf::FloatValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1087 · function

```
FloatValue & google::protobuf::FloatValue::operator =(FloatValue && from)
```

Границы Ctags · строки 1087–1095

```
1088 Если (this == &from)
1088   Возвращает *this
1089 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1090   Вызывает InternalSwap(&from)
1091 Иначе
1092   Вызывает CopyFrom(from)
1094 Возвращает *this
```

<a id="sym-1894700"></a>

## google::protobuf::FloatValue::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1097 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::FloatValue::unknown_fields() const
```

Границы Ctags · строки 1097–1100

```
1099 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894701"></a>

## google::protobuf::FloatValue::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1101 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::FloatValue::mutable_unknown_fields()
```

AST · строки 1101–1104

```
1103 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894702"></a>

## google::protobuf::FloatValue::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1106 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FloatValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1108

```
1107 Возвращает GetDescriptor()
```

<a id="sym-1894703"></a>

## google::protobuf::FloatValue::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1109 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::FloatValue::GetDescriptor()
```

AST · строки 1109–1111

```
1110 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894704"></a>

## google::protobuf::FloatValue::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1112 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::FloatValue::GetReflection()
```

AST · строки 1112–1114

```
1113 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894705"></a>

## google::protobuf::FloatValue::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1115 · function

```
const FloatValue & google::protobuf::FloatValue::default_instance()
```

Границы Ctags · строки 1115–1118

```
1116 Возвращает *reinterpret_cast<const FloatValue*>( &_FloatValue_default_instance_)
```

<a id="sym-1894706"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1120 · function

```
void google::protobuf::swap(FloatValue & a,FloatValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1120–1120

```
1120 Вызывает a.Swap(&b)
```

<a id="sym-1894707"></a>

## google::protobuf::FloatValue::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1121 · function

```
void google::protobuf::FloatValue::Swap(FloatValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1121–1128

```
1122 Если (other == this)
1122   Завершает вызов без значения
1123 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1124   Вызывает InternalSwap(other)
1125 Иначе
1126   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894708"></a>

## google::protobuf::FloatValue::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1129 · function

```
void google::protobuf::FloatValue::UnsafeArenaSwap(FloatValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1129–1133

```
1130 Если (other == this)
1130   Завершает вызов без значения
1131 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1132 Вызывает InternalSwap(other)
```

<a id="sym-1894709"></a>

## google::protobuf::FloatValue::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1137 · function

```
FloatValue * PROTOBUF_NONNULL google::protobuf::FloatValue::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1137–1139

```
1138 Возвращает ::google::protobuf::Message::DefaultConstruct<FloatValue>(arena)
```

<a id="sym-1894710"></a>

## google::protobuf::FloatValue::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1141 · prototype

```
void google::protobuf::FloatValue::CopyFrom(const FloatValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1084](symbols-1895.md#sym-1894698) · [строка 1092](symbols-1895.md#sym-1894699)

<a id="sym-1894711"></a>

## google::protobuf::FloatValue::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1143 · function

```
void google::protobuf::FloatValue::MergeFrom(const FloatValue & from)
```

Передаёт управление FloatValue::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1143–1143

```
1143 Вызывает FloatValue::MergeImpl(*this, from)
```

<a id="sym-1894712"></a>

## google::protobuf::FloatValue::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1146 · prototype

```
void google::protobuf::FloatValue::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894713"></a>

## google::protobuf::FloatValue::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1150 · function

```
bool google::protobuf::FloatValue::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1150–1152

```
1151 Возвращает true
```

<a id="sym-1894714"></a>

## google::protobuf::FloatValue::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1153 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::FloatValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894715"></a>

## google::protobuf::FloatValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1156 · prototype

```
::size_t google::protobuf::FloatValue::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894716"></a>

## google::protobuf::FloatValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1157 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FloatValue::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894717"></a>

## google::protobuf::FloatValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1162 · function

```
::size_t google::protobuf::FloatValue::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1162

```
1162 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894718"></a>

## google::protobuf::FloatValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1163 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FloatValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1167

```
1166 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894719"></a>

## google::protobuf::FloatValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1169 · prototype

```
::size_t google::protobuf::FloatValue::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894717)

<a id="sym-1894720"></a>

## google::protobuf::FloatValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1170 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::FloatValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894718)

<a id="sym-1894721"></a>

## google::protobuf::FloatValue::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1174 · function

```
int google::protobuf::FloatValue::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1174–1174

```
1174 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894722"></a>

## google::protobuf::FloatValue::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1177 · prototype

```
void google::protobuf::FloatValue::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894723"></a>

## google::protobuf::FloatValue::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1178 · prototype

```
void google::protobuf::FloatValue::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1072](symbols-1895.md#sym-1894694)

<a id="sym-1894724"></a>

## google::protobuf::FloatValue::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1179 · prototype

```
void google::protobuf::FloatValue::InternalSwap(FloatValue * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1090](symbols-1895.md#sym-1894699) · [строка 1124](symbols-1895.md#sym-1894707) · [строка 1132](symbols-1895.md#sym-1894708)

<a id="sym-1894725"></a>

## google::protobuf::FloatValue::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1183 · function

```
::absl::string_view google::protobuf::FloatValue::FullMessageName()
```

AST · строки 1183–1183

```
1183 Возвращает "google.protobuf.FloatValue"
```

<a id="sym-1894726"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1186 · prototype

```
google::protobuf::FloatValue::FloatValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894727"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1187 · prototype

```
google::protobuf::FloatValue::FloatValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const FloatValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894728"></a>

## google::protobuf::FloatValue::FloatValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1188 · function

```
google::protobuf::FloatValue::FloatValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,FloatValue && from)
```

Границы Ctags · строки 1188–1192

```
1191 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894729"></a>

## google::protobuf::FloatValue::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1193 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::FloatValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894730"></a>

## google::protobuf::FloatValue::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1194 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::FloatValue::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894731"></a>

## google::protobuf::FloatValue::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1197 · prototype

```
auto google::protobuf::FloatValue::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894732"></a>

## google::protobuf::FloatValue::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1200 · prototype

```
auto google::protobuf::FloatValue::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894733"></a>

## google::protobuf::FloatValue::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1202 · prototype

```
::google::protobuf::Metadata google::protobuf::FloatValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894734"></a>

## google::protobuf::FloatValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1210 · prototype

```
void google::protobuf::FloatValue::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894898)

Комментарий исходника

```
float value = 1;
```

<a id="sym-1894735"></a>

## google::protobuf::FloatValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1211 · prototype

```
float google::protobuf::FloatValue::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894899)

<a id="sym-1894736"></a>

## google::protobuf::FloatValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1212 · prototype

```
void google::protobuf::FloatValue::set_value(float value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894900)

<a id="sym-1894737"></a>

## google::protobuf::FloatValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1215 · prototype

```
float google::protobuf::FloatValue::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894901)

<a id="sym-1894738"></a>

## google::protobuf::FloatValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1216 · prototype

```
void google::protobuf::FloatValue::_internal_set_value(float value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894902)

<a id="sym-1894739"></a>

## google::protobuf::FloatValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1235 · prototype

```
google::protobuf::FloatValue::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894740"></a>

## google::protobuf::FloatValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1236 · prototype

```
google::protobuf::FloatValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894741"></a>

## google::protobuf::FloatValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1239 · prototype

```
google::protobuf::FloatValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const FloatValue & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894742"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1258 · function

```
google::protobuf::DoubleValue::DoubleValue()
```

AST · строки 1258–1258

```
1258 Инициализирует — : DoubleValue(nullptr)
1258 Пустое тело функции.
```

<a id="sym-1894743"></a>

## google::protobuf::DoubleValue::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1262 · function

```
void google::protobuf::DoubleValue::operator delete(DoubleValue * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1262–1265

```
1263 Вызывает SharedDtor(*msg)
1264 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(DoubleValue))
```

<a id="sym-1894744"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1269 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::DoubleValue::DoubleValue(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894745"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1271 · function

```
google::protobuf::DoubleValue::DoubleValue(const DoubleValue & from)
```

AST · строки 1271–1271

```
1271 Инициализирует — : DoubleValue(nullptr, from)
1271 Пустое тело функции.
```

<a id="sym-1894746"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1272 · function

```
google::protobuf::DoubleValue::DoubleValue(DoubleValue && from)
```

AST · строки 1272–1273

```
1273 Инициализирует — : DoubleValue(nullptr, std::move(from))
1273 Пустое тело функции.
```

<a id="sym-1894747"></a>

## google::protobuf::DoubleValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1274 · function

```
DoubleValue & google::protobuf::DoubleValue::operator =(const DoubleValue & from)
```

Границы Ctags · строки 1274–1277

```
1275 Вызывает CopyFrom(from)
1276 Возвращает *this
```

<a id="sym-1894748"></a>

## google::protobuf::DoubleValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1278 · function

```
DoubleValue & google::protobuf::DoubleValue::operator =(DoubleValue && from)
```

Границы Ctags · строки 1278–1286

```
1279 Если (this == &from)
1279   Возвращает *this
1280 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1281   Вызывает InternalSwap(&from)
1282 Иначе
1283   Вызывает CopyFrom(from)
1285 Возвращает *this
```

<a id="sym-1894749"></a>

## google::protobuf::DoubleValue::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1288 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::DoubleValue::unknown_fields() const
```

Границы Ctags · строки 1288–1291

```
1290 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894750"></a>

## google::protobuf::DoubleValue::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1292 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::DoubleValue::mutable_unknown_fields()
```

AST · строки 1292–1295

```
1294 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894751"></a>

## google::protobuf::DoubleValue::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1297 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::DoubleValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1299

```
1298 Возвращает GetDescriptor()
```

<a id="sym-1894752"></a>

## google::protobuf::DoubleValue::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1300 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::DoubleValue::GetDescriptor()
```

AST · строки 1300–1302

```
1301 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894753"></a>

## google::protobuf::DoubleValue::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1303 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::DoubleValue::GetReflection()
```

AST · строки 1303–1305

```
1304 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894754"></a>

## google::protobuf::DoubleValue::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1306 · function

```
const DoubleValue & google::protobuf::DoubleValue::default_instance()
```

Границы Ctags · строки 1306–1309

```
1307 Возвращает *reinterpret_cast<const DoubleValue*>( &_DoubleValue_default_instance_)
```

<a id="sym-1894755"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1311 · function

```
void google::protobuf::swap(DoubleValue & a,DoubleValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1311–1311

```
1311 Вызывает a.Swap(&b)
```

<a id="sym-1894756"></a>

## google::protobuf::DoubleValue::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1312 · function

```
void google::protobuf::DoubleValue::Swap(DoubleValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1312–1319

```
1313 Если (other == this)
1313   Завершает вызов без значения
1314 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1315   Вызывает InternalSwap(other)
1316 Иначе
1317   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894757"></a>

## google::protobuf::DoubleValue::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1320 · function

```
void google::protobuf::DoubleValue::UnsafeArenaSwap(DoubleValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1320–1324

```
1321 Если (other == this)
1321   Завершает вызов без значения
1322 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1323 Вызывает InternalSwap(other)
```

<a id="sym-1894758"></a>

## google::protobuf::DoubleValue::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1328 · function

```
DoubleValue * PROTOBUF_NONNULL google::protobuf::DoubleValue::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1328–1330

```
1329 Возвращает ::google::protobuf::Message::DefaultConstruct<DoubleValue>(arena)
```

<a id="sym-1894759"></a>

## google::protobuf::DoubleValue::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1332 · prototype

```
void google::protobuf::DoubleValue::CopyFrom(const DoubleValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1275](symbols-1895.md#sym-1894747) · [строка 1283](symbols-1895.md#sym-1894748)

<a id="sym-1894760"></a>

## google::protobuf::DoubleValue::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1334 · function

```
void google::protobuf::DoubleValue::MergeFrom(const DoubleValue & from)
```

Передаёт управление DoubleValue::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1334–1334

```
1334 Вызывает DoubleValue::MergeImpl(*this, from)
```

<a id="sym-1894761"></a>

## google::protobuf::DoubleValue::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1337 · prototype

```
void google::protobuf::DoubleValue::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894762"></a>

## google::protobuf::DoubleValue::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1341 · function

```
bool google::protobuf::DoubleValue::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1341–1343

```
1342 Возвращает true
```

<a id="sym-1894763"></a>

## google::protobuf::DoubleValue::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1344 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::DoubleValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894764"></a>

## google::protobuf::DoubleValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1347 · prototype

```
::size_t google::protobuf::DoubleValue::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894765"></a>

## google::protobuf::DoubleValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1348 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::DoubleValue::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894766"></a>

## google::protobuf::DoubleValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1353 · function

```
::size_t google::protobuf::DoubleValue::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1353

```
1353 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894767"></a>

## google::protobuf::DoubleValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1354 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::DoubleValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1354–1358

```
1357 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894768"></a>

## google::protobuf::DoubleValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1360 · prototype

```
::size_t google::protobuf::DoubleValue::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894766)

<a id="sym-1894769"></a>

## google::protobuf::DoubleValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1361 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::DoubleValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894767)

<a id="sym-1894770"></a>

## google::protobuf::DoubleValue::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1365 · function

```
int google::protobuf::DoubleValue::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1365–1365

```
1365 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894771"></a>

## google::protobuf::DoubleValue::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1368 · prototype

```
void google::protobuf::DoubleValue::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894772"></a>

## google::protobuf::DoubleValue::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1369 · prototype

```
void google::protobuf::DoubleValue::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1263](symbols-1895.md#sym-1894743)

<a id="sym-1894773"></a>

## google::protobuf::DoubleValue::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1370 · prototype

```
void google::protobuf::DoubleValue::InternalSwap(DoubleValue * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1281](symbols-1895.md#sym-1894748) · [строка 1315](symbols-1895.md#sym-1894756) · [строка 1323](symbols-1895.md#sym-1894757)

<a id="sym-1894774"></a>

## google::protobuf::DoubleValue::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1374 · function

```
::absl::string_view google::protobuf::DoubleValue::FullMessageName()
```

AST · строки 1374–1374

```
1374 Возвращает "google.protobuf.DoubleValue"
```

<a id="sym-1894775"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1377 · prototype

```
google::protobuf::DoubleValue::DoubleValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894776"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1378 · prototype

```
google::protobuf::DoubleValue::DoubleValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const DoubleValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894777"></a>

## google::protobuf::DoubleValue::DoubleValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1379 · function

```
google::protobuf::DoubleValue::DoubleValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,DoubleValue && from)
```

Границы Ctags · строки 1379–1383

```
1382 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894778"></a>

## google::protobuf::DoubleValue::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1384 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::DoubleValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894779"></a>

## google::protobuf::DoubleValue::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1385 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::DoubleValue::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894780"></a>

## google::protobuf::DoubleValue::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1388 · prototype

```
auto google::protobuf::DoubleValue::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894781"></a>

## google::protobuf::DoubleValue::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1391 · prototype

```
auto google::protobuf::DoubleValue::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894782"></a>

## google::protobuf::DoubleValue::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1393 · prototype

```
::google::protobuf::Metadata google::protobuf::DoubleValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894783"></a>

## google::protobuf::DoubleValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1401 · prototype

```
void google::protobuf::DoubleValue::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894893)

Комментарий исходника

```
double value = 1;
```

<a id="sym-1894784"></a>

## google::protobuf::DoubleValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1402 · prototype

```
double google::protobuf::DoubleValue::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894894)

<a id="sym-1894785"></a>

## google::protobuf::DoubleValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1403 · prototype

```
void google::protobuf::DoubleValue::set_value(double value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894895)

<a id="sym-1894786"></a>

## google::protobuf::DoubleValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1406 · prototype

```
double google::protobuf::DoubleValue::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894896)

<a id="sym-1894787"></a>

## google::protobuf::DoubleValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1407 · prototype

```
void google::protobuf::DoubleValue::_internal_set_value(double value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894897)

<a id="sym-1894788"></a>

## google::protobuf::DoubleValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1426 · prototype

```
google::protobuf::DoubleValue::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894789"></a>

## google::protobuf::DoubleValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1427 · prototype

```
google::protobuf::DoubleValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894790"></a>

## google::protobuf::DoubleValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1430 · prototype

```
google::protobuf::DoubleValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const DoubleValue & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894791"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1449 · function

```
google::protobuf::BytesValue::BytesValue()
```

AST · строки 1449–1449

```
1449 Инициализирует — : BytesValue(nullptr)
1449 Пустое тело функции.
```

<a id="sym-1894792"></a>

## google::protobuf::BytesValue::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1453 · function

```
void google::protobuf::BytesValue::operator delete(BytesValue * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1453–1456

```
1454 Вызывает SharedDtor(*msg)
1455 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(BytesValue))
```

<a id="sym-1894793"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1460 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::BytesValue::BytesValue(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894794"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1462 · function

```
google::protobuf::BytesValue::BytesValue(const BytesValue & from)
```

AST · строки 1462–1462

```
1462 Инициализирует — : BytesValue(nullptr, from)
1462 Пустое тело функции.
```

<a id="sym-1894795"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1463 · function

```
google::protobuf::BytesValue::BytesValue(BytesValue && from)
```

AST · строки 1463–1464

```
1464 Инициализирует — : BytesValue(nullptr, std::move(from))
1464 Пустое тело функции.
```

<a id="sym-1894796"></a>

## google::protobuf::BytesValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1465 · function

```
BytesValue & google::protobuf::BytesValue::operator =(const BytesValue & from)
```

Границы Ctags · строки 1465–1468

```
1466 Вызывает CopyFrom(from)
1467 Возвращает *this
```

<a id="sym-1894797"></a>

## google::protobuf::BytesValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1469 · function

```
BytesValue & google::protobuf::BytesValue::operator =(BytesValue && from)
```

Границы Ctags · строки 1469–1477

```
1470 Если (this == &from)
1470   Возвращает *this
1471 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1472   Вызывает InternalSwap(&from)
1473 Иначе
1474   Вызывает CopyFrom(from)
1476 Возвращает *this
```

<a id="sym-1894798"></a>

## google::protobuf::BytesValue::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1479 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::BytesValue::unknown_fields() const
```

Границы Ctags · строки 1479–1482

```
1481 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894799"></a>

## google::protobuf::BytesValue::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1483 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::BytesValue::mutable_unknown_fields()
```

AST · строки 1483–1486

```
1485 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894800"></a>

## google::protobuf::BytesValue::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1488 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::BytesValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1488–1490

```
1489 Возвращает GetDescriptor()
```

<a id="sym-1894801"></a>

## google::protobuf::BytesValue::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1491 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::BytesValue::GetDescriptor()
```

AST · строки 1491–1493

```
1492 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894802"></a>

## google::protobuf::BytesValue::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1494 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::BytesValue::GetReflection()
```

AST · строки 1494–1496

```
1495 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894803"></a>

## google::protobuf::BytesValue::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1497 · function

```
const BytesValue & google::protobuf::BytesValue::default_instance()
```

Границы Ctags · строки 1497–1500

```
1498 Возвращает *reinterpret_cast<const BytesValue*>( &_BytesValue_default_instance_)
```

<a id="sym-1894804"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1502 · function

```
void google::protobuf::swap(BytesValue & a,BytesValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1502–1502

```
1502 Вызывает a.Swap(&b)
```

<a id="sym-1894805"></a>

## google::protobuf::BytesValue::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1503 · function

```
void google::protobuf::BytesValue::Swap(BytesValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1503–1510

```
1504 Если (other == this)
1504   Завершает вызов без значения
1505 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1506   Вызывает InternalSwap(other)
1507 Иначе
1508   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894806"></a>

## google::protobuf::BytesValue::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1511 · function

```
void google::protobuf::BytesValue::UnsafeArenaSwap(BytesValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1511–1515

```
1512 Если (other == this)
1512   Завершает вызов без значения
1513 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1514 Вызывает InternalSwap(other)
```

<a id="sym-1894807"></a>

## google::protobuf::BytesValue::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1519 · function

```
BytesValue * PROTOBUF_NONNULL google::protobuf::BytesValue::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1519–1521

```
1520 Возвращает ::google::protobuf::Message::DefaultConstruct<BytesValue>(arena)
```

<a id="sym-1894808"></a>

## google::protobuf::BytesValue::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1523 · prototype

```
void google::protobuf::BytesValue::CopyFrom(const BytesValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1466](symbols-1895.md#sym-1894796) · [строка 1474](symbols-1895.md#sym-1894797)

<a id="sym-1894809"></a>

## google::protobuf::BytesValue::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1525 · function

```
void google::protobuf::BytesValue::MergeFrom(const BytesValue & from)
```

Передаёт управление BytesValue::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1525–1525

```
1525 Вызывает BytesValue::MergeImpl(*this, from)
```

<a id="sym-1894810"></a>

## google::protobuf::BytesValue::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1528 · prototype

```
void google::protobuf::BytesValue::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894811"></a>

## google::protobuf::BytesValue::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1532 · function

```
bool google::protobuf::BytesValue::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1532–1534

```
1533 Возвращает true
```

<a id="sym-1894812"></a>

## google::protobuf::BytesValue::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1535 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::BytesValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894813"></a>

## google::protobuf::BytesValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1538 · prototype

```
::size_t google::protobuf::BytesValue::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894814"></a>

## google::protobuf::BytesValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1539 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::BytesValue::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894815"></a>

## google::protobuf::BytesValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1544 · function

```
::size_t google::protobuf::BytesValue::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1544–1544

```
1544 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894816"></a>

## google::protobuf::BytesValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1545 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::BytesValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1545–1549

```
1548 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894817"></a>

## google::protobuf::BytesValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1551 · prototype

```
::size_t google::protobuf::BytesValue::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894815)

<a id="sym-1894818"></a>

## google::protobuf::BytesValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1552 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::BytesValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894816)

<a id="sym-1894819"></a>

## google::protobuf::BytesValue::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1556 · function

```
int google::protobuf::BytesValue::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1556–1556

```
1556 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894820"></a>

## google::protobuf::BytesValue::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1559 · prototype

```
void google::protobuf::BytesValue::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894821"></a>

## google::protobuf::BytesValue::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1560 · prototype

```
void google::protobuf::BytesValue::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1454](symbols-1895.md#sym-1894792)

<a id="sym-1894822"></a>

## google::protobuf::BytesValue::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1561 · prototype

```
void google::protobuf::BytesValue::InternalSwap(BytesValue * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1472](symbols-1895.md#sym-1894797) · [строка 1506](symbols-1895.md#sym-1894805) · [строка 1514](symbols-1895.md#sym-1894806)

<a id="sym-1894823"></a>

## google::protobuf::BytesValue::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1565 · function

```
::absl::string_view google::protobuf::BytesValue::FullMessageName()
```

AST · строки 1565–1565

```
1565 Возвращает "google.protobuf.BytesValue"
```

<a id="sym-1894824"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1568 · prototype

```
google::protobuf::BytesValue::BytesValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894825"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1569 · prototype

```
google::protobuf::BytesValue::BytesValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const BytesValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894826"></a>

## google::protobuf::BytesValue::BytesValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1570 · function

```
google::protobuf::BytesValue::BytesValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,BytesValue && from)
```

Границы Ctags · строки 1570–1574

```
1573 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894827"></a>

## google::protobuf::BytesValue::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1575 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::BytesValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894828"></a>

## google::protobuf::BytesValue::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1576 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::BytesValue::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894829"></a>

## google::protobuf::BytesValue::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1579 · prototype

```
auto google::protobuf::BytesValue::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894830"></a>

## google::protobuf::BytesValue::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1582 · prototype

```
auto google::protobuf::BytesValue::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894831"></a>

## google::protobuf::BytesValue::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1584 · prototype

```
::google::protobuf::Metadata google::protobuf::BytesValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894832"></a>

## google::protobuf::BytesValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1592 · prototype

```
void google::protobuf::BytesValue::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894937)

Комментарий исходника

```
bytes value = 1;
```

<a id="sym-1894833"></a>

## google::protobuf::BytesValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1593 · prototype

```
const std::string & google::protobuf::BytesValue::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894938)

<a id="sym-1894834"></a>

## google::protobuf::BytesValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1595 · prototype

```
void google::protobuf::BytesValue::set_value(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894835"></a>

## google::protobuf::BytesValue::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1596 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::BytesValue::mutable_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894940)

<a id="sym-1894836"></a>

## google::protobuf::BytesValue::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1597 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::BytesValue::release_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894944)

<a id="sym-1894837"></a>

## google::protobuf::BytesValue::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1598 · prototype

```
void google::protobuf::BytesValue::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894945)

<a id="sym-1894838"></a>

## google::protobuf::BytesValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1601 · prototype

```
const std::string & google::protobuf::BytesValue::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894941)

<a id="sym-1894839"></a>

## google::protobuf::BytesValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1602 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::BytesValue::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894840"></a>

## google::protobuf::BytesValue::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1603 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::BytesValue::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894943)

<a id="sym-1894841"></a>

## google::protobuf::BytesValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1622 · prototype

```
google::protobuf::BytesValue::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894842"></a>

## google::protobuf::BytesValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1623 · prototype

```
google::protobuf::BytesValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894843"></a>

## google::protobuf::BytesValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1626 · prototype

```
google::protobuf::BytesValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const BytesValue & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894844"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1645 · function

```
google::protobuf::BoolValue::BoolValue()
```

AST · строки 1645–1645

```
1645 Инициализирует — : BoolValue(nullptr)
1645 Пустое тело функции.
```

<a id="sym-1894845"></a>

## google::protobuf::BoolValue::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1649 · function

```
void google::protobuf::BoolValue::operator delete(BoolValue * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 1649–1652

```
1650 Вызывает SharedDtor(*msg)
1651 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(BoolValue))
```

<a id="sym-1894846"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1656 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::BoolValue::BoolValue(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894847"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1658 · function

```
google::protobuf::BoolValue::BoolValue(const BoolValue & from)
```

AST · строки 1658–1658

```
1658 Инициализирует — : BoolValue(nullptr, from)
1658 Пустое тело функции.
```

<a id="sym-1894848"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1659 · function

```
google::protobuf::BoolValue::BoolValue(BoolValue && from)
```

AST · строки 1659–1660

```
1660 Инициализирует — : BoolValue(nullptr, std::move(from))
1660 Пустое тело функции.
```

<a id="sym-1894849"></a>

## google::protobuf::BoolValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1661 · function

```
BoolValue & google::protobuf::BoolValue::operator =(const BoolValue & from)
```

Границы Ctags · строки 1661–1664

```
1662 Вызывает CopyFrom(from)
1663 Возвращает *this
```

<a id="sym-1894850"></a>

## google::protobuf::BoolValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1665 · function

```
BoolValue & google::protobuf::BoolValue::operator =(BoolValue && from)
```

Границы Ctags · строки 1665–1673

```
1666 Если (this == &from)
1666   Возвращает *this
1667 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
1668   Вызывает InternalSwap(&from)
1669 Иначе
1670   Вызывает CopyFrom(from)
1672 Возвращает *this
```

<a id="sym-1894851"></a>

## google::protobuf::BoolValue::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1675 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::BoolValue::unknown_fields() const
```

Границы Ctags · строки 1675–1678

```
1677 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1894852"></a>

## google::protobuf::BoolValue::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1679 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::BoolValue::mutable_unknown_fields()
```

AST · строки 1679–1682

```
1681 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1894853"></a>

## google::protobuf::BoolValue::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1684 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::BoolValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1686

```
1685 Возвращает GetDescriptor()
```

<a id="sym-1894854"></a>

## google::protobuf::BoolValue::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1687 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::BoolValue::GetDescriptor()
```

AST · строки 1687–1689

```
1688 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1894855"></a>

## google::protobuf::BoolValue::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1690 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::BoolValue::GetReflection()
```

AST · строки 1690–1692

```
1691 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1894856"></a>

## google::protobuf::BoolValue::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1693 · function

```
const BoolValue & google::protobuf::BoolValue::default_instance()
```

Границы Ctags · строки 1693–1696

```
1694 Возвращает *reinterpret_cast<const BoolValue*>( &_BoolValue_default_instance_)
```

<a id="sym-1894857"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1698 · function

```
void google::protobuf::swap(BoolValue & a,BoolValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 1698–1698

```
1698 Вызывает a.Swap(&b)
```

<a id="sym-1894858"></a>

## google::protobuf::BoolValue::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1699 · function

```
void google::protobuf::BoolValue::Swap(BoolValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1699–1706

```
1700 Если (other == this)
1700   Завершает вызов без значения
1701 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
1702   Вызывает InternalSwap(other)
1703 Иначе
1704   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1894859"></a>

## google::protobuf::BoolValue::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1707 · function

```
void google::protobuf::BoolValue::UnsafeArenaSwap(BoolValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 1707–1711

```
1708 Если (other == this)
1708   Завершает вызов без значения
1709 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
1710 Вызывает InternalSwap(other)
```

<a id="sym-1894860"></a>

## google::protobuf::BoolValue::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1715 · function

```
BoolValue * PROTOBUF_NONNULL google::protobuf::BoolValue::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 1715–1717

```
1716 Возвращает ::google::protobuf::Message::DefaultConstruct<BoolValue>(arena)
```

<a id="sym-1894861"></a>

## google::protobuf::BoolValue::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1719 · prototype

```
void google::protobuf::BoolValue::CopyFrom(const BoolValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1662](symbols-1895.md#sym-1894849) · [строка 1670](symbols-1895.md#sym-1894850)

<a id="sym-1894862"></a>

## google::protobuf::BoolValue::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1721 · function

```
void google::protobuf::BoolValue::MergeFrom(const BoolValue & from)
```

Передаёт управление BoolValue::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 1721–1721

```
1721 Вызывает BoolValue::MergeImpl(*this, from)
```

<a id="sym-1894863"></a>

## google::protobuf::BoolValue::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1724 · prototype

```
void google::protobuf::BoolValue::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894864"></a>

## google::protobuf::BoolValue::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1728 · function

```
bool google::protobuf::BoolValue::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1728–1730

```
1729 Возвращает true
```

<a id="sym-1894865"></a>

## google::protobuf::BoolValue::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1731 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::BoolValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894866"></a>

## google::protobuf::BoolValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1734 · prototype

```
::size_t google::protobuf::BoolValue::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894867"></a>

## google::protobuf::BoolValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1735 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::BoolValue::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894868"></a>

## google::protobuf::BoolValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1740 · function

```
::size_t google::protobuf::BoolValue::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1740–1740

```
1740 Возвращает ByteSizeLong(*this)
```

<a id="sym-1894869"></a>

## google::protobuf::BoolValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1741 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::BoolValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1741–1745

```
1744 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1894870"></a>

## google::protobuf::BoolValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1747 · prototype

```
::size_t google::protobuf::BoolValue::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894868)

<a id="sym-1894871"></a>

## google::protobuf::BoolValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1748 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::BoolValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894869)

<a id="sym-1894872"></a>

## google::protobuf::BoolValue::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1752 · function

```
int google::protobuf::BoolValue::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1752–1752

```
1752 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1894873"></a>

## google::protobuf::BoolValue::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1755 · prototype

```
void google::protobuf::BoolValue::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894874"></a>

## google::protobuf::BoolValue::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1756 · prototype

```
void google::protobuf::BoolValue::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1650](symbols-1895.md#sym-1894845)

<a id="sym-1894875"></a>

## google::protobuf::BoolValue::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1757 · prototype

```
void google::protobuf::BoolValue::InternalSwap(BoolValue * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1668](symbols-1895.md#sym-1894850) · [строка 1702](symbols-1895.md#sym-1894858) · [строка 1710](symbols-1895.md#sym-1894859)

<a id="sym-1894876"></a>

## google::protobuf::BoolValue::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1761 · function

```
::absl::string_view google::protobuf::BoolValue::FullMessageName()
```

AST · строки 1761–1761

```
1761 Возвращает "google.protobuf.BoolValue"
```

<a id="sym-1894877"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1764 · prototype

```
google::protobuf::BoolValue::BoolValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894878"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1765 · prototype

```
google::protobuf::BoolValue::BoolValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const BoolValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894879"></a>

## google::protobuf::BoolValue::BoolValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1766 · function

```
google::protobuf::BoolValue::BoolValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,BoolValue && from)
```

Границы Ctags · строки 1766–1770

```
1769 Записывает в *this значение ::std::move(from)
```

<a id="sym-1894880"></a>

## google::protobuf::BoolValue::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1771 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::BoolValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894881"></a>

## google::protobuf::BoolValue::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1772 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::BoolValue::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894882"></a>

## google::protobuf::BoolValue::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1775 · prototype

```
auto google::protobuf::BoolValue::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894883"></a>

## google::protobuf::BoolValue::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1778 · prototype

```
auto google::protobuf::BoolValue::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1894884"></a>

## google::protobuf::BoolValue::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1780 · prototype

```
::google::protobuf::Metadata google::protobuf::BoolValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1894885"></a>

## google::protobuf::BoolValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1788 · prototype

```
void google::protobuf::BoolValue::clear_value()
```

[Разбор связанной реализации](symbols-1895.md#sym-1894923)

Комментарий исходника

```
bool value = 1;
```

<a id="sym-1894886"></a>

## google::protobuf::BoolValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1789 · prototype

```
bool google::protobuf::BoolValue::value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894924)

<a id="sym-1894887"></a>

## google::protobuf::BoolValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1790 · prototype

```
void google::protobuf::BoolValue::set_value(bool value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894925)

<a id="sym-1894888"></a>

## google::protobuf::BoolValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1793 · prototype

```
bool google::protobuf::BoolValue::_internal_value() const
```

[Разбор связанной реализации](symbols-1895.md#sym-1894926)

<a id="sym-1894889"></a>

## google::protobuf::BoolValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1794 · prototype

```
void google::protobuf::BoolValue::_internal_set_value(bool value)
```

[Разбор связанной реализации](symbols-1895.md#sym-1894927)

<a id="sym-1894890"></a>

## google::protobuf::BoolValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1813 · prototype

```
google::protobuf::BoolValue::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894891"></a>

## google::protobuf::BoolValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1814 · prototype

```
google::protobuf::BoolValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894892"></a>

## google::protobuf::BoolValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1817 · prototype

```
google::protobuf::BoolValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const BoolValue & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894893"></a>

## google::protobuf::DoubleValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1849 · function

```
void google::protobuf::DoubleValue::clear_value()
```

AST · строки 1849–1853

```
1850 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1851 Записывает в _impl_.value_ значение 0
1852 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894894"></a>

## google::protobuf::DoubleValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1854 · function

```
double google::protobuf::DoubleValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1854–1857

```
1856 Возвращает _internal_value()
```

<a id="sym-1894895"></a>

## google::protobuf::DoubleValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1858 · function

```
void google::protobuf::DoubleValue::set_value(double value)
```

AST · строки 1858–1862

```
1859 Вызывает _internal_set_value(value)
1860 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894896"></a>

## google::protobuf::DoubleValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1863 · function

```
double google::protobuf::DoubleValue::_internal_value() const
```

AST · строки 1863–1866

```
1864 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1865 Возвращает _impl_.value_
```

<a id="sym-1894897"></a>

## google::protobuf::DoubleValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1867 · function

```
void google::protobuf::DoubleValue::_internal_set_value(double value)
```

AST · строки 1867–1870

```
1868 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1869 Записывает в _impl_.value_ значение value
```

<a id="sym-1894898"></a>

## google::protobuf::FloatValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1877 · function

```
void google::protobuf::FloatValue::clear_value()
```

AST · строки 1877–1881

```
1878 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1879 Записывает в _impl_.value_ значение 0
1880 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894899"></a>

## google::protobuf::FloatValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1882 · function

```
float google::protobuf::FloatValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1882–1885

```
1884 Возвращает _internal_value()
```

<a id="sym-1894900"></a>

## google::protobuf::FloatValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1886 · function

```
void google::protobuf::FloatValue::set_value(float value)
```

AST · строки 1886–1890

```
1887 Вызывает _internal_set_value(value)
1888 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894901"></a>

## google::protobuf::FloatValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1891 · function

```
float google::protobuf::FloatValue::_internal_value() const
```

AST · строки 1891–1894

```
1892 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1893 Возвращает _impl_.value_
```

<a id="sym-1894902"></a>

## google::protobuf::FloatValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1895 · function

```
void google::protobuf::FloatValue::_internal_set_value(float value)
```

AST · строки 1895–1898

```
1896 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1897 Записывает в _impl_.value_ значение value
```

<a id="sym-1894903"></a>

## google::protobuf::Int64Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1905 · function

```
void google::protobuf::Int64Value::clear_value()
```

AST · строки 1905–1909

```
1906 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1907 Записывает в _impl_.value_ значение ::int64_t{0}
1908 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894904"></a>

## google::protobuf::Int64Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1910 · function

```
::int64_t google::protobuf::Int64Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1910–1913

```
1912 Возвращает _internal_value()
```

<a id="sym-1894905"></a>

## google::protobuf::Int64Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1914 · function

```
void google::protobuf::Int64Value::set_value(::int64_t value)
```

AST · строки 1914–1918

```
1915 Вызывает _internal_set_value(value)
1916 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894906"></a>

## google::protobuf::Int64Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1919 · function

```
::int64_t google::protobuf::Int64Value::_internal_value() const
```

AST · строки 1919–1922

```
1920 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1921 Возвращает _impl_.value_
```

<a id="sym-1894907"></a>

## google::protobuf::Int64Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1923 · function

```
void google::protobuf::Int64Value::_internal_set_value(::int64_t value)
```

AST · строки 1923–1926

```
1924 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1925 Записывает в _impl_.value_ значение value
```

<a id="sym-1894908"></a>

## google::protobuf::UInt64Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1933 · function

```
void google::protobuf::UInt64Value::clear_value()
```

AST · строки 1933–1937

```
1934 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1935 Записывает в _impl_.value_ значение ::uint64_t{0u}
1936 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894909"></a>

## google::protobuf::UInt64Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1938 · function

```
::uint64_t google::protobuf::UInt64Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1938–1941

```
1940 Возвращает _internal_value()
```

<a id="sym-1894910"></a>

## google::protobuf::UInt64Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1942 · function

```
void google::protobuf::UInt64Value::set_value(::uint64_t value)
```

AST · строки 1942–1946

```
1943 Вызывает _internal_set_value(value)
1944 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894911"></a>

## google::protobuf::UInt64Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1947 · function

```
::uint64_t google::protobuf::UInt64Value::_internal_value() const
```

AST · строки 1947–1950

```
1948 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1949 Возвращает _impl_.value_
```

<a id="sym-1894912"></a>

## google::protobuf::UInt64Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1951 · function

```
void google::protobuf::UInt64Value::_internal_set_value(::uint64_t value)
```

AST · строки 1951–1954

```
1952 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1953 Записывает в _impl_.value_ значение value
```

<a id="sym-1894913"></a>

## google::protobuf::Int32Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1961 · function

```
void google::protobuf::Int32Value::clear_value()
```

AST · строки 1961–1965

```
1962 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1963 Записывает в _impl_.value_ значение 0
1964 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894914"></a>

## google::protobuf::Int32Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1966 · function

```
::int32_t google::protobuf::Int32Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1966–1969

```
1968 Возвращает _internal_value()
```

<a id="sym-1894915"></a>

## google::protobuf::Int32Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1970 · function

```
void google::protobuf::Int32Value::set_value(::int32_t value)
```

AST · строки 1970–1974

```
1971 Вызывает _internal_set_value(value)
1972 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894916"></a>

## google::protobuf::Int32Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1975 · function

```
::int32_t google::protobuf::Int32Value::_internal_value() const
```

AST · строки 1975–1978

```
1976 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1977 Возвращает _impl_.value_
```

<a id="sym-1894917"></a>

## google::protobuf::Int32Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1979 · function

```
void google::protobuf::Int32Value::_internal_set_value(::int32_t value)
```

AST · строки 1979–1982

```
1980 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1981 Записывает в _impl_.value_ значение value
```

<a id="sym-1894918"></a>

## google::protobuf::UInt32Value::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1989 · function

```
void google::protobuf::UInt32Value::clear_value()
```

AST · строки 1989–1993

```
1990 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1991 Записывает в _impl_.value_ значение 0u
1992 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894919"></a>

## google::protobuf::UInt32Value::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1994 · function

```
::uint32_t google::protobuf::UInt32Value::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1994–1997

```
1996 Возвращает _internal_value()
```

<a id="sym-1894920"></a>

## google::protobuf::UInt32Value::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 1998 · function

```
void google::protobuf::UInt32Value::set_value(::uint32_t value)
```

AST · строки 1998–2002

```
1999 Вызывает _internal_set_value(value)
2000 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894921"></a>

## google::protobuf::UInt32Value::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2003 · function

```
::uint32_t google::protobuf::UInt32Value::_internal_value() const
```

AST · строки 2003–2006

```
2004 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2005 Возвращает _impl_.value_
```

<a id="sym-1894922"></a>

## google::protobuf::UInt32Value::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2007 · function

```
void google::protobuf::UInt32Value::_internal_set_value(::uint32_t value)
```

AST · строки 2007–2010

```
2008 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2009 Записывает в _impl_.value_ значение value
```

<a id="sym-1894923"></a>

## google::protobuf::BoolValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2017 · function

```
void google::protobuf::BoolValue::clear_value()
```

AST · строки 2017–2021

```
2018 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2019 Записывает в _impl_.value_ значение false
2020 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894924"></a>

## google::protobuf::BoolValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2022 · function

```
bool google::protobuf::BoolValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2022–2025

```
2024 Возвращает _internal_value()
```

<a id="sym-1894925"></a>

## google::protobuf::BoolValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2026 · function

```
void google::protobuf::BoolValue::set_value(bool value)
```

AST · строки 2026–2030

```
2027 Вызывает _internal_set_value(value)
2028 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1894926"></a>

## google::protobuf::BoolValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2031 · function

```
bool google::protobuf::BoolValue::_internal_value() const
```

AST · строки 2031–2034

```
2032 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2033 Возвращает _impl_.value_
```

<a id="sym-1894927"></a>

## google::protobuf::BoolValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2035 · function

```
void google::protobuf::BoolValue::_internal_set_value(bool value)
```

AST · строки 2035–2038

```
2036 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2037 Записывает в _impl_.value_ значение value
```

<a id="sym-1894928"></a>

## google::protobuf::StringValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2045 · function

```
void google::protobuf::StringValue::clear_value()
```

AST · строки 2045–2049

```
2046 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2047 Вызывает _impl_.value_.ClearToEmpty()
2048 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894929"></a>

## google::protobuf::StringValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2050 · function

```
const std::string & google::protobuf::StringValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2050–2054

```
2053 Возвращает _internal_value()
```

<a id="sym-1894930"></a>

## google::protobuf::StringValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2056 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::StringValue::set_value(Arg_ && arg,Args_...args)
```

AST · строки 2056–2061

```
2057 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2058 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2059 Вызывает _impl_.value_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1894931"></a>

## google::protobuf::StringValue::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2062 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::StringValue::mutable_value()
```

Границы Ctags · строки 2062–2067

```
2064 Объявляет — std::string* _s = _internal_mutable_value();
2066 Возвращает _s
```

<a id="sym-1894932"></a>

## google::protobuf::StringValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2068 · function

```
const std::string & google::protobuf::StringValue::_internal_value() const
```

Границы Ctags · строки 2068–2071

```
2069 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2070 Возвращает _impl_.value_.Get()
```

<a id="sym-1894933"></a>

## google::protobuf::StringValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2072 · function

```
void google::protobuf::StringValue::_internal_set_value(const std::string & value)
```

AST · строки 2072–2076

```
2073 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2074 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2075 Вызывает _impl_.value_.Set(value, GetArena())
```

<a id="sym-1894934"></a>

## google::protobuf::StringValue::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2077 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::StringValue::_internal_mutable_value()
```

Границы Ctags · строки 2077–2081

```
2078 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2079 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2080 Возвращает _impl_.value_.Mutable( GetArena())
```

<a id="sym-1894935"></a>

## google::protobuf::StringValue::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2082 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::StringValue::release_value()
```

Границы Ctags · строки 2082–2094

```
2083 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2085 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
2086   Возвращает nullptr
2088 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
2089 Объявляет — auto* released = _impl_.value_.Release();
2090 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
2091   Вызывает _impl_.value_.Set("", GetArena())
2093 Возвращает released
```

<a id="sym-1894936"></a>

## google::protobuf::StringValue::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2095 · function

```
void google::protobuf::StringValue::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 2095–2107

```
2096 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2097 Если (value != nullptr)
2098   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2099 Иначе
2100   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
2102 Вызывает _impl_.value_.SetAllocated(value, GetArena())
2103 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.value_.IsDefault())
2104   Вызывает _impl_.value_.Set("", GetArena())
```

<a id="sym-1894937"></a>

## google::protobuf::BytesValue::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2114 · function

```
void google::protobuf::BytesValue::clear_value()
```

AST · строки 2114–2118

```
2115 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2116 Вызывает _impl_.value_.ClearToEmpty()
2117 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1894938"></a>

## google::protobuf::BytesValue::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2119 · function

```
const std::string & google::protobuf::BytesValue::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2119–2123

```
2122 Возвращает _internal_value()
```

<a id="sym-1894939"></a>

## google::protobuf::BytesValue::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2125 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::BytesValue::set_value(Arg_ && arg,Args_...args)
```

AST · строки 2125–2130

```
2126 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2127 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2128 Вызывает _impl_.value_.SetBytes(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1894940"></a>

## google::protobuf::BytesValue::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2131 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::BytesValue::mutable_value()
```

AST · строки 2131–2136

```
2133 Объявляет — std::string* _s = _internal_mutable_value();
2135 Возвращает _s
```

<a id="sym-1894941"></a>

## google::protobuf::BytesValue::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2137 · function

```
const std::string & google::protobuf::BytesValue::_internal_value() const
```

Границы Ctags · строки 2137–2140

```
2138 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2139 Возвращает _impl_.value_.Get()
```

<a id="sym-1894942"></a>

## google::protobuf::BytesValue::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2141 · function

```
void google::protobuf::BytesValue::_internal_set_value(const std::string & value)
```

AST · строки 2141–2145

```
2142 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2143 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2144 Вызывает _impl_.value_.Set(value, GetArena())
```

<a id="sym-1894943"></a>

## google::protobuf::BytesValue::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2146 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::BytesValue::_internal_mutable_value()
```

AST · строки 2146–2150

```
2147 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2148 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2149 Возвращает _impl_.value_.Mutable( GetArena())
```

<a id="sym-1894944"></a>

## google::protobuf::BytesValue::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2151 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::BytesValue::release_value()
```

AST · строки 2151–2163

```
2152 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2154 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
2155   Возвращает nullptr
2157 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
2158 Объявляет — auto* released = _impl_.value_.Release();
2159 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
2160   Вызывает _impl_.value_.Set("", GetArena())
2162 Возвращает released
```

<a id="sym-1894945"></a>

## google::protobuf::BytesValue::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/wrappers.pb.h, строка 2164 · function

```
void google::protobuf::BytesValue::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 2164–2176

```
2165 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2166 Если (value != nullptr)
2167   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2168 Иначе
2169   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
2171 Вызывает _impl_.value_.SetAllocated(value, GetArena())
2172 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.value_.IsDefault())
2173   Вызывает _impl_.value_.Set("", GetArena())
```

<a id="sym-1894946"></a>

## upb_FieldType_CType

Source/ThirdParty/Protobuf/30.0/include/upb/base/descriptor_constants.h, строка 68 · function

```
UPB_INLINE upb_CType upb_FieldType_CType(upb_FieldType field_type)
```

AST · строки 68–92

```
69 Объявляет — static const upb_CType c_type[] = { kUpb_CType_Double, // kUpb_FieldType_Double kUpb_CType_Float, // kUpb_FieldType_Float kUpb_CType_Int64, // kUpb_FieldType_Int64 kUpb_CType_UInt64, // kUpb_FieldType_UInt64 kUpb_CType_Int32, // kUpb_FieldType_Int32 kUpb_CType_UInt64, // kUpb_FieldType_Fixed64 kUpb_CType_UInt32, // kUpb_FieldType_Fixed32 kUpb_CType_Bool, // kUpb_FieldType_Bool kUpb_CType_String, // kUpb_FieldType_String kUpb_CType_Message, // kUpb_FieldType_Group kUpb_CType_Message, // kUpb_FieldType_Message kUpb_CType_Bytes, // kUpb_FieldType_Bytes kUpb_CType_UInt32, // kUpb_FieldType_UInt32 kUpb_CType_Enum, // kUpb_FieldType_Enum kUpb_CType_Int32, // kUpb_FieldType_SFixed32 kUpb_CType_Int64, // kUpb_FieldType_SFixed64 kUpb_CType_Int32, // kUpb_FieldType_SInt32 kUpb_CType_Int64, // kUpb_FieldType_SInt64 };
91 Возвращает c_type[field_type - 1]
```

<a id="sym-1894947"></a>

## upb_FieldType_IsPackable

Source/ThirdParty/Protobuf/30.0/include/upb/base/descriptor_constants.h, строка 94 · function

```
UPB_INLINE bool upb_FieldType_IsPackable(upb_FieldType field_type)
```

AST · строки 94–103

```
96 Объявляет — const unsigned kUnpackableTypes = (1 << kUpb_FieldType_String) | (1 << kUpb_FieldType_Bytes) | (1 << kUpb_FieldType_Message) | (1 << kUpb_FieldType_Group);
102 Возвращает (1 << field_type) & ~kUnpackableTypes
```

<a id="sym-1894948"></a>

## upb_IsLittleEndian

Source/ThirdParty/Protobuf/30.0/include/upb/base/internal/endian.h, строка 20 · function

```
UPB_INLINE bool upb_IsLittleEndian(void)
```

AST · строки 20–23

```
21 Объявляет — const int x = 1;
22 Возвращает *(char*)&x == 1
```

<a id="sym-1894949"></a>

## upb_BigEndian32

Source/ThirdParty/Protobuf/30.0/include/upb/base/internal/endian.h, строка 25 · function

```
UPB_INLINE uint32_t upb_BigEndian32(uint32_t val)
```

AST · строки 25–30

```
26 Если (upb_IsLittleEndian())
26   Возвращает val
28 Возвращает ((val & 0xff) << 24) | ((val & 0xff00) << 8) | ((val & 0xff0000) >> 8) | ((val & 0xff000000) >> 24)
```

<a id="sym-1894950"></a>

## upb_BigEndian64

Source/ThirdParty/Protobuf/30.0/include/upb/base/internal/endian.h, строка 32 · function

```
UPB_INLINE uint64_t upb_BigEndian64(uint64_t val)
```

AST · строки 32–38

```
33 Если (upb_IsLittleEndian())
33   Возвращает val
35 Объявляет — const uint64_t hi = ((uint64_t)upb_BigEndian32((uint32_t)val)) << 32;
36 Объявляет — const uint64_t lo = upb_BigEndian32((uint32_t)(val >> 32));
37 Возвращает hi | lo
```

<a id="sym-1894951"></a>

## upb_Log2Ceiling

Source/ThirdParty/Protobuf/30.0/include/upb/base/internal/log2.h, строка 19 · function

```
UPB_INLINE int upb_Log2Ceiling(int x)
```

AST · строки 19–28

```
20 Если (x <= 1)
20   Возвращает 0
21 Ветка препроцессора — #ifdef __GNUC__
22   Возвращает 32 - __builtin_clz(x - 1)
23   Ветка препроцессора — #else
24     Объявляет — int lg2 = 0;
25     Цикл с условием — while ((1 << lg2) < x)
25       Операция — lg2++
26     Возвращает lg2
```

<a id="sym-1894952"></a>

## upb_RoundUpToPowerOfTwo

Source/ThirdParty/Protobuf/30.0/include/upb/base/internal/log2.h, строка 30 · function

```
UPB_INLINE int upb_RoundUpToPowerOfTwo(int x)
```

AST · строки 30–32

```
31 Возвращает 1 << upb_Log2Ceiling(x)
```

<a id="sym-1894953"></a>

## upb_Status_ErrorMessage

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 27 · prototype

```
UPB_API const char * upb_Status_ErrorMessage(const upb_Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894954"></a>

## upb_Status_IsOk

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 28 · prototype

```
UPB_API bool upb_Status_IsOk(const upb_Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894955"></a>

## upb_Status_Clear

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 31 · prototype

```
UPB_API void upb_Status_Clear(upb_Status * status)
```

Комментарий исходника

```
These are no-op if |status| is NULL.
```

<a id="sym-1894956"></a>

## upb_Status_SetErrorMessage

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 32 · prototype

```
void upb_Status_SetErrorMessage(upb_Status * status,const char * msg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1896.md#sym-1895367)

<a id="sym-1894957"></a>

## upb_Status_SetErrorFormat

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 33 · prototype

```
void upb_Status_SetErrorFormat(upb_Status * status,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894958"></a>

## upb_Status_VSetErrorFormat

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 35 · prototype

```
void upb_Status_VSetErrorFormat(upb_Status * status,const char * fmt,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894959"></a>

## upb_Status_VAppendErrorFormat

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.h, строка 37 · prototype

```
void upb_Status_VAppendErrorFormat(upb_Status * status,const char * fmt,va_list args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 32](symbols-1896.md#sym-1895367)

<a id="sym-1894960"></a>

## upb::Status::Status

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 19 · function

```
upb::Status::Status()
```

Передаёт управление upb_Status_Clear с аргументами &status_. Сам вызов записан как отдельная инструкция.

AST · строки 19–19

```
19 Вызывает upb_Status_Clear(&status_)
```

<a id="sym-1894961"></a>

## upb::Status::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 21 · function

```
upb_Status * upb::Status::ptr()
```

Применяет унарный оператор & к status_ и возвращает результат.

AST · строки 21–21

```
21 Возвращает &status_
```

<a id="sym-1894962"></a>

## upb::Status::ok

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 24 · function

```
bool upb::Status::ok() const
```

Возвращает результат upb_Status_IsOk с аргументами &status_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает upb_Status_IsOk(&status_)
```

<a id="sym-1894963"></a>

## upb::Status::error_message

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 27 · function

```
const char * upb::Status::error_message() const
```

Возвращает результат upb_Status_ErrorMessage с аргументами &status_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает upb_Status_ErrorMessage(&status_)
```

<a id="sym-1894964"></a>

## upb::Status::SetErrorMessage

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 33 · function

```
void upb::Status::SetErrorMessage(const char * msg)
```

Передаёт управление upb_Status_SetErrorMessage с аргументами &status_, msg. Сам вызов записан как отдельная инструкция.

AST · строки 33–35

```
34 Вызывает upb_Status_SetErrorMessage(&status_, msg)
```

<a id="sym-1894965"></a>

## upb::Status::SetFormattedErrorMessage

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 36 · function

```
void upb::Status::SetFormattedErrorMessage(const char * fmt,...)
```

AST · строки 36–41

```
37 Объявляет — va_list args;
38 Вызывает va_start(args, fmt)
39 Вызывает upb_Status_VSetErrorFormat(&status_, fmt, args)
40 Вызывает va_end(args)
```

<a id="sym-1894966"></a>

## upb::Status::Clear

Source/ThirdParty/Protobuf/30.0/include/upb/base/status.hpp, строка 44 · function

```
void upb::Status::Clear()
```

Передаёт управление upb_Status_Clear с аргументами &status_. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает upb_Status_Clear(&status_)
```

<a id="sym-1894967"></a>

## upb_StringView_FromDataAndSize

Source/ThirdParty/Protobuf/30.0/include/upb/base/string_view.h, строка 32 · function

```
UPB_API_INLINE upb_StringView upb_StringView_FromDataAndSize(const char * data,size_t size)
```

AST · строки 32–38

```
34 Объявляет — upb_StringView ret;
35 Записывает в ret.data значение data
36 Записывает в ret.size значение size
37 Возвращает ret
```

<a id="sym-1894968"></a>

## upb_StringView_FromString

Source/ThirdParty/Protobuf/30.0/include/upb/base/string_view.h, строка 40 · function

```
UPB_INLINE upb_StringView upb_StringView_FromString(const char * data)
```

AST · строки 40–42

```
41 Возвращает upb_StringView_FromDataAndSize(data, strlen(data))
```

<a id="sym-1894969"></a>

## upb_StringView_IsEqual

Source/ThirdParty/Protobuf/30.0/include/upb/base/string_view.h, строка 44 · function

```
UPB_INLINE bool upb_StringView_IsEqual(upb_StringView a,upb_StringView b)
```

AST · строки 44–46

```
45 Возвращает (a.size == b.size) && (!a.size || !memcmp(a.data, b.data, a.size))
```

<a id="sym-1894970"></a>

## upb_StringView_Compare

Source/ThirdParty/Protobuf/30.0/include/upb/base/string_view.h, строка 50 · function

```
UPB_INLINE int upb_StringView_Compare(upb_StringView a,upb_StringView b)
```

AST · строки 50–56

```
51 Объявляет — int result = memcmp(a.data, b.data, UPB_MIN(a.size, b.size));
52 Если (result == 0)
53   Возвращает a.size - b.size
55 Возвращает result
```

<a id="sym-1894971"></a>

## _upb_value_setval

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 48 · function

```
UPB_INLINE void _upb_value_setval(upb_value * v,uint64_t val)
```

Выполняет присваивание v->val из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в v->val значение val
```

<a id="sym-1894972"></a>

## FUNCS

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 71 · function

```
FUNCS(int32,int32,int32_t,int32_t)
```

Границы Ctags · строки 71–85

```
84 Вызывает memcpy(&val->val, &cval, sizeof(cval))
```

<a id="sym-1894973"></a>

## upb_value_setdouble

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 87 · function

```
UPB_INLINE void upb_value_setdouble(upb_value * val,double cval)
```

AST · строки 87–89

```
88 Вызывает memcpy(&val->val, &cval, sizeof(cval))
```

<a id="sym-1894974"></a>

## upb_value_float

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 91 · function

```
UPB_INLINE upb_value upb_value_float(float cval)
```

AST · строки 91–95

```
92 Объявляет — upb_value ret;
93 Вызывает upb_value_setfloat(&ret, cval)
94 Возвращает ret
```

<a id="sym-1894975"></a>

## upb_value_double

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 97 · function

```
UPB_INLINE upb_value upb_value_double(double cval)
```

AST · строки 97–101

```
98 Объявляет — upb_value ret;
99 Вызывает upb_value_setdouble(&ret, cval)
100 Возвращает ret
```

<a id="sym-1894976"></a>

## upb_tabstr

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 114 · function

```
UPB_INLINE char * upb_tabstr(upb_tabkey key,uint32_t * len)
```

AST · строки 114–118

```
115 Объявляет — char* mem = (char*)key;
116 Если (len)
116   Вызывает memcpy(len, mem, sizeof(*len))
117 Возвращает mem + sizeof(*len)
```

<a id="sym-1894977"></a>

## upb_tabstrview

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 120 · function

```
UPB_INLINE upb_StringView upb_tabstrview(upb_tabkey key)
```

AST · строки 120–126

```
121 Объявляет — upb_StringView ret;
122 Объявляет — uint32_t len;
123 Записывает в ret.data значение upb_tabstr(key, &len)
124 Записывает в ret.size значение len
125 Возвращает ret
```

<a id="sym-1894978"></a>

## upb_table_size

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 158 · function

```
UPB_INLINE size_t upb_table_size(const upb_table * t)
```

AST · строки 158–160

```
159 Возвращает t->size_lg2 ? 1 << t->size_lg2 : 0
```

<a id="sym-1894979"></a>

## upb_tabent_isempty

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 164 · function

```
UPB_INLINE bool upb_tabent_isempty(const upb_tabent * e)
```

Результат определяет оператор == для левого операнда e->key и правого операнда 0.

AST · строки 164–164

```
164 Возвращает e->key == 0
```

<a id="sym-1894980"></a>

## _upb_Hash

Source/ThirdParty/Protobuf/30.0/include/upb/hash/common.h, строка 166 · prototype

```
uint32_t _upb_Hash(const void * p,size_t n,uint64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894981"></a>

## upb_inttable_init

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 29 · prototype

```
bool upb_inttable_init(upb_inttable * table,upb_Arena * a)
```

Комментарий исходника

```
Initialize a table. If memory allocation failed, false is returned and
the table is uninitialized.
```

<a id="sym-1894982"></a>

## upb_inttable_count

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 32 · prototype

```
size_t upb_inttable_count(const upb_inttable * t)
```

Комментарий исходника

```
Returns the number of values in the table.
```

<a id="sym-1894983"></a>

## upb_inttable_insert

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 40 · prototype

```
bool upb_inttable_insert(upb_inttable * t,uintptr_t key,upb_value val,upb_Arena * a)
```

Комментарий исходника

```
Inserts the given key into the hashtable with the given value.
The key must not already exist in the hash table.
The value must not be UINTPTR_MAX.

If a table resize was required but memory allocation failed, false is
returned and the table is unchanged.
```

<a id="sym-1894984"></a>

## upb_inttable_lookup

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 45 · prototype

```
bool upb_inttable_lookup(const upb_inttable * t,uintptr_t key,upb_value * v)
```

Комментарий исходника

```
Looks up key in this table, returning "true" if the key was found.
If v is non-NULL, copies the value for this key into *v.
```

<a id="sym-1894985"></a>

## upb_inttable_remove

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 49 · prototype

```
bool upb_inttable_remove(upb_inttable * t,uintptr_t key,upb_value * val)
```

Комментарий исходника

```
Removes an item from the table. Returns true if the remove was successful,
and stores the removed item in *val if non-NULL.
```

<a id="sym-1894986"></a>

## upb_inttable_replace

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 54 · prototype

```
bool upb_inttable_replace(upb_inttable * t,uintptr_t key,upb_value val)
```

Комментарий исходника

```
Updates an existing entry in an inttable.
If the entry does not exist, returns false and does nothing.
Unlike insert/remove, this does not invalidate iterators.
```

<a id="sym-1894987"></a>

## upb_inttable_compact

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 59 · prototype

```
void upb_inttable_compact(upb_inttable * t,upb_Arena * a)
```

Комментарий исходника

```
Optimizes the table for the current set of entries, for both memory use and
lookup time. Client should call this after all entries have been inserted;
inserting more entries is legal, but will likely require a table resize.
```

<a id="sym-1894988"></a>

## upb_inttable_next

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 72 · prototype

```
bool upb_inttable_next(const upb_inttable * t,uintptr_t * key,upb_value * val,intptr_t * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894989"></a>

## upb_inttable_removeiter

Source/ThirdParty/Protobuf/30.0/include/upb/hash/int_table.h, строка 74 · prototype

```
void upb_inttable_removeiter(upb_inttable * t,intptr_t * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1894990"></a>

## upb_strtable_init

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 26 · prototype

```
bool upb_strtable_init(upb_strtable * table,size_t expected_size,upb_Arena * a)
```

Комментарий исходника

```
Initialize a table. If memory allocation failed, false is returned and
the table is uninitialized.
```

<a id="sym-1894991"></a>

## upb_strtable_count

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 29 · function

```
UPB_INLINE size_t upb_strtable_count(const upb_strtable * t)
```

AST · строки 29–31

```
30 Возвращает t->t.count
```

<a id="sym-1894992"></a>

## upb_strtable_clear

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 33 · prototype

```
void upb_strtable_clear(upb_strtable * t)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 110](symbols-1896.md#sym-1895275)

<a id="sym-1894993"></a>

## upb_strtable_insert

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 41 · prototype

```
bool upb_strtable_insert(upb_strtable * t,const char * key,size_t len,upb_value val,upb_Arena * a)
```

Комментарий исходника

```
Protocol Buffers - Google's data interchange format
Copyright 2023 Google LLC.  All rights reserved.

Use of this source code is governed by a BSD-style
license that can be found in the LICENSE file or at
https://developers.google.com/open-source/licenses/bsd

#ifndef UPB_HASH_STR_TABLE_H_
#define UPB_HASH_STR_TABLE_H_

#include "upb/hash/common.h"

Must be last.
#include "upb/port/def.inc"

typedef struct {
upb_table t;
} upb_strtable;

#ifdef __cplusplus
extern "C" {
#endif

Initialize a table. If memory allocation failed, false is returned and
the table is uninitialized.
bool upb_strtable_init(upb_strtable* table, size_t expected_size, upb_Arena* a);

Returns the number of values in the table.
UPB_INLINE size_t upb_strtable_count(const upb_strtable* t) {
return t->t.count;
}

void upb_strtable_clear(upb_strtable* t);

Inserts the given key into the hashtable with the given value.
The key must not already exist in the hash table. The key is not required
to be NULL-terminated, and the table will make an internal copy of the key.

If a table resize was required but memory allocation failed, false is
returned and the table is unchanged. */
```

<a id="sym-1894994"></a>

## upb_strtable_lookup2

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 46 · prototype

```
bool upb_strtable_lookup2(const upb_strtable * t,const char * key,size_t len,upb_value * v)
```

Комментарий исходника

```
Looks up key in this table, returning "true" if the key was found.
If v is non-NULL, copies the value for this key into *v.
```

<a id="sym-1894995"></a>

## upb_strtable_lookup

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 50 · function

```
UPB_INLINE bool upb_strtable_lookup(const upb_strtable * t,const char * key,upb_value * v)
```

AST · строки 50–53

```
52 Возвращает upb_strtable_lookup2(t, key, strlen(key), v)
```

<a id="sym-1894996"></a>

## upb_strtable_remove2

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 57 · prototype

```
bool upb_strtable_remove2(upb_strtable * t,const char * key,size_t len,upb_value * val)
```

Комментарий исходника

```
Removes an item from the table. Returns true if the remove was successful,
and stores the removed item in *val if non-NULL.
```

<a id="sym-1894997"></a>

## upb_strtable_remove

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 60 · function

```
UPB_INLINE bool upb_strtable_remove(upb_strtable * t,const char * key,upb_value * v)
```

AST · строки 60–63

```
62 Возвращает upb_strtable_remove2(t, key, strlen(key), v)
```

<a id="sym-1894998"></a>

## upb_strtable_resize

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 66 · prototype

```
bool upb_strtable_resize(upb_strtable * t,size_t size_lg2,upb_Arena * a)
```

Комментарий исходника

```
Exposed for testing only.
```

<a id="sym-1894999"></a>

## upb_strtable_next2

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 80 · prototype

```
bool upb_strtable_next2(const upb_strtable * t,upb_StringView * key,upb_value * val,intptr_t * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895000"></a>

## upb_strtable_removeiter

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 82 · prototype

```
void upb_strtable_removeiter(upb_strtable * t,intptr_t * iter)
```

Реализация для этой записи пока не установлена.

