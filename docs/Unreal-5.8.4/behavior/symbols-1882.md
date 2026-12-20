# Записи 1881001–1882000

[По модулям](README.md) · [Предыдущий том](symbols-1881.md) · [Следующий том](symbols-1883.md)

<a id="sym-1881001"></a>

## pb::JavaFeatures::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 136 · function

```
JavaFeatures & pb::JavaFeatures::operator =(JavaFeatures && from)
```

Границы Ctags · строки 136–144

```
137 Если (this == &from)
137   Возвращает *this
138 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
139   Вызывает InternalSwap(&from)
140 Иначе
141   Вызывает CopyFrom(from)
143 Возвращает *this
```

<a id="sym-1881002"></a>

## pb::JavaFeatures::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 146 · function

```
const::google::protobuf::UnknownFieldSet & pb::JavaFeatures::unknown_fields() const
```

Границы Ctags · строки 146–149

```
148 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1881003"></a>

## pb::JavaFeatures::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 150 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL pb::JavaFeatures::mutable_unknown_fields()
```

AST · строки 150–153

```
152 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1881004"></a>

## pb::JavaFeatures::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 155 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL pb::JavaFeatures::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает GetDescriptor()
```

<a id="sym-1881005"></a>

## pb::JavaFeatures::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 158 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL pb::JavaFeatures::GetDescriptor()
```

AST · строки 158–160

```
159 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1881006"></a>

## pb::JavaFeatures::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 161 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL pb::JavaFeatures::GetReflection()
```

AST · строки 161–163

```
162 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1881007"></a>

## pb::JavaFeatures::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 164 · function

```
const JavaFeatures & pb::JavaFeatures::default_instance()
```

Границы Ctags · строки 164–167

```
165 Возвращает *reinterpret_cast<const JavaFeatures*>( &_JavaFeatures_default_instance_)
```

<a id="sym-1881008"></a>

## pb::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 169 · function

```
void pb::swap(JavaFeatures & a,JavaFeatures & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает a.Swap(&b)
```

<a id="sym-1881009"></a>

## pb::JavaFeatures::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 170 · function

```
void pb::JavaFeatures::Swap(JavaFeatures * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 170–177

```
171 Если (other == this)
171   Завершает вызов без значения
172 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
173   Вызывает InternalSwap(other)
174 Иначе
175   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1881010"></a>

## pb::JavaFeatures::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 178 · function

```
void pb::JavaFeatures::UnsafeArenaSwap(JavaFeatures * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 178–182

```
179 Если (other == this)
179   Завершает вызов без значения
180 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
181 Вызывает InternalSwap(other)
```

<a id="sym-1881011"></a>

## pb::JavaFeatures::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 186 · function

```
JavaFeatures * PROTOBUF_NONNULL pb::JavaFeatures::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 186–188

```
187 Возвращает ::google::protobuf::Message::DefaultConstruct<JavaFeatures>(arena)
```

<a id="sym-1881012"></a>

## pb::JavaFeatures::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 190 · prototype

```
void pb::JavaFeatures::CopyFrom(const JavaFeatures & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 133](symbols-1881.md#sym-1881000) · [строка 141](symbols-1882.md#sym-1881001)

<a id="sym-1881013"></a>

## pb::JavaFeatures::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 192 · function

```
void pb::JavaFeatures::MergeFrom(const JavaFeatures & from)
```

Передаёт управление JavaFeatures::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает JavaFeatures::MergeImpl(*this, from)
```

<a id="sym-1881014"></a>

## pb::JavaFeatures::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 195 · prototype

```
void pb::JavaFeatures::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881015"></a>

## pb::JavaFeatures::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 199 · function

```
bool pb::JavaFeatures::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–201

```
200 Возвращает true
```

<a id="sym-1881016"></a>

## pb::JavaFeatures::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 202 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void pb::JavaFeatures::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881017"></a>

## pb::JavaFeatures::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 205 · prototype

```
::size_t pb::JavaFeatures::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881018"></a>

## pb::JavaFeatures::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 206 · prototype

```
::uint8_t * PROTOBUF_NONNULL pb::JavaFeatures::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881019"></a>

## pb::JavaFeatures::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 211 · function

```
::size_t pb::JavaFeatures::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает ByteSizeLong(*this)
```

<a id="sym-1881020"></a>

## pb::JavaFeatures::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 212 · function

```
::uint8_t * PROTOBUF_NONNULL pb::JavaFeatures::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–216

```
215 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1881021"></a>

## pb::JavaFeatures::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 218 · prototype

```
::size_t pb::JavaFeatures::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881019)

<a id="sym-1881022"></a>

## pb::JavaFeatures::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 219 · prototype

```
::uint8_t * PROTOBUF_NONNULL pb::JavaFeatures::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881020)

<a id="sym-1881023"></a>

## pb::JavaFeatures::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 223 · function

```
int pb::JavaFeatures::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1881024"></a>

## pb::JavaFeatures::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 226 · prototype

```
void pb::JavaFeatures::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881025"></a>

## pb::JavaFeatures::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 227 · prototype

```
void pb::JavaFeatures::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-1881.md#sym-1880996)

<a id="sym-1881026"></a>

## pb::JavaFeatures::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 228 · prototype

```
void pb::JavaFeatures::InternalSwap(JavaFeatures * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 139](symbols-1882.md#sym-1881001) · [строка 173](symbols-1882.md#sym-1881009) · [строка 181](symbols-1882.md#sym-1881010)

<a id="sym-1881027"></a>

## pb::JavaFeatures::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 232 · function

```
::absl::string_view pb::JavaFeatures::FullMessageName()
```

AST · строки 232–232

```
232 Возвращает "pb.JavaFeatures"
```

<a id="sym-1881028"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 235 · prototype

```
pb::JavaFeatures::JavaFeatures(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881029"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 236 · prototype

```
pb::JavaFeatures::JavaFeatures(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const JavaFeatures & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881030"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 237 · function

```
pb::JavaFeatures::JavaFeatures(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,JavaFeatures && from)
```

Границы Ctags · строки 237–241

```
240 Записывает в *this значение ::std::move(from)
```

<a id="sym-1881031"></a>

## pb::JavaFeatures::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 242 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL pb::JavaFeatures::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881032"></a>

## pb::JavaFeatures::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 243 · prototype

```
void * PROTOBUF_NONNULL pb::JavaFeatures::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881033"></a>

## pb::JavaFeatures::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 246 · prototype

```
auto pb::JavaFeatures::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881034"></a>

## pb::JavaFeatures::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 249 · prototype

```
auto pb::JavaFeatures::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881035"></a>

## pb::JavaFeatures::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 251 · prototype

```
::google::protobuf::Metadata pb::JavaFeatures::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881036"></a>

## pb::JavaFeatures::Utf8Validation_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 257 · function

```
bool pb::JavaFeatures::Utf8Validation_IsValid(int value)
```

Возвращает результат JavaFeatures_Utf8Validation_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает JavaFeatures_Utf8Validation_IsValid(value)
```

<a id="sym-1881037"></a>

## pb::JavaFeatures::Utf8Validation_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 263 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL pb::JavaFeatures::Utf8Validation_descriptor()
```

Возвращает результат JavaFeatures_Utf8Validation_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает JavaFeatures_Utf8Validation_descriptor()
```

<a id="sym-1881038"></a>

## pb::JavaFeatures::Utf8Validation_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 267 · function

```
const std::string & pb::JavaFeatures::Utf8Validation_Name(T value)
```

Возвращает результат JavaFeatures_Utf8Validation_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–269

```
268 Возвращает JavaFeatures_Utf8Validation_Name(value)
```

<a id="sym-1881039"></a>

## pb::JavaFeatures::Utf8Validation_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 270 · function

```
bool pb::JavaFeatures::Utf8Validation_Parse(absl::string_view name,Utf8Validation * PROTOBUF_NONNULL value)
```

Возвращает результат JavaFeatures_Utf8Validation_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает JavaFeatures_Utf8Validation_Parse(name, value)
```

<a id="sym-1881040"></a>

## pb::JavaFeatures::has_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 282 · prototype

```
bool pb::JavaFeatures::has_utf8_validation() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881067)

Комментарий исходника

```
optional .pb.JavaFeatures.Utf8Validation utf8_validation = 2 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1881041"></a>

## pb::JavaFeatures::clear_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 283 · prototype

```
void pb::JavaFeatures::clear_utf8_validation()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881068)

<a id="sym-1881042"></a>

## pb::JavaFeatures::utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 284 · prototype

```
::pb::JavaFeatures_Utf8Validation pb::JavaFeatures::utf8_validation() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881069)

<a id="sym-1881043"></a>

## pb::JavaFeatures::set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 285 · prototype

```
void pb::JavaFeatures::set_utf8_validation(::pb::JavaFeatures_Utf8Validation value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881070)

<a id="sym-1881044"></a>

## pb::JavaFeatures::_internal_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 288 · prototype

```
::pb::JavaFeatures_Utf8Validation pb::JavaFeatures::_internal_utf8_validation() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881071)

<a id="sym-1881045"></a>

## pb::JavaFeatures::_internal_set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 289 · prototype

```
void pb::JavaFeatures::_internal_set_utf8_validation(::pb::JavaFeatures_Utf8Validation value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881072)

<a id="sym-1881046"></a>

## pb::JavaFeatures::has_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 293 · prototype

```
bool pb::JavaFeatures::has_legacy_closed_enum() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881061)

Комментарий исходника

```
optional bool legacy_closed_enum = 1 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1881047"></a>

## pb::JavaFeatures::clear_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 294 · prototype

```
void pb::JavaFeatures::clear_legacy_closed_enum()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881062)

<a id="sym-1881048"></a>

## pb::JavaFeatures::legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 295 · prototype

```
bool pb::JavaFeatures::legacy_closed_enum() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881063)

<a id="sym-1881049"></a>

## pb::JavaFeatures::set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 296 · prototype

```
void pb::JavaFeatures::set_legacy_closed_enum(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881064)

<a id="sym-1881050"></a>

## pb::JavaFeatures::_internal_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 299 · prototype

```
bool pb::JavaFeatures::_internal_legacy_closed_enum() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881065)

<a id="sym-1881051"></a>

## pb::JavaFeatures::_internal_set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 300 · prototype

```
void pb::JavaFeatures::_internal_set_legacy_closed_enum(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881066)

<a id="sym-1881052"></a>

## pb::JavaFeatures::has_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 304 · prototype

```
bool pb::JavaFeatures::has_use_old_outer_classname_default() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881073)

Комментарий исходника

```
optional bool use_old_outer_classname_default = 4 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1881053"></a>

## pb::JavaFeatures::clear_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 305 · prototype

```
void pb::JavaFeatures::clear_use_old_outer_classname_default()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881074)

<a id="sym-1881054"></a>

## pb::JavaFeatures::use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 306 · prototype

```
bool pb::JavaFeatures::use_old_outer_classname_default() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881075)

<a id="sym-1881055"></a>

## pb::JavaFeatures::set_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 307 · prototype

```
void pb::JavaFeatures::set_use_old_outer_classname_default(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881076)

<a id="sym-1881056"></a>

## pb::JavaFeatures::_internal_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 310 · prototype

```
bool pb::JavaFeatures::_internal_use_old_outer_classname_default() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881077)

<a id="sym-1881057"></a>

## pb::JavaFeatures::_internal_set_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 311 · prototype

```
void pb::JavaFeatures::_internal_set_use_old_outer_classname_default(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881078)

<a id="sym-1881058"></a>

## pb::JavaFeatures::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 330 · prototype

```
pb::JavaFeatures::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881059"></a>

## pb::JavaFeatures::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 331 · prototype

```
pb::JavaFeatures::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881060"></a>

## pb::JavaFeatures::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 334 · prototype

```
pb::JavaFeatures::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const JavaFeatures & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881061"></a>

## pb::JavaFeatures::has_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 373 · function

```
bool pb::JavaFeatures::has_legacy_closed_enum() const
```

AST · строки 373–376

```
374 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
375 Возвращает value
```

<a id="sym-1881062"></a>

## pb::JavaFeatures::clear_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 377 · function

```
void pb::JavaFeatures::clear_legacy_closed_enum()
```

AST · строки 377–381

```
378 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
379 Записывает в _impl_.legacy_closed_enum_ значение false
380 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881063"></a>

## pb::JavaFeatures::legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 382 · function

```
bool pb::JavaFeatures::legacy_closed_enum() const
```

Возвращает результат _internal_legacy_closed_enum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает _internal_legacy_closed_enum()
```

<a id="sym-1881064"></a>

## pb::JavaFeatures::set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 386 · function

```
void pb::JavaFeatures::set_legacy_closed_enum(bool value)
```

AST · строки 386–390

```
387 Вызывает _internal_set_legacy_closed_enum(value)
388 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1881065"></a>

## pb::JavaFeatures::_internal_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 391 · function

```
bool pb::JavaFeatures::_internal_legacy_closed_enum() const
```

AST · строки 391–394

```
392 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
393 Возвращает _impl_.legacy_closed_enum_
```

<a id="sym-1881066"></a>

## pb::JavaFeatures::_internal_set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 395 · function

```
void pb::JavaFeatures::_internal_set_legacy_closed_enum(bool value)
```

AST · строки 395–398

```
396 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
397 Записывает в _impl_.legacy_closed_enum_ значение value
```

<a id="sym-1881067"></a>

## pb::JavaFeatures::has_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 401 · function

```
bool pb::JavaFeatures::has_utf8_validation() const
```

AST · строки 401–404

```
402 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
403 Возвращает value
```

<a id="sym-1881068"></a>

## pb::JavaFeatures::clear_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 405 · function

```
void pb::JavaFeatures::clear_utf8_validation()
```

AST · строки 405–409

```
406 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
407 Записывает в _impl_.utf8_validation_ значение 0
408 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1881069"></a>

## pb::JavaFeatures::utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 410 · function

```
::pb::JavaFeatures_Utf8Validation pb::JavaFeatures::utf8_validation() const
```

Возвращает результат _internal_utf8_validation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает _internal_utf8_validation()
```

<a id="sym-1881070"></a>

## pb::JavaFeatures::set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 414 · function

```
void pb::JavaFeatures::set_utf8_validation(::pb::JavaFeatures_Utf8Validation value)
```

AST · строки 414–418

```
415 Вызывает _internal_set_utf8_validation(value)
416 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1881071"></a>

## pb::JavaFeatures::_internal_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 419 · function

```
::pb::JavaFeatures_Utf8Validation pb::JavaFeatures::_internal_utf8_validation() const
```

AST · строки 419–422

```
420 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
421 Возвращает static_cast<::pb::JavaFeatures_Utf8Validation>(_impl_.utf8_validation_)
```

<a id="sym-1881072"></a>

## pb::JavaFeatures::_internal_set_utf8_validation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 423 · function

```
void pb::JavaFeatures::_internal_set_utf8_validation(::pb::JavaFeatures_Utf8Validation value)
```

AST · строки 423–429

```
424 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
426 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::pb::JavaFeatures_Utf8Validation_internal_data_))
428 Записывает в _impl_.utf8_validation_ значение value
```

<a id="sym-1881073"></a>

## pb::JavaFeatures::has_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 432 · function

```
bool pb::JavaFeatures::has_use_old_outer_classname_default() const
```

AST · строки 432–435

```
433 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
434 Возвращает value
```

<a id="sym-1881074"></a>

## pb::JavaFeatures::clear_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 436 · function

```
void pb::JavaFeatures::clear_use_old_outer_classname_default()
```

AST · строки 436–440

```
437 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
438 Записывает в _impl_.use_old_outer_classname_default_ значение false
439 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1881075"></a>

## pb::JavaFeatures::use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 441 · function

```
bool pb::JavaFeatures::use_old_outer_classname_default() const
```

Возвращает результат _internal_use_old_outer_classname_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает _internal_use_old_outer_classname_default()
```

<a id="sym-1881076"></a>

## pb::JavaFeatures::set_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 445 · function

```
void pb::JavaFeatures::set_use_old_outer_classname_default(bool value)
```

AST · строки 445–449

```
446 Вызывает _internal_set_use_old_outer_classname_default(value)
447 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1881077"></a>

## pb::JavaFeatures::_internal_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 450 · function

```
bool pb::JavaFeatures::_internal_use_old_outer_classname_default() const
```

AST · строки 450–453

```
451 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
452 Возвращает _impl_.use_old_outer_classname_default_
```

<a id="sym-1881078"></a>

## pb::JavaFeatures::_internal_set_use_old_outer_classname_default

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 454 · function

```
void pb::JavaFeatures::_internal_set_use_old_outer_classname_default(bool value)
```

AST · строки 454–457

```
455 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
456 Записывает в _impl_.use_old_outer_classname_default_ значение value
```

<a id="sym-1881079"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 473 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 473–475

```
474 Возвращает ::pb::JavaFeatures_Utf8Validation_descriptor()
```

<a id="sym-1881080"></a>

## google::protobuf::compiler::java::ClassNameResolver::ClassNameResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 39 · function

```
google::protobuf::compiler::java::ClassNameResolver::ClassNameResolver(const Options & options={})
```

AST · строки 39–39

```
39 Инициализирует — : options_(options)
39 Пустое тело функции.
```

<a id="sym-1881081"></a>

## google::protobuf::compiler::java::ClassNameResolver::~ClassNameResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 40 · prototype

```
google::protobuf::compiler::java::ClassNameResolver::~ClassNameResolver()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1881082"></a>

## google::protobuf::compiler::java::ClassNameResolver::ClassNameResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 42 · prototype

```
google::protobuf::compiler::java::ClassNameResolver::ClassNameResolver(const ClassNameResolver &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1881083"></a>

## google::protobuf::compiler::java::ClassNameResolver::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 43 · prototype

```
ClassNameResolver & google::protobuf::compiler::java::ClassNameResolver::operator =(const ClassNameResolver &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1881084"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetFileClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 46 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetFileClassName(const FileDescriptor * file,bool immutable)
```

Комментарий исходника

```
Gets the unqualified outer class name for the file.
```

<a id="sym-1881085"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetFileClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 47 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetFileClassName(const FileDescriptor * file,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881086"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetFileImmutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 50 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetFileImmutableClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the unqualified immutable outer class name of a file.
```

<a id="sym-1881087"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetFileDefaultImmutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 53 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetFileDefaultImmutableClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the unqualified default immutable outer class name of a file
(converted from the proto file's name).
```

<a id="sym-1881088"></a>

## google::protobuf::compiler::java::ClassNameResolver::HasConflictingClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 57 · prototype

```
bool google::protobuf::compiler::java::ClassNameResolver::HasConflictingClassName(const FileDescriptor * file,absl::string_view classname,NameEquality equality_mode)
```

Комментарий исходника

```
Check whether there is any type defined in the proto file that has
the given class name.
```

<a id="sym-1881089"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetDescriptorClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 65 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetDescriptorClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the name of the outer class that holds descriptor information.
Descriptors are shared between immutable messages and mutable messages.
Since both of them are generated optionally, the descriptors need to be
put in another common place.
```

<a id="sym-1881090"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 68 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const Descriptor * descriptor,bool immutable)
```

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

Комментарий исходника

```
Gets the fully-qualified class name corresponding to the given descriptor.
```

<a id="sym-1881091"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 69 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const Descriptor * descriptor,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881092"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 71 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const EnumDescriptor * descriptor,bool immutable)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881093"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 72 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const EnumDescriptor * descriptor,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881094"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 74 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const ServiceDescriptor * descriptor,bool immutable)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881095"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 75 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const ServiceDescriptor * descriptor,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881096"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 77 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const FileDescriptor * descriptor,bool immutable)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881097"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 78 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassName(const FileDescriptor * descriptor,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1882.md#sym-1881098) · [строка 87](symbols-1882.md#sym-1881099)

<a id="sym-1881098"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetImmutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 82 · function

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetImmutableClassName(const DescriptorType * descriptor)
```

Возвращает результат GetClassName с аргументами descriptor, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает GetClassName(descriptor, true)
```

<a id="sym-1881099"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetMutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 86 · function

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetMutableClassName(const DescriptorType * descriptor)
```

Возвращает результат GetClassName с аргументами descriptor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает GetClassName(descriptor, false)
```

<a id="sym-1881100"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetExtensionIdentifierName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 91 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetExtensionIdentifierName(const FieldDescriptor * descriptor,bool immutable)
```

Комментарий исходника

```
Gets the fully qualified name of an extension identifier.
```

<a id="sym-1881101"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetExtensionIdentifierName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 93 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetExtensionIdentifierName(const FieldDescriptor * descriptor,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881102"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaImmutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 100 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaImmutableClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Gets the fully qualified name for generated classes in Java convention.
Nested classes will be separated using '$' instead of '.'
For example:
com.package.OuterClass$OuterMessage$InnerMessage
```

<a id="sym-1881103"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaImmutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 101 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaImmutableClassName(const EnumDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881104"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaImmutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 102 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaImmutableClassName(const ServiceDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881105"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetKotlinFactoryName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 103 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetKotlinFactoryName(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881106"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetKotlinExtensionsClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 104 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetKotlinExtensionsClassName(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881107"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetKotlinExtensionsClassNameEscaped

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 105 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetKotlinExtensionsClassNameEscaped(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881108"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaMutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 106 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaMutableClassName(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881109"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaMutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 107 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaMutableClassName(const EnumDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881110"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaMutableClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 108 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaMutableClassName(const ServiceDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881111"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetDowngradedFileClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 110 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetDowngradedFileClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the outer class and the actual class for downgraded mutable messages.
```

<a id="sym-1881112"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetDowngradedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 111 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetDowngradedClassName(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881113"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassFullName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 115 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassFullName(absl::string_view name_without_package,const FileDescriptor * file,bool immutable,bool is_own_file)
```

Комментарий исходника

```
Get the full name of a Java class by prepending the Java package name
or outer class name.
```

<a id="sym-1881114"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetClassFullName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 118 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetClassFullName(absl::string_view name_without_package,const FileDescriptor * file,bool immutable,bool is_own_file,bool kotlin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881115"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaClassFullName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 126 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaClassFullName(absl::string_view name_without_package,const FileDescriptor * file,bool immutable)
```

Комментарий исходника

```
Get the Java Class style full name of a message.
```

<a id="sym-1881116"></a>

## google::protobuf::compiler::java::ClassNameResolver::GetJavaClassFullName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/name_resolver.h, строка 128 · prototype

```
std::string google::protobuf::compiler::java::ClassNameResolver::GetJavaClassFullName(absl::string_view name_without_package,const FileDescriptor * file,bool immutable,bool kotlin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881117"></a>

## google::protobuf::compiler::java::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 44 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::ClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-1881118"></a>

## google::protobuf::compiler::java::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 51 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::ClassName(const EnumDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-1881119"></a>

## google::protobuf::compiler::java::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 58 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::ClassName(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-1881120"></a>

## google::protobuf::compiler::java::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 65 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::ClassName(const ServiceDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified Java class name.
```

<a id="sym-1881121"></a>

## google::protobuf::compiler::java::FileJavaPackage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 72 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::FileJavaPackage(const FileDescriptor * descriptor,Options options={})
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
Java package name.
```

<a id="sym-1881122"></a>

## google::protobuf::compiler::java::JavaPackageDirectory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 80 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::JavaPackageDirectory(const FileDescriptor * file)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
Java package directory.
```

<a id="sym-1881123"></a>

## google::protobuf::compiler::java::FileClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 87 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::FileClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The unqualified Java class name.
```

<a id="sym-1881124"></a>

## google::protobuf::compiler::java::CapitalizedFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 93 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::CapitalizedFieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Requires:
descriptor != NULL
Returns:
Capitalized camel case field name.
```

<a id="sym-1881125"></a>

## google::protobuf::compiler::java::CapitalizedOneofName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 99 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::CapitalizedOneofName(const OneofDescriptor * oneof)
```

Комментарий исходника

```
Requires:
descriptor != NULL
Returns:
Capitalized camel case oneof name.
```

<a id="sym-1881126"></a>

## google::protobuf::compiler::java::UnderscoresToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 104 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::UnderscoresToCamelCase(absl::string_view input,bool cap_next_letter)
```

Комментарий исходника

```
Returns:
Converts a name to camel-case. If cap_first_letter is true, capitalize the
first letter.
```

<a id="sym-1881127"></a>

## google::protobuf::compiler::java::UnderscoresToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 111 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::UnderscoresToCamelCase(const FieldDescriptor * field)
```

Комментарий исходника

```
Requires:
field != NULL
Returns:
Converts the field's name to camel-case, e.g. "foo_bar_baz" becomes
"fooBarBaz" or "FooBarBaz", respectively.
```

<a id="sym-1881128"></a>

## google::protobuf::compiler::java::UnderscoresToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 118 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::UnderscoresToCamelCase(const MethodDescriptor * method)
```

Комментарий исходника

```
Requires:
method != NULL
Returns:
Similar, but for method names.  (Typically, this merely has the effect
of lower-casing the first letter of the name.)
```

<a id="sym-1881129"></a>

## google::protobuf::compiler::java::UnderscoresToCamelCaseCheckReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 125 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::UnderscoresToCamelCaseCheckReserved(const FieldDescriptor * field)
```

Комментарий исходника

```
Requires:
field != NULL
Returns:
Same as UnderscoresToCamelCase, but checks for reserved keywords
```

<a id="sym-1881130"></a>

## google::protobuf::compiler::java::UnderscoresToCapitalizedCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/names.h, строка 132 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::UnderscoresToCapitalizedCamelCase(const FieldDescriptor * field)
```

Комментарий исходника

```
Requires:
field != NULL
Returns:
Same as UnderscoresToCamelCase, but capitalizes the first letter
```

<a id="sym-1881131"></a>

## google::protobuf::compiler::java::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/options.h, строка 22 · function

```
google::protobuf::compiler::java::Options::Options()
```

AST · строки 22–29

```
23 Инициализирует — : generate_immutable_code(false), generate_mutable_code(false), generate_shared_code(false), enforce_lite(false), annotate_code(false), strip_nonfunctional_codegen(false), jvm_dsl(true)
29 Пустое тело функции.
```

<a id="sym-1881132"></a>

## google::protobuf::compiler::objectivec::LineConsumer::LineConsumer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/line_consumer.h, строка 30 · prototype

```
google::protobuf::compiler::objectivec::LineConsumer::LineConsumer()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1881133"></a>

## google::protobuf::compiler::objectivec::LineConsumer::~LineConsumer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/line_consumer.h, строка 31 · prototype

```
google::protobuf::compiler::objectivec::LineConsumer::~LineConsumer()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1881134"></a>

## google::protobuf::compiler::objectivec::LineConsumer::ConsumeLine

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/line_consumer.h, строка 32 · prototype

```
bool google::protobuf::compiler::objectivec::LineConsumer::ConsumeLine(absl::string_view line,std::string * out_error)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1881135"></a>

## google::protobuf::compiler::objectivec::ParseSimpleFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/line_consumer.h, строка 35 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::ParseSimpleFile(absl::string_view path,LineConsumer * line_consumer,std::string * out_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881136"></a>

## google::protobuf::compiler::objectivec::ParseSimpleStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/line_consumer.h, строка 39 · prototype

```
bool PROTOC_EXPORT google::protobuf::compiler::objectivec::ParseSimpleStream(io::ZeroCopyInputStream & input_stream,absl::string_view stream_name,LineConsumer * line_consumer,std::string * out_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881137"></a>

## google::protobuf::compiler::objectivec::GetPackageToPrefixMappingsPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 28 · prototype

```
PROTOC_EXPORT absl::string_view google::protobuf::compiler::objectivec::GetPackageToPrefixMappingsPath()
```

Комментарий исходника

```
Get/Set the path to a file to load for objc class prefix lookups.
```

<a id="sym-1881138"></a>

## google::protobuf::compiler::objectivec::SetPackageToPrefixMappingsPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 29 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::objectivec::SetPackageToPrefixMappingsPath(absl::string_view file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881139"></a>

## google::protobuf::compiler::objectivec::UseProtoPackageAsDefaultPrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 34 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::UseProtoPackageAsDefaultPrefix()
```

Комментарий исходника

```
Get/Set if the proto package should be used to make the default prefix for
symbols. This will then impact most of the type naming apis below. It is done
as a global to not break any other generator reusing the methods since they
are exported.
```

<a id="sym-1881140"></a>

## google::protobuf::compiler::objectivec::SetUseProtoPackageAsDefaultPrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 35 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::objectivec::SetUseProtoPackageAsDefaultPrefix(bool on_or_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881141"></a>

## google::protobuf::compiler::objectivec::GetProtoPackagePrefixExceptionList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 39 · prototype

```
PROTOC_EXPORT absl::string_view google::protobuf::compiler::objectivec::GetProtoPackagePrefixExceptionList()
```

Комментарий исходника

```
Get/Set the path to a file to load as exceptions when
`UseProtoPackageAsDefaultPrefix()` is `true`. An empty string means there
should be no exceptions.
```

<a id="sym-1881142"></a>

## google::protobuf::compiler::objectivec::SetProtoPackagePrefixExceptionList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 40 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::objectivec::SetProtoPackagePrefixExceptionList(absl::string_view file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881143"></a>

## google::protobuf::compiler::objectivec::GetForcedPackagePrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 44 · prototype

```
PROTOC_EXPORT absl::string_view google::protobuf::compiler::objectivec::GetForcedPackagePrefix()
```

Комментарий исходника

```
Get/Set a prefix to add before the prefix generated from the package name.
This is only used when UseProtoPackageAsDefaultPrefix() is True.
```

<a id="sym-1881144"></a>

## google::protobuf::compiler::objectivec::SetForcedPackagePrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 45 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::objectivec::SetForcedPackagePrefix(absl::string_view prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881145"></a>

## google::protobuf::compiler::objectivec::IsRetainedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 49 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::IsRetainedName(absl::string_view name)
```

Комментарий исходника

```
Returns true if the name requires a ns_returns_not_retained attribute applied
to it.
```

<a id="sym-1881146"></a>

## google::protobuf::compiler::objectivec::IsInitName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 53 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::IsInitName(absl::string_view name)
```

Комментарий исходника

```
Returns true if the name starts with "init" and will need to have special
handling under ARC.
```

<a id="sym-1881147"></a>

## google::protobuf::compiler::objectivec::IsCreateName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 57 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::IsCreateName(absl::string_view name)
```

Комментарий исходника

```
Returns true if the name requires a cf_returns_not_retained attribute applied
to it.
```

<a id="sym-1881148"></a>

## google::protobuf::compiler::objectivec::FileClassPrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 60 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FileClassPrefix(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the objc_class_prefix or the prefix made from the proto package.
```

<a id="sym-1881149"></a>

## google::protobuf::compiler::objectivec::FilePath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 65 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FilePath(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the path of the file we're going to generate (sans the .pb.h
extension).  The path will be dependent on the objectivec package
declared in the proto package.
```

<a id="sym-1881150"></a>

## google::protobuf::compiler::objectivec::FilePathBasename

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 68 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FilePathBasename(const FileDescriptor * file)
```

Комментарий исходника

```
Just like FilePath(), but without the directory part.
```

<a id="sym-1881151"></a>

## google::protobuf::compiler::objectivec::FileClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 73 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FileClassName(const FileDescriptor * file)
```

Комментарий исходника

```
Gets the name of the root class we'll generate in the file.  This class
is not meant for external consumption, but instead contains helpers that
the rest of the classes need
```

<a id="sym-1881152"></a>

## google::protobuf::compiler::objectivec::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 77 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::ClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
These return the fully-qualified class name corresponding to the given
descriptor.
```

<a id="sym-1881153"></a>

## google::protobuf::compiler::objectivec::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 78 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::ClassName(const Descriptor * descriptor,std::string * out_suffix_added)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881154"></a>

## google::protobuf::compiler::objectivec::EnumName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 80 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::EnumName(const EnumDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881155"></a>

## google::protobuf::compiler::objectivec::EnumValueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 84 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::EnumValueName(const EnumValueDescriptor * descriptor)
```

Комментарий исходника

```
Returns the fully-qualified name of the enum value corresponding to the
the descriptor.
```

<a id="sym-1881156"></a>

## google::protobuf::compiler::objectivec::EnumValueShortName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 87 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::EnumValueShortName(const EnumValueDescriptor * descriptor)
```

Комментарий исходника

```
Returns the name of the enum value corresponding to the descriptor.
```

<a id="sym-1881157"></a>

## google::protobuf::compiler::objectivec::UnCamelCaseEnumShortName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 91 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::UnCamelCaseEnumShortName(absl::string_view name)
```

Комментарий исходника

```
Reverse what an enum does.
```

<a id="sym-1881158"></a>

## google::protobuf::compiler::objectivec::ExtensionMethodName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 95 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::ExtensionMethodName(const FieldDescriptor * descriptor)
```

Комментарий исходника

```
Returns the name to use for the extension (used as the method off the file's
Root class).
```

<a id="sym-1881159"></a>

## google::protobuf::compiler::objectivec::FieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 99 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the transformed field name.
```

<a id="sym-1881160"></a>

## google::protobuf::compiler::objectivec::FieldNameCapitalized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 100 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FieldNameCapitalized(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881161"></a>

## google::protobuf::compiler::objectivec::FieldObjCType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 119 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::FieldObjCType(const FieldDescriptor * field,FieldObjCTypeOptions options=kFieldObjCTypeOptions_None)
```

Комментарий исходника

```
This returns the ObjC type for the field. `options` allows some controls on
how the string is created for different usages.
```

<a id="sym-1881162"></a>

## google::protobuf::compiler::objectivec::OneofEnumName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 124 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::OneofEnumName(const OneofDescriptor * descriptor)
```

Комментарий исходника

```
Returns the transformed oneof name.
```

<a id="sym-1881163"></a>

## google::protobuf::compiler::objectivec::OneofName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 125 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::OneofName(const OneofDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881164"></a>

## google::protobuf::compiler::objectivec::OneofNameCapitalized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 126 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::OneofNameCapitalized(const OneofDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881165"></a>

## google::protobuf::compiler::objectivec::UnCamelCaseFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 130 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::UnCamelCaseFieldName(absl::string_view name,const FieldDescriptor * field)
```

Комментарий исходника

```
Reverse of the above.
```

<a id="sym-1881166"></a>

## google::protobuf::compiler::objectivec::ProtobufFrameworkImportSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 138 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::objectivec::ProtobufFrameworkImportSymbol(absl::string_view framework_name)
```

Комментарий исходника

```
Returns the CPP symbol name to use as the gate for framework style imports
for the given framework name to use.
```

<a id="sym-1881167"></a>

## google::protobuf::compiler::objectivec::IsProtobufLibraryBundledProtoFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 147 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::IsProtobufLibraryBundledProtoFile(const FileDescriptor * file)
```

Комментарий исходника

```
Checks if the file is one of the proto's bundled with the library.
```

<a id="sym-1881168"></a>

## google::protobuf::compiler::objectivec::Options::Options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 153 · prototype

```
google::protobuf::compiler::objectivec::Options::Options()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881169"></a>

## google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 163 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes(const std::vector<const FileDescriptor * > & files,const Options & validation_options,std::string * out_error)
```

Комментарий исходника

```
Checks the prefix for the given files and outputs any warnings as needed. If
there are flat out errors, then out_error is filled in with the first error
and the result is false.
```

<a id="sym-1881170"></a>

## google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/objectivec/names.h, строка 168 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::objectivec::ValidateObjCClassPrefixes(const std::vector<const FileDescriptor * > & files,std::string * out_error)
```

Комментарий исходника

```
Same was the other ValidateObjCClassPrefixes() calls, but the options all
come from the environment variables.
```

<a id="sym-1881171"></a>

## google::protobuf::compiler::Parser::Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 52 · prototype

```
google::protobuf::compiler::Parser::Parser()
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается Parser(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1881172"></a>

## google::protobuf::compiler::Parser::Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 53 · prototype

```
google::protobuf::compiler::Parser::Parser(const Parser &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1881173"></a>

## google::protobuf::compiler::Parser::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 54 · prototype

```
Parser & google::protobuf::compiler::Parser::operator =(const Parser &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1881174"></a>

## google::protobuf::compiler::Parser::~Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 55 · prototype

```
google::protobuf::compiler::Parser::~Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881175"></a>

## google::protobuf::compiler::Parser::Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 59 · prototype

```
bool google::protobuf::compiler::Parser::Parse(io::Tokenizer * input,FileDescriptorProto * file)
```

Комментарий исходника

```
Parse the entire input and construct a FileDescriptorProto representing
it.  Returns true if no errors occurred, false otherwise.
```

<a id="sym-1881176"></a>

## google::protobuf::compiler::Parser::RecordSourceLocationsTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 70 · function

```
void google::protobuf::compiler::Parser::RecordSourceLocationsTo(SourceLocationTable * location_table)
```

Выполняет присваивание source_location_table_ из location_table. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в source_location_table_ значение location_table
```

<a id="sym-1881177"></a>

## google::protobuf::compiler::Parser::RecordErrorsTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 76 · function

```
void google::protobuf::compiler::Parser::RecordErrorsTo(io::ErrorCollector * error_collector)
```

Выполняет присваивание error_collector_ из error_collector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–78

```
77 Записывает в error_collector_ значение error_collector
```

<a id="sym-1881178"></a>

## google::protobuf::compiler::Parser::GetSyntaxIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 82 · function

```
absl::string_view google::protobuf::compiler::Parser::GetSyntaxIdentifier()
```

AST · строки 82–82

```
82 Возвращает syntax_identifier_
```

<a id="sym-1881179"></a>

## google::protobuf::compiler::Parser::SetRequireSyntaxIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 88 · function

```
void google::protobuf::compiler::Parser::SetRequireSyntaxIdentifier(bool value)
```

Выполняет присваивание require_syntax_identifier_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–90

```
89 Записывает в require_syntax_identifier_ значение value
```

<a id="sym-1881180"></a>

## google::protobuf::compiler::Parser::SetStopAfterSyntaxIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 100 · function

```
void google::protobuf::compiler::Parser::SetStopAfterSyntaxIdentifier(bool value)
```

Выполняет присваивание stop_after_syntax_identifier_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–102

```
101 Записывает в stop_after_syntax_identifier_ значение value
```

<a id="sym-1881181"></a>

## google::protobuf::compiler::Parser::SkipStatement

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 120 · prototype

```
void google::protobuf::compiler::Parser::SkipStatement()
```

Комментарий исходника

```
Consume the rest of the current statement.  This consumes tokens
until it sees one of:
';'  Consumes the token and returns.
'{'  Consumes the brace then calls SkipRestOfBlock().
'}'  Returns without consuming.
EOF  Returns (can't consume).
The Parser often calls SkipStatement() after encountering a syntax
error.  This allows it to go on parsing the following lines, allowing
it to report more than just one error in the file.
```

<a id="sym-1881182"></a>

## google::protobuf::compiler::Parser::SkipRestOfBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 124 · prototype

```
void google::protobuf::compiler::Parser::SkipRestOfBlock()
```

Комментарий исходника

```
Consume the rest of the current block, including nested blocks,
ending after the closing '}' is encountered and consumed, or at EOF.
```

<a id="sym-1881183"></a>

## google::protobuf::compiler::Parser::AtEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 132 · prototype

```
bool google::protobuf::compiler::Parser::AtEnd()
```

Комментарий исходника

```
True if the current token is TYPE_END.
```

<a id="sym-1881184"></a>

## google::protobuf::compiler::Parser::LookingAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 135 · prototype

```
bool google::protobuf::compiler::Parser::LookingAt(absl::string_view text)
```

Комментарий исходника

```
True if the next token matches the given text.
```

<a id="sym-1881185"></a>

## google::protobuf::compiler::Parser::LookingAtType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 137 · prototype

```
bool google::protobuf::compiler::Parser::LookingAtType(io::Tokenizer::TokenType token_type)
```

Комментарий исходника

```
True if the next token is of the given type.
```

<a id="sym-1881186"></a>

## google::protobuf::compiler::Parser::TryConsume

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 141 · prototype

```
bool google::protobuf::compiler::Parser::TryConsume(absl::string_view text)
```

Комментарий исходника

```
If the next token exactly matches the text given, consume it and return
true.  Otherwise, return false without logging an error.
```

<a id="sym-1881187"></a>

## google::protobuf::compiler::Parser::ErrorMaker::ErrorMaker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 156 · function

```
google::protobuf::compiler::Parser::ErrorMaker::ErrorMaker(F f)
```

AST · строки 156–162

```
157 Операция — static_assert(sizeof(F) <= sizeof(StorageT), "");
158 Операция — static_assert(alignof(F) <= alignof(StorageT), "");
159 Операция — static_assert(std::is_trivially_destructible<F>::value, "");
160 Операция — ::new (static_cast<void*>(storage_)) F(f)
161 Записывает в func_ значение [](const void* p) { return (*reinterpret_cast<const F*>(p))(); }
```

<a id="sym-1881188"></a>

## google::protobuf::compiler::Parser::ErrorMaker::ErrorMaker::__anon75ed741b0102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 161 · function

```
google::protobuf::compiler::Parser::ErrorMaker::ErrorMaker::__anon75ed741b0102(const void* p)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Возвращает (*reinterpret_cast<const F*>(p))()
```

<a id="sym-1881189"></a>

## google::protobuf::compiler::Parser::ErrorMaker::ErrorMaker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 164 · function

```
google::protobuf::compiler::Parser::ErrorMaker::ErrorMaker(const char * error)
```

AST · строки 164–164

```
164 Инициализирует — : error_(error), func_(nullptr)
164 Пустое тело функции.
```

<a id="sym-1881190"></a>

## google::protobuf::compiler::Parser::ErrorMaker::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 166 · function

```
std::string google::protobuf::compiler::Parser::ErrorMaker::get() const
```

AST · строки 166–166

```
166 Возвращает func_ ? func_(storage_) : error_
```

<a id="sym-1881191"></a>

## google::protobuf::compiler::Parser::Consume

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 181 · prototype

```
bool google::protobuf::compiler::Parser::Consume(absl::string_view text,ErrorMaker error)
```

Комментарий исходника

```
Consume a token with the exact text given.
```

<a id="sym-1881192"></a>

## google::protobuf::compiler::Parser::Consume

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 184 · prototype

```
bool google::protobuf::compiler::Parser::Consume(absl::string_view text)
```

Комментарий исходника

```
Same as above, but automatically generates the error "Expected \"text\".",
where "text" is the expected token text.
```

<a id="sym-1881193"></a>

## google::protobuf::compiler::Parser::ConsumeIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 186 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeIdentifier(std::string * output,ErrorMaker error)
```

Комментарий исходника

```
Consume a token of type IDENTIFIER and store its text in "output".
```

<a id="sym-1881194"></a>

## google::protobuf::compiler::Parser::ConsumeInteger

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 188 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeInteger(int * output,ErrorMaker error)
```

Комментарий исходника

```
Consume an integer and store its value in "output".
```

<a id="sym-1881195"></a>

## google::protobuf::compiler::Parser::ConsumeSignedInteger

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 190 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeSignedInteger(int * output,ErrorMaker error)
```

Комментарий исходника

```
Consume a signed integer and store its value in "output".
```

<a id="sym-1881196"></a>

## google::protobuf::compiler::Parser::ConsumeInteger64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 193 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeInteger64(uint64_t max_value,uint64_t * output,ErrorMaker error)
```

Комментарий исходника

```
Consume a 64-bit integer and store its value in "output".  If the value
is greater than max_value, an error will be reported.
```

<a id="sym-1881197"></a>

## google::protobuf::compiler::Parser::TryConsumeInteger64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 196 · prototype

```
bool google::protobuf::compiler::Parser::TryConsumeInteger64(uint64_t max_value,uint64_t * output)
```

Комментарий исходника

```
Try to consume a 64-bit integer and store its value in "output".  No
error is reported on failure, allowing caller to consume token another way.
```

<a id="sym-1881198"></a>

## google::protobuf::compiler::Parser::ConsumeNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 199 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeNumber(double * output,ErrorMaker error)
```

Комментарий исходника

```
Consume a number and store its value in "output".  This will accept
tokens of either INTEGER or FLOAT type.
```

<a id="sym-1881199"></a>

## google::protobuf::compiler::Parser::ConsumeString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 201 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeString(std::string * output,ErrorMaker error)
```

Комментарий исходника

```
Consume a string literal and store its (unescaped) value in "output".
```

<a id="sym-1881200"></a>

## google::protobuf::compiler::Parser::TryConsumeEndOfDeclaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 212 · prototype

```
bool google::protobuf::compiler::Parser::TryConsumeEndOfDeclaration(absl::string_view text,const LocationRecorder * location)
```

Комментарий исходника

```
Consume a token representing the end of the statement.  Comments between
this token and the next will be harvested for documentation.  The given
LocationRecorder should refer to the declaration that was just parsed;
it will be populated with these comments.

TODO:  The LocationRecorder is const because historically locations
have been passed around by const reference, for no particularly good
reason.  We should probably go through and change them all to mutable
pointer to make this more intuitive.
```

<a id="sym-1881201"></a>

## google::protobuf::compiler::Parser::TryConsumeEndOfDeclarationFinishScope

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 214 · prototype

```
bool google::protobuf::compiler::Parser::TryConsumeEndOfDeclarationFinishScope(absl::string_view text,const LocationRecorder * location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881202"></a>

## google::protobuf::compiler::Parser::ConsumeEndOfDeclaration

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 217 · prototype

```
bool google::protobuf::compiler::Parser::ConsumeEndOfDeclaration(absl::string_view text,const LocationRecorder * location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881203"></a>

## google::protobuf::compiler::Parser::RecordError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 224 · prototype

```
PROTOBUF_NOINLINE void google::protobuf::compiler::Parser::RecordError(int line,int column,ErrorMaker error)
```

Комментарий исходника

```
Invokes error_collector_->RecordError(), if error_collector_ is not NULL.
```

<a id="sym-1881204"></a>

## google::protobuf::compiler::Parser::RecordError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 228 · prototype

```
PROTOBUF_NOINLINE void google::protobuf::compiler::Parser::RecordError(ErrorMaker error)
```

Комментарий исходника

```
Invokes error_collector_->RecordError() with the line and column number
of the current token.
```

<a id="sym-1881205"></a>

## google::protobuf::compiler::Parser::RecordWarning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 231 · prototype

```
PROTOBUF_NOINLINE void google::protobuf::compiler::Parser::RecordWarning(int line,int column,ErrorMaker error)
```

Комментарий исходника

```
Invokes error_collector_->RecordWarning(), if error_collector_ is not NULL.
```

<a id="sym-1881206"></a>

## google::protobuf::compiler::Parser::RecordWarning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 235 · prototype

```
PROTOBUF_NOINLINE void google::protobuf::compiler::Parser::RecordWarning(ErrorMaker error)
```

Комментарий исходника

```
Invokes error_collector_->RecordWarning() with the line and column number
of the current token.
```

<a id="sym-1881207"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 245 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(Parser * parser)
```

Комментарий исходника

```
Construct the file's "root" location.
```

<a id="sym-1881208"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 252 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent)
```

Комментарий исходника

```
Construct a location that represents a declaration nested within the
given parent.  E.g. a field's location is nested within the location
for a message type.  The parent's path will be copied, so you should
call AddPath() only to add the path components leading from the parent
to the child (as opposed to leading from the root to the child).
```

<a id="sym-1881209"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 255 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent,int path1)
```

Комментарий исходника

```
Convenience constructors that call AddPath() one or two times.
```

<a id="sym-1881210"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 256 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent,int path1,int path2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881211"></a>

## google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 259 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::LocationRecorder(const LocationRecorder & parent,int path1,SourceCodeInfo * source_code_info)
```

Комментарий исходника

```
Creates a recorder that generates locations into given source code info.
```

<a id="sym-1881212"></a>

## google::protobuf::compiler::Parser::LocationRecorder::~LocationRecorder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 262 · prototype

```
google::protobuf::compiler::Parser::LocationRecorder::~LocationRecorder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881213"></a>

## google::protobuf::compiler::Parser::LocationRecorder::AddPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 266 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::AddPath(int path_component)
```

Комментарий исходника

```
Add a path component.  See SourceCodeInfo.Location.path in
descriptor.proto.
```

<a id="sym-1881214"></a>

## google::protobuf::compiler::Parser::LocationRecorder::StartAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 271 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::StartAt(const io::Tokenizer::Token & token)
```

Комментарий исходника

```
By default the location is considered to start at the current token at
the time the LocationRecorder is created.  StartAt() sets the start
location to the given token instead.
```

<a id="sym-1881215"></a>

## google::protobuf::compiler::Parser::LocationRecorder::StartAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 274 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::StartAt(const LocationRecorder & other)
```

Комментарий исходника

```
Start at the same location as some other LocationRecorder.
```

<a id="sym-1881216"></a>

## google::protobuf::compiler::Parser::LocationRecorder::EndAt

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 279 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::EndAt(const io::Tokenizer::Token & token)
```

Комментарий исходника

```
By default the location is considered to end at the previous token at
the time the LocationRecorder is destroyed.  EndAt() sets the end
location to the given token instead.
```

<a id="sym-1881217"></a>

## google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 285 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyLocation(const Message * descriptor,DescriptorPool::ErrorCollector::ErrorLocation location)
```

Комментарий исходника

```
Records the start point of this location to the SourceLocationTable that
was passed to RecordSourceLocationsTo(), if any.  SourceLocationTable
is an older way of keeping track of source locations which is still
used in some places.
```

<a id="sym-1881218"></a>

## google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyImportLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 288 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::RecordLegacyImportLocation(const Message * descriptor,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881219"></a>

## google::protobuf::compiler::Parser::LocationRecorder::CurrentPathSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 292 · prototype

```
int google::protobuf::compiler::Parser::LocationRecorder::CurrentPathSize() const
```

Комментарий исходника

```
Returns the number of path components in the recorder's current location.
```

<a id="sym-1881220"></a>

## google::protobuf::compiler::Parser::LocationRecorder::AttachComments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 300 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::AttachComments(std::string * leading,std::string * trailing,std::vector<std::string> * detached_comments) const
```

Комментарий исходника

```
Attaches leading and trailing comments to the location.  The two strings
will be swapped into place, so after this is called *leading and
*trailing will be empty.

TODO:  See comment on TryConsumeEndOfDeclaration(), above, for
why this is const.
```

<a id="sym-1881221"></a>

## google::protobuf::compiler::Parser::LocationRecorder::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 308 · prototype

```
void google::protobuf::compiler::Parser::LocationRecorder::Init(const LocationRecorder & parent,SourceCodeInfo * source_code_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881222"></a>

## google::protobuf::compiler::Parser::ParseSyntaxIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 317 · prototype

```
bool google::protobuf::compiler::Parser::ParseSyntaxIdentifier(const FileDescriptorProto * file,const LocationRecorder & parent)
```

Комментарий исходника

```
Parses the "syntax = \"proto2\";" line at the top of the file.  Returns
false if it failed to parse or if the syntax identifier was not
recognized.
```

<a id="sym-1881223"></a>

## google::protobuf::compiler::Parser::ParseTopLevelStatement

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 331 · prototype

```
bool google::protobuf::compiler::Parser::ParseTopLevelStatement(FileDescriptorProto * file,const LocationRecorder & root_location)
```

Комментарий исходника

```
Parse a top-level message, enum, service, etc.
```

<a id="sym-1881224"></a>

## google::protobuf::compiler::Parser::ParseMessageDefinition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 335 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageDefinition(DescriptorProto * message,const LocationRecorder & message_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse various language high-level language construrcts.
```

<a id="sym-1881225"></a>

## google::protobuf::compiler::Parser::ParseEnumDefinition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 338 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumDefinition(EnumDescriptorProto * enum_type,const LocationRecorder & enum_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881226"></a>

## google::protobuf::compiler::Parser::ParseServiceDefinition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 341 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceDefinition(ServiceDescriptorProto * service,const LocationRecorder & service_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881227"></a>

## google::protobuf::compiler::Parser::ParsePackage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 344 · prototype

```
bool google::protobuf::compiler::Parser::ParsePackage(FileDescriptorProto * file,const LocationRecorder & root_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881228"></a>

## google::protobuf::compiler::Parser::ParseImport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 347 · prototype

```
bool google::protobuf::compiler::Parser::ParseImport(RepeatedPtrField<std::string> * dependency,RepeatedField<int32_t> * public_dependency,RepeatedField<int32_t> * weak_dependency,const LocationRecorder & root_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881229"></a>

## google::protobuf::compiler::Parser::ParseMessageBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 356 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageBlock(DescriptorProto * message,const LocationRecorder & message_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
These methods parse the contents of a message, enum, or service type and
add them to the given object.  They consume the entire block including
the beginning and ending brace.
```

<a id="sym-1881230"></a>

## google::protobuf::compiler::Parser::ParseEnumBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 359 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumBlock(EnumDescriptorProto * enum_type,const LocationRecorder & enum_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881231"></a>

## google::protobuf::compiler::Parser::ParseServiceBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 362 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceBlock(ServiceDescriptorProto * service,const LocationRecorder & service_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881232"></a>

## google::protobuf::compiler::Parser::ParseMessageStatement

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 368 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageStatement(DescriptorProto * message,const LocationRecorder & message_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse one statement within a message, enum, or service block, including
final semicolon.
```

<a id="sym-1881233"></a>

## google::protobuf::compiler::Parser::ParseEnumStatement

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 371 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumStatement(EnumDescriptorProto * message,const LocationRecorder & enum_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881234"></a>

## google::protobuf::compiler::Parser::ParseServiceStatement

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 374 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceStatement(ServiceDescriptorProto * message,const LocationRecorder & service_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881235"></a>

## google::protobuf::compiler::Parser::ParseMessageField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 386 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageField(FieldDescriptorProto * field,RepeatedPtrField<DescriptorProto> * messages,const LocationRecorder & parent_location,int location_field_number_for_nested_type,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a field of a message.  If the field is a group, its type will be
added to "messages".

parent_location and location_field_number_for_nested_type are needed when
parsing groups -- we need to generate a nested message type within the
parent and record its location accordingly.  Since the parent could be
either a FileDescriptorProto or a DescriptorProto, we must pass in the
correct field number to use.
```

<a id="sym-1881236"></a>

## google::protobuf::compiler::Parser::ParseMessageFieldNoLabel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 395 · prototype

```
bool google::protobuf::compiler::Parser::ParseMessageFieldNoLabel(FieldDescriptorProto * field,RepeatedPtrField<DescriptorProto> * messages,const LocationRecorder & parent_location,int location_field_number_for_nested_type,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Like ParseMessageField() but expects the label has already been filled in
by the caller.
```

<a id="sym-1881237"></a>

## google::protobuf::compiler::Parser::ParseMapType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 402 · prototype

```
bool google::protobuf::compiler::Parser::ParseMapType(MapField * map_field,FieldDescriptorProto * field,LocationRecorder & type_name_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881238"></a>

## google::protobuf::compiler::Parser::ParseExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 406 · prototype

```
bool google::protobuf::compiler::Parser::ParseExtensions(DescriptorProto * message,const LocationRecorder & extensions_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse an "extensions" declaration.
```

<a id="sym-1881239"></a>

## google::protobuf::compiler::Parser::ParseReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 411 · prototype

```
bool google::protobuf::compiler::Parser::ParseReserved(DescriptorProto * message,const LocationRecorder & message_location)
```

Комментарий исходника

```
Parse a "reserved" declaration.
```

<a id="sym-1881240"></a>

## google::protobuf::compiler::Parser::ParseReservedNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 413 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNames(DescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881241"></a>

## google::protobuf::compiler::Parser::ParseReservedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 415 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedName(std::string * name,ErrorMaker error_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881242"></a>

## google::protobuf::compiler::Parser::ParseReservedIdentifiers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 416 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedIdentifiers(DescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881243"></a>

## google::protobuf::compiler::Parser::ParseReservedIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 418 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedIdentifier(std::string * name,ErrorMaker error_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881244"></a>

## google::protobuf::compiler::Parser::ParseReservedNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 419 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNumbers(DescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881245"></a>

## google::protobuf::compiler::Parser::ParseReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 421 · prototype

```
bool google::protobuf::compiler::Parser::ParseReserved(EnumDescriptorProto * message,const LocationRecorder & message_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881246"></a>

## google::protobuf::compiler::Parser::ParseReservedNames

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 423 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNames(EnumDescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881247"></a>

## google::protobuf::compiler::Parser::ParseReservedIdentifiers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 425 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedIdentifiers(EnumDescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881248"></a>

## google::protobuf::compiler::Parser::ParseReservedNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 427 · prototype

```
bool google::protobuf::compiler::Parser::ParseReservedNumbers(EnumDescriptorProto * message,const LocationRecorder & parent_location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881249"></a>

## google::protobuf::compiler::Parser::ParseExtend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 432 · prototype

```
bool google::protobuf::compiler::Parser::ParseExtend(RepeatedPtrField<FieldDescriptorProto> * extensions,RepeatedPtrField<DescriptorProto> * messages,const LocationRecorder & parent_location,int location_field_number_for_nested_type,const LocationRecorder & extend_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse an "extend" declaration.  (See also comments for
ParseMessageField().)
```

<a id="sym-1881250"></a>

## google::protobuf::compiler::Parser::ParseOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 442 · prototype

```
bool google::protobuf::compiler::Parser::ParseOneof(OneofDescriptorProto * oneof_decl,DescriptorProto * containing_type,int oneof_index,const LocationRecorder & oneof_location,const LocationRecorder & containing_type_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a "oneof" declaration.  The caller is responsible for setting
oneof_decl->label() since it will have had to parse the label before it
knew it was parsing a oneof.
```

<a id="sym-1881251"></a>

## google::protobuf::compiler::Parser::ParseEnumConstant

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 449 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumConstant(EnumValueDescriptorProto * enum_value,const LocationRecorder & enum_value_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a single enum value within an enum block.
```

<a id="sym-1881252"></a>

## google::protobuf::compiler::Parser::ParseEnumConstantOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 455 · prototype

```
bool google::protobuf::compiler::Parser::ParseEnumConstantOptions(EnumValueDescriptorProto * value,const LocationRecorder & enum_value_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse enum constant options, i.e. the list in square brackets at the end
of the enum constant value definition.
```

<a id="sym-1881253"></a>

## google::protobuf::compiler::Parser::ParseServiceMethod

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 460 · prototype

```
bool google::protobuf::compiler::Parser::ParseServiceMethod(MethodDescriptorProto * method,const LocationRecorder & method_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse a single method within a service definition.
```

<a id="sym-1881254"></a>

## google::protobuf::compiler::Parser::ParseMethodOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 465 · prototype

```
bool google::protobuf::compiler::Parser::ParseMethodOptions(const LocationRecorder & parent_location,const FileDescriptorProto * containing_file,const int optionsFieldNumber,Message * mutable_options)
```

Комментарий исходника

```
Parse options of a single method or stream.
```

<a id="sym-1881255"></a>

## google::protobuf::compiler::Parser::ParseLabel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 472 · prototype

```
bool google::protobuf::compiler::Parser::ParseLabel(FieldDescriptorProto::Label * label,const LocationRecorder & field_location)
```

Комментарий исходника

```
Parse "required", "optional", or "repeated" and fill in "label"
with the value. Returns true if such a label is consumed.
```

<a id="sym-1881256"></a>

## google::protobuf::compiler::Parser::ParseType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 477 · prototype

```
bool google::protobuf::compiler::Parser::ParseType(FieldDescriptorProto::Type * type,std::string * type_name)
```

Комментарий исходника

```
Parse a type name and fill in "type" (if it is a primitive) or
"type_name" (if it is not) with the type parsed.
```

<a id="sym-1881257"></a>

## google::protobuf::compiler::Parser::ParseUserDefinedType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 480 · prototype

```
bool google::protobuf::compiler::Parser::ParseUserDefinedType(std::string * type_name)
```

Комментарий исходника

```
Parse a user-defined type and fill in "type_name" with the name.
If a primitive type is named, it is treated as an error.
```

<a id="sym-1881258"></a>

## google::protobuf::compiler::Parser::ParseFieldOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 484 · prototype

```
bool google::protobuf::compiler::Parser::ParseFieldOptions(FieldDescriptorProto * field,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parses field options, i.e. the stuff in square brackets at the end
of a field definition.  Also parses default value.
```

<a id="sym-1881259"></a>

## google::protobuf::compiler::Parser::ParseDefaultAssignment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 490 · prototype

```
bool google::protobuf::compiler::Parser::ParseDefaultAssignment(FieldDescriptorProto * field,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parse the "default" option.  This needs special handling because its
type is the field's type.
```

<a id="sym-1881260"></a>

## google::protobuf::compiler::Parser::ParseJsonName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 494 · prototype

```
bool google::protobuf::compiler::Parser::ParseJsonName(FieldDescriptorProto * field,const LocationRecorder & field_location,const FileDescriptorProto * containing_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881261"></a>

## google::protobuf::compiler::Parser::ParseOption

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 506 · prototype

```
bool google::protobuf::compiler::Parser::ParseOption(Message * options,const LocationRecorder & options_location,const FileDescriptorProto * containing_file,OptionStyle style)
```

Комментарий исходника

```
Parse a single option name/value pair, e.g. "ctype = CORD".  The name
identifies a field of the given Message, and the value of that field
is set to the parsed value.
```

<a id="sym-1881262"></a>

## google::protobuf::compiler::Parser::ParseOptionNamePart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 514 · prototype

```
bool google::protobuf::compiler::Parser::ParseOptionNamePart(UninterpretedOption * uninterpreted_option,const LocationRecorder & part_location,const FileDescriptorProto * containing_file)
```

Комментарий исходника

```
Parses a single part of a multipart option name. A multipart name consists
of names separated by dots. Each name is either an identifier or a series
of identifiers separated by dots and enclosed in parentheses. E.g.,
"foo.(bar.baz).moo".
```

<a id="sym-1881263"></a>

## google::protobuf::compiler::Parser::ParseUninterpretedBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 528 · prototype

```
bool google::protobuf::compiler::Parser::ParseUninterpretedBlock(std::string * value)
```

Комментарий исходника

```
Parses a string surrounded by balanced braces.  Strips off the outer
braces and stores the enclosed string in *value.
E.g.,
{ foo }                     *value gets 'foo'
{ foo { bar: box } }        *value gets 'foo { bar: box }'
{}                          *value gets ''

REQUIRES: LookingAt("{")
When finished successfully, we are looking at the first token past
the ending brace.
```

<a id="sym-1881264"></a>

## google::protobuf::compiler::Parser::MapField::MapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 540 · function

```
google::protobuf::compiler::Parser::MapField::MapField()
```

AST · строки 540–540

```
540 Инициализирует — : is_map_field(false)
540 Пустое тело функции.
```

<a id="sym-1881265"></a>

## google::protobuf::compiler::Parser::GenerateMapEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 543 · prototype

```
void google::protobuf::compiler::Parser::GenerateMapEntry(const MapField & map_field,FieldDescriptorProto * field,RepeatedPtrField<DescriptorProto> * messages)
```

Комментарий исходника

```
Desugar the map syntax to generate a nested map entry message.
```

<a id="sym-1881266"></a>

## google::protobuf::compiler::Parser::DefaultToOptionalFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 547 · function

```
bool google::protobuf::compiler::Parser::DefaultToOptionalFields() const
```

AST · строки 547–550

```
548 Если (syntax_identifier_ == "editions")
548   Возвращает true
549 Возвращает syntax_identifier_ == "proto3"
```

<a id="sym-1881267"></a>

## google::protobuf::compiler::Parser::ValidateMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 552 · prototype

```
bool google::protobuf::compiler::Parser::ValidateMessage(const DescriptorProto * proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881268"></a>

## google::protobuf::compiler::Parser::ValidateEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 553 · prototype

```
bool google::protobuf::compiler::Parser::ValidateEnum(const EnumDescriptorProto * proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881269"></a>

## google::protobuf::compiler::SourceLocationTable::SourceLocationTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 590 · prototype

```
google::protobuf::compiler::SourceLocationTable::SourceLocationTable()
```

Вхождение вызова · строки 590–590

```
590 В теле другой функции вызывается SourceLocationTable(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1881270"></a>

## google::protobuf::compiler::SourceLocationTable::~SourceLocationTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 591 · prototype

```
google::protobuf::compiler::SourceLocationTable::~SourceLocationTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881271"></a>

## google::protobuf::compiler::SourceLocationTable::Find

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 598 · prototype

```
bool google::protobuf::compiler::SourceLocationTable::Find(const Message * descriptor,DescriptorPool::ErrorCollector::ErrorLocation location,int * line,int * column) const
```

Комментарий исходника

```
Finds the precise location of the given error and fills in *line and
*column with the line and column numbers.  If not found, sets *line to
-1 and *column to 0 (since line = -1 is used to mean "error has no exact
location" in the ErrorCollector interface).  Returns true if found, false
otherwise.
```

<a id="sym-1881272"></a>

## google::protobuf::compiler::SourceLocationTable::FindImport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 601 · prototype

```
bool google::protobuf::compiler::SourceLocationTable::FindImport(const Message * descriptor,absl::string_view name,int * line,int * column) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881273"></a>

## google::protobuf::compiler::SourceLocationTable::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 605 · prototype

```
void google::protobuf::compiler::SourceLocationTable::Add(const Message * descriptor,DescriptorPool::ErrorCollector::ErrorLocation location,int line,int column)
```

Комментарий исходника

```
Adds a location to the table.
```

<a id="sym-1881274"></a>

## google::protobuf::compiler::SourceLocationTable::AddImport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 608 · prototype

```
void google::protobuf::compiler::SourceLocationTable::AddImport(const Message * descriptor,const std::string & name,int line,int column)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881275"></a>

## google::protobuf::compiler::SourceLocationTable::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/parser.h, строка 612 · prototype

```
void google::protobuf::compiler::SourceLocationTable::Clear()
```

Комментарий исходника

```
Clears the contents of the table.
```

<a id="sym-1881276"></a>

## google::protobuf::compiler::php::IsReservedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 24 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::php::IsReservedName(absl::string_view name)
```

Комментарий исходника

```
Whether or not a name is reserved.
```

<a id="sym-1881277"></a>

## google::protobuf::compiler::php::ReservedNamePrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 27 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::ReservedNamePrefix(absl::string_view classname,const FileDescriptor * file)
```

Комментарий исходника

```
A prefix to stick in front of reserved names to avoid clashes.
```

<a id="sym-1881278"></a>

## google::protobuf::compiler::php::ClassNamePrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 31 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::ClassNamePrefix(absl::string_view classname,const Descriptor * desc)
```

Комментарий исходника

```
A prefix to stick in front of all class names.
```

<a id="sym-1881279"></a>

## google::protobuf::compiler::php::ClassNamePrefix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 33 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::ClassNamePrefix(absl::string_view classname,const EnumDescriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881280"></a>

## google::protobuf::compiler::php::GeneratedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 39 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::GeneratedClassName(const Descriptor * desc)
```

Комментарий исходника

```
To skip reserved keywords in php, some generated classname are prefixed.
Other code generators may need following API to figure out the actual
classname.
```

<a id="sym-1881281"></a>

## google::protobuf::compiler::php::GeneratedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 40 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::GeneratedClassName(const EnumDescriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881282"></a>

## google::protobuf::compiler::php::GeneratedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/names.h, строка 41 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::php::GeneratedClassName(const ServiceDescriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881283"></a>

## google::protobuf::compiler::php::Generator::Generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 28 · prototype

```
bool google::protobuf::compiler::php::Generator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881284"></a>

## google::protobuf::compiler::php::Generator::GenerateAll

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 34 · prototype

```
bool google::protobuf::compiler::php::Generator::GenerateAll(const std::vector<const FileDescriptor * > & files,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881285"></a>

## google::protobuf::compiler::php::Generator::GetSupportedFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 39 · function

```
uint64_t google::protobuf::compiler::php::Generator::GetSupportedFeatures() const
```

AST · строки 39–41

```
40 Возвращает Feature::FEATURE_PROTO3_OPTIONAL
```

<a id="sym-1881286"></a>

## google::protobuf::compiler::php::Generator::GetMinimumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 43 · function

```
Edition google::protobuf::compiler::php::Generator::GetMinimumEdition() const
```

AST · строки 43–43

```
43 Возвращает Edition::EDITION_PROTO2
```

<a id="sym-1881287"></a>

## google::protobuf::compiler::php::Generator::GetMaximumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 44 · function

```
Edition google::protobuf::compiler::php::Generator::GetMaximumEdition() const
```

AST · строки 44–44

```
44 Возвращает Edition::EDITION_2023
```

<a id="sym-1881288"></a>

## google::protobuf::compiler::php::Generator::GetFeatureExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 45 · function

```
std::vector<const FieldDescriptor * > google::protobuf::compiler::php::Generator::GetFeatureExtensions() const
```

AST · строки 45–47

```
46 Возвращает {}
```

<a id="sym-1881289"></a>

## google::protobuf::compiler::php::Generator::Generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 50 · prototype

```
bool google::protobuf::compiler::php::Generator::Generate(const FileDescriptor * file,const Options & options,GeneratorContext * generator_context,std::string * error) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881290"></a>

## google::protobuf::compiler::php::IsWrapperType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/php/php_generator.h, строка 57 · function

```
bool google::protobuf::compiler::php::IsWrapperType(const FieldDescriptor * descriptor)
```

AST · строки 57–60

```
58 Возвращает descriptor->cpp_type() == FieldDescriptor::CPPTYPE_MESSAGE && descriptor->message_type()->file()->name() == "google/protobuf/wrappers.proto"
```

<a id="sym-1881291"></a>

## google::protobuf::compiler::PluginMain

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.h, строка 56 · prototype

```
PROTOC_EXPORT int google::protobuf::compiler::PluginMain(int argc,char * argv[],const CodeGenerator * generator)
```

Комментарий исходника

```
Implements main() for a protoc plugin exposing the given code generator.
```

<a id="sym-1881292"></a>

## google::protobuf::compiler::GenerateCode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.h, строка 63 · prototype

```
bool google::protobuf::compiler::GenerateCode(const CodeGeneratorRequest & request,const CodeGenerator & generator,CodeGeneratorResponse * response,std::string * error_msg)
```

Комментарий исходника

```
Generates code using the given code generator. Returns true if the code
generation is successful. If the code generation fails, error_msg may be
populated to describe the failure cause.
```

<a id="sym-1881293"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 51 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1881294"></a>

## google::protobuf::compiler::CodeGeneratorResponse_Feature_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 105 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_Feature_IsValid(int value)
```

AST · строки 105–107

```
106 Возвращает 0 <= value && value <= 2
```

<a id="sym-1881295"></a>

## google::protobuf::compiler::CodeGeneratorResponse_Feature_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 109 · prototype

```
PROTOC_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_Feature_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881296"></a>

## google::protobuf::compiler::CodeGeneratorResponse_Feature_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 111 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_Feature_Name(T value)
```

Границы Ctags · строки 111–116

```
112 Операция — static_assert(std::is_same<T, CodeGeneratorResponse_Feature>::value || std::is_integral<T>::value, "Incorrect type passed to Feature_Name().");
115 Возвращает CodeGeneratorResponse_Feature_Name(static_cast<CodeGeneratorResponse_Feature>(value))
```

<a id="sym-1881297"></a>

## google::protobuf::compiler::CodeGeneratorResponse_Feature_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 118 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_Feature_Name(CodeGeneratorResponse_Feature value)
```

Границы Ctags · строки 118–121

```
119 Возвращает ::google::protobuf::internal::NameOfDenseEnum<CodeGeneratorResponse_Feature_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1881298"></a>

## google::protobuf::compiler::CodeGeneratorResponse_Feature_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 122 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_Feature_Parse(absl::string_view name,CodeGeneratorResponse_Feature * PROTOBUF_NONNULL value)
```

AST · строки 122–126

```
124 Возвращает ::google::protobuf::internal::ParseNamedEnum<CodeGeneratorResponse_Feature>(CodeGeneratorResponse_Feature_descriptor(), name, value)
```

<a id="sym-1881299"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 136 · function

```
google::protobuf::compiler::Version::Version()
```

AST · строки 136–136

```
136 Инициализирует — : Version(nullptr)
136 Пустое тело функции.
```

<a id="sym-1881300"></a>

## google::protobuf::compiler::Version::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 140 · function

```
void google::protobuf::compiler::Version::operator delete(Version * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 140–143

```
141 Вызывает SharedDtor(*msg)
142 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Version))
```

<a id="sym-1881301"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 147 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::compiler::Version::Version(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881302"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 149 · function

```
google::protobuf::compiler::Version::Version(const Version & from)
```

AST · строки 149–149

```
149 Инициализирует — : Version(nullptr, from)
149 Пустое тело функции.
```

<a id="sym-1881303"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 150 · function

```
google::protobuf::compiler::Version::Version(Version && from)
```

AST · строки 150–151

```
151 Инициализирует — : Version(nullptr, std::move(from))
151 Пустое тело функции.
```

<a id="sym-1881304"></a>

## google::protobuf::compiler::Version::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 152 · function

```
Version & google::protobuf::compiler::Version::operator =(const Version & from)
```

Границы Ctags · строки 152–155

```
153 Вызывает CopyFrom(from)
154 Возвращает *this
```

<a id="sym-1881305"></a>

## google::protobuf::compiler::Version::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 156 · function

```
Version & google::protobuf::compiler::Version::operator =(Version && from)
```

Границы Ctags · строки 156–164

```
157 Если (this == &from)
157   Возвращает *this
158 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
159   Вызывает InternalSwap(&from)
160 Иначе
161   Вызывает CopyFrom(from)
163 Возвращает *this
```

<a id="sym-1881306"></a>

## google::protobuf::compiler::Version::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 166 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::compiler::Version::unknown_fields() const
```

Границы Ctags · строки 166–169

```
168 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1881307"></a>

## google::protobuf::compiler::Version::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 170 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::compiler::Version::mutable_unknown_fields()
```

AST · строки 170–173

```
172 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1881308"></a>

## google::protobuf::compiler::Version::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 175 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::Version::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает GetDescriptor()
```

<a id="sym-1881309"></a>

## google::protobuf::compiler::Version::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 178 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::Version::GetDescriptor()
```

AST · строки 178–180

```
179 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1881310"></a>

## google::protobuf::compiler::Version::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 181 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::compiler::Version::GetReflection()
```

AST · строки 181–183

```
182 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1881311"></a>

## google::protobuf::compiler::Version::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 184 · function

```
const Version & google::protobuf::compiler::Version::default_instance()
```

Границы Ctags · строки 184–187

```
185 Возвращает *reinterpret_cast<const Version*>( &_Version_default_instance_)
```

<a id="sym-1881312"></a>

## google::protobuf::compiler::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 189 · function

```
void google::protobuf::compiler::swap(Version & a,Version & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 189–189

```
189 Вызывает a.Swap(&b)
```

<a id="sym-1881313"></a>

## google::protobuf::compiler::Version::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 190 · function

```
void google::protobuf::compiler::Version::Swap(Version * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 190–197

```
191 Если (other == this)
191   Завершает вызов без значения
192 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
193   Вызывает InternalSwap(other)
194 Иначе
195   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1881314"></a>

## google::protobuf::compiler::Version::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 198 · function

```
void google::protobuf::compiler::Version::UnsafeArenaSwap(Version * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 198–202

```
199 Если (other == this)
199   Завершает вызов без значения
200 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
201 Вызывает InternalSwap(other)
```

<a id="sym-1881315"></a>

## google::protobuf::compiler::Version::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 206 · function

```
Version * PROTOBUF_NONNULL google::protobuf::compiler::Version::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 206–208

```
207 Возвращает ::google::protobuf::Message::DefaultConstruct<Version>(arena)
```

<a id="sym-1881316"></a>

## google::protobuf::compiler::Version::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 210 · prototype

```
void google::protobuf::compiler::Version::CopyFrom(const Version & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-1882.md#sym-1881304) · [строка 161](symbols-1882.md#sym-1881305)

<a id="sym-1881317"></a>

## google::protobuf::compiler::Version::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 212 · function

```
void google::protobuf::compiler::Version::MergeFrom(const Version & from)
```

Передаёт управление Version::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает Version::MergeImpl(*this, from)
```

<a id="sym-1881318"></a>

## google::protobuf::compiler::Version::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 215 · prototype

```
void google::protobuf::compiler::Version::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881319"></a>

## google::protobuf::compiler::Version::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 219 · function

```
bool google::protobuf::compiler::Version::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–221

```
220 Возвращает true
```

<a id="sym-1881320"></a>

## google::protobuf::compiler::Version::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 222 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::compiler::Version::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881321"></a>

## google::protobuf::compiler::Version::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 225 · prototype

```
::size_t google::protobuf::compiler::Version::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881322"></a>

## google::protobuf::compiler::Version::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 226 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::Version::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881323"></a>

## google::protobuf::compiler::Version::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 231 · function

```
::size_t google::protobuf::compiler::Version::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает ByteSizeLong(*this)
```

<a id="sym-1881324"></a>

## google::protobuf::compiler::Version::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 232 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::Version::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–236

```
235 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1881325"></a>

## google::protobuf::compiler::Version::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 238 · prototype

```
::size_t google::protobuf::compiler::Version::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881323)

<a id="sym-1881326"></a>

## google::protobuf::compiler::Version::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 239 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::Version::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881324)

<a id="sym-1881327"></a>

## google::protobuf::compiler::Version::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 243 · function

```
int google::protobuf::compiler::Version::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1881328"></a>

## google::protobuf::compiler::Version::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 246 · prototype

```
void google::protobuf::compiler::Version::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881329"></a>

## google::protobuf::compiler::Version::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 247 · prototype

```
void google::protobuf::compiler::Version::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 141](symbols-1882.md#sym-1881300)

<a id="sym-1881330"></a>

## google::protobuf::compiler::Version::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 248 · prototype

```
void google::protobuf::compiler::Version::InternalSwap(Version * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 159](symbols-1882.md#sym-1881305) · [строка 193](symbols-1882.md#sym-1881313) · [строка 201](symbols-1882.md#sym-1881314)

<a id="sym-1881331"></a>

## google::protobuf::compiler::Version::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 252 · function

```
::absl::string_view google::protobuf::compiler::Version::FullMessageName()
```

AST · строки 252–252

```
252 Возвращает "google.protobuf.compiler.Version"
```

<a id="sym-1881332"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 255 · prototype

```
google::protobuf::compiler::Version::Version(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881333"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 256 · prototype

```
google::protobuf::compiler::Version::Version(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Version & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881334"></a>

## google::protobuf::compiler::Version::Version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 257 · function

```
google::protobuf::compiler::Version::Version(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Version && from)
```

Границы Ctags · строки 257–261

```
260 Записывает в *this значение ::std::move(from)
```

<a id="sym-1881335"></a>

## google::protobuf::compiler::Version::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 262 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::compiler::Version::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881336"></a>

## google::protobuf::compiler::Version::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 263 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::compiler::Version::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881337"></a>

## google::protobuf::compiler::Version::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 266 · prototype

```
auto google::protobuf::compiler::Version::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881338"></a>

## google::protobuf::compiler::Version::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 269 · prototype

```
auto google::protobuf::compiler::Version::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881339"></a>

## google::protobuf::compiler::Version::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 271 · prototype

```
::google::protobuf::Metadata google::protobuf::compiler::Version::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881340"></a>

## google::protobuf::compiler::Version::has_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 282 · prototype

```
bool google::protobuf::compiler::Version::has_suffix() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881656)

Комментарий исходника

```
optional string suffix = 4;
```

<a id="sym-1881341"></a>

## google::protobuf::compiler::Version::clear_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 283 · prototype

```
void google::protobuf::compiler::Version::clear_suffix()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881657)

<a id="sym-1881342"></a>

## google::protobuf::compiler::Version::suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 284 · prototype

```
const std::string & google::protobuf::compiler::Version::suffix() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881658)

<a id="sym-1881343"></a>

## google::protobuf::compiler::Version::set_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 286 · prototype

```
void google::protobuf::compiler::Version::set_suffix(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881344"></a>

## google::protobuf::compiler::Version::mutable_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 287 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::Version::mutable_suffix()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881660)

<a id="sym-1881345"></a>

## google::protobuf::compiler::Version::release_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 288 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::Version::release_suffix()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881664)

<a id="sym-1881346"></a>

## google::protobuf::compiler::Version::set_allocated_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 289 · prototype

```
void google::protobuf::compiler::Version::set_allocated_suffix(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881665)

<a id="sym-1881347"></a>

## google::protobuf::compiler::Version::_internal_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 292 · prototype

```
const std::string & google::protobuf::compiler::Version::_internal_suffix() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881661)

<a id="sym-1881348"></a>

## google::protobuf::compiler::Version::_internal_set_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 293 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::Version::_internal_set_suffix(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881349"></a>

## google::protobuf::compiler::Version::_internal_mutable_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 294 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::Version::_internal_mutable_suffix()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881663)

<a id="sym-1881350"></a>

## google::protobuf::compiler::Version::has_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 298 · prototype

```
bool google::protobuf::compiler::Version::has_major() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881638)

Комментарий исходника

```
optional int32 major = 1;
```

<a id="sym-1881351"></a>

## google::protobuf::compiler::Version::clear_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 299 · prototype

```
void google::protobuf::compiler::Version::clear_major()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881639)

<a id="sym-1881352"></a>

## google::protobuf::compiler::Version::major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 300 · prototype

```
::int32_t google::protobuf::compiler::Version::major() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881640)

<a id="sym-1881353"></a>

## google::protobuf::compiler::Version::set_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 301 · prototype

```
void google::protobuf::compiler::Version::set_major(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881641)

<a id="sym-1881354"></a>

## google::protobuf::compiler::Version::_internal_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 304 · prototype

```
::int32_t google::protobuf::compiler::Version::_internal_major() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881642)

<a id="sym-1881355"></a>

## google::protobuf::compiler::Version::_internal_set_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 305 · prototype

```
void google::protobuf::compiler::Version::_internal_set_major(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881643)

<a id="sym-1881356"></a>

## google::protobuf::compiler::Version::has_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 309 · prototype

```
bool google::protobuf::compiler::Version::has_minor() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881644)

Комментарий исходника

```
optional int32 minor = 2;
```

<a id="sym-1881357"></a>

## google::protobuf::compiler::Version::clear_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 310 · prototype

```
void google::protobuf::compiler::Version::clear_minor()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881645)

<a id="sym-1881358"></a>

## google::protobuf::compiler::Version::minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 311 · prototype

```
::int32_t google::protobuf::compiler::Version::minor() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881646)

<a id="sym-1881359"></a>

## google::protobuf::compiler::Version::set_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 312 · prototype

```
void google::protobuf::compiler::Version::set_minor(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881647)

<a id="sym-1881360"></a>

## google::protobuf::compiler::Version::_internal_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 315 · prototype

```
::int32_t google::protobuf::compiler::Version::_internal_minor() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881648)

<a id="sym-1881361"></a>

## google::protobuf::compiler::Version::_internal_set_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 316 · prototype

```
void google::protobuf::compiler::Version::_internal_set_minor(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881649)

<a id="sym-1881362"></a>

## google::protobuf::compiler::Version::has_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 320 · prototype

```
bool google::protobuf::compiler::Version::has_patch() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881650)

Комментарий исходника

```
optional int32 patch = 3;
```

<a id="sym-1881363"></a>

## google::protobuf::compiler::Version::clear_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 321 · prototype

```
void google::protobuf::compiler::Version::clear_patch()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881651)

<a id="sym-1881364"></a>

## google::protobuf::compiler::Version::patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 322 · prototype

```
::int32_t google::protobuf::compiler::Version::patch() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881652)

<a id="sym-1881365"></a>

## google::protobuf::compiler::Version::set_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 323 · prototype

```
void google::protobuf::compiler::Version::set_patch(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881653)

<a id="sym-1881366"></a>

## google::protobuf::compiler::Version::_internal_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 326 · prototype

```
::int32_t google::protobuf::compiler::Version::_internal_patch() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881654)

<a id="sym-1881367"></a>

## google::protobuf::compiler::Version::_internal_set_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 327 · prototype

```
void google::protobuf::compiler::Version::_internal_set_patch(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881655)

<a id="sym-1881368"></a>

## google::protobuf::compiler::Version::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 346 · prototype

```
google::protobuf::compiler::Version::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881369"></a>

## google::protobuf::compiler::Version::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 347 · prototype

```
google::protobuf::compiler::Version::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881370"></a>

## google::protobuf::compiler::Version::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 350 · prototype

```
google::protobuf::compiler::Version::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Version & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881371"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 372 · function

```
google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File()
```

AST · строки 372–372

```
372 Инициализирует — : CodeGeneratorResponse_File(nullptr)
372 Пустое тело функции.
```

<a id="sym-1881372"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 376 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::operator delete(CodeGeneratorResponse_File * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 376–379

```
377 Вызывает SharedDtor(*msg)
378 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(CodeGeneratorResponse_File))
```

<a id="sym-1881373"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 383 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881374"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 385 · function

```
google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File(const CodeGeneratorResponse_File & from)
```

AST · строки 385–385

```
385 Инициализирует — : CodeGeneratorResponse_File(nullptr, from)
385 Пустое тело функции.
```

<a id="sym-1881375"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 386 · function

```
google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File(CodeGeneratorResponse_File && from)
```

AST · строки 386–387

```
387 Инициализирует — : CodeGeneratorResponse_File(nullptr, std::move(from))
387 Пустое тело функции.
```

<a id="sym-1881376"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 388 · function

```
CodeGeneratorResponse_File & google::protobuf::compiler::CodeGeneratorResponse_File::operator =(const CodeGeneratorResponse_File & from)
```

Границы Ctags · строки 388–391

```
389 Вызывает CopyFrom(from)
390 Возвращает *this
```

<a id="sym-1881377"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 392 · function

```
CodeGeneratorResponse_File & google::protobuf::compiler::CodeGeneratorResponse_File::operator =(CodeGeneratorResponse_File && from)
```

Границы Ctags · строки 392–400

```
393 Если (this == &from)
393   Возвращает *this
394 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
395   Вызывает InternalSwap(&from)
396 Иначе
397   Вызывает CopyFrom(from)
399 Возвращает *this
```

<a id="sym-1881378"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 402 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::compiler::CodeGeneratorResponse_File::unknown_fields() const
```

Границы Ctags · строки 402–405

```
404 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1881379"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 406 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_unknown_fields()
```

AST · строки 406–409

```
408 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1881380"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 411 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–413

```
412 Возвращает GetDescriptor()
```

<a id="sym-1881381"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 414 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::GetDescriptor()
```

AST · строки 414–416

```
415 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1881382"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 417 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::GetReflection()
```

AST · строки 417–419

```
418 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1881383"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 420 · function

```
const CodeGeneratorResponse_File & google::protobuf::compiler::CodeGeneratorResponse_File::default_instance()
```

Границы Ctags · строки 420–423

```
421 Возвращает *reinterpret_cast<const CodeGeneratorResponse_File*>( &_CodeGeneratorResponse_File_default_instance_)
```

<a id="sym-1881384"></a>

## google::protobuf::compiler::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 425 · function

```
void google::protobuf::compiler::swap(CodeGeneratorResponse_File & a,CodeGeneratorResponse_File & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 425–425

```
425 Вызывает a.Swap(&b)
```

<a id="sym-1881385"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 426 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::Swap(CodeGeneratorResponse_File * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 426–433

```
427 Если (other == this)
427   Завершает вызов без значения
428 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
429   Вызывает InternalSwap(other)
430 Иначе
431   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1881386"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 434 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::UnsafeArenaSwap(CodeGeneratorResponse_File * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 434–438

```
435 Если (other == this)
435   Завершает вызов без значения
436 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
437 Вызывает InternalSwap(other)
```

<a id="sym-1881387"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 442 · function

```
CodeGeneratorResponse_File * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 442–444

```
443 Возвращает ::google::protobuf::Message::DefaultConstruct<CodeGeneratorResponse_File>(arena)
```

<a id="sym-1881388"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 446 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::CopyFrom(const CodeGeneratorResponse_File & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 389](symbols-1882.md#sym-1881376) · [строка 397](symbols-1882.md#sym-1881377)

<a id="sym-1881389"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 448 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::MergeFrom(const CodeGeneratorResponse_File & from)
```

Передаёт управление CodeGeneratorResponse_File::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 448–448

```
448 Вызывает CodeGeneratorResponse_File::MergeImpl(*this, from)
```

<a id="sym-1881390"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 451 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881391"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 455 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 455–457

```
456 Возвращает true
```

<a id="sym-1881392"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 458 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::compiler::CodeGeneratorResponse_File::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881393"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 461 · prototype

```
::size_t google::protobuf::compiler::CodeGeneratorResponse_File::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881394"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 462 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881395"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 467 · function

```
::size_t google::protobuf::compiler::CodeGeneratorResponse_File::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–467

```
467 Возвращает ByteSizeLong(*this)
```

<a id="sym-1881396"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 468 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–472

```
471 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1881397"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 474 · prototype

```
::size_t google::protobuf::compiler::CodeGeneratorResponse_File::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881395)

<a id="sym-1881398"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 475 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881396)

<a id="sym-1881399"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 479 · function

```
int google::protobuf::compiler::CodeGeneratorResponse_File::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1881400"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 482 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881401"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 483 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 377](symbols-1882.md#sym-1881372)

<a id="sym-1881402"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 484 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::InternalSwap(CodeGeneratorResponse_File * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 395](symbols-1882.md#sym-1881377) · [строка 429](symbols-1882.md#sym-1881385) · [строка 437](symbols-1882.md#sym-1881386)

<a id="sym-1881403"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 488 · function

```
::absl::string_view google::protobuf::compiler::CodeGeneratorResponse_File::FullMessageName()
```

AST · строки 488–488

```
488 Возвращает "google.protobuf.compiler.CodeGeneratorResponse.File"
```

<a id="sym-1881404"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 491 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881405"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 492 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const CodeGeneratorResponse_File & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881406"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 493 · function

```
google::protobuf::compiler::CodeGeneratorResponse_File::CodeGeneratorResponse_File(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,CodeGeneratorResponse_File && from)
```

Границы Ctags · строки 493–497

```
496 Записывает в *this значение ::std::move(from)
```

<a id="sym-1881407"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 498 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881408"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 499 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881409"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 502 · prototype

```
auto google::protobuf::compiler::CodeGeneratorResponse_File::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881410"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 505 · prototype

```
auto google::protobuf::compiler::CodeGeneratorResponse_File::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881411"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 507 · prototype

```
::google::protobuf::Metadata google::protobuf::compiler::CodeGeneratorResponse_File::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881412"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 518 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_name() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881716)

Комментарий исходника

```
optional string name = 1;
```

<a id="sym-1881413"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 519 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_name()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881717)

<a id="sym-1881414"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 520 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::name() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881718)

<a id="sym-1881415"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 522 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_name(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881416"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 523 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_name()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881720)

<a id="sym-1881417"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 524 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_name()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881724)

<a id="sym-1881418"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 525 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881725)

<a id="sym-1881419"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 528 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_name() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881721)

<a id="sym-1881420"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 529 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881421"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 530 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881723)

<a id="sym-1881422"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 534 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_insertion_point() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881726)

Комментарий исходника

```
optional string insertion_point = 2;
```

<a id="sym-1881423"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 535 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_insertion_point()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881727)

<a id="sym-1881424"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 536 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::insertion_point() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881728)

<a id="sym-1881425"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 538 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_insertion_point(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881426"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 539 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_insertion_point()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881730)

<a id="sym-1881427"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 540 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_insertion_point()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881734)

<a id="sym-1881428"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 541 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_insertion_point(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881735)

<a id="sym-1881429"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 544 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_insertion_point() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881731)

<a id="sym-1881430"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 545 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_insertion_point(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881431"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 546 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_insertion_point()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881733)

<a id="sym-1881432"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 550 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_content() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881736)

Комментарий исходника

```
optional string content = 15;
```

<a id="sym-1881433"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 551 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_content()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881737)

<a id="sym-1881434"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 552 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::content() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881738)

<a id="sym-1881435"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 554 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_content(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881436"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 555 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_content()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881740)

<a id="sym-1881437"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 556 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_content()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881744)

<a id="sym-1881438"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 557 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_content(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881745)

<a id="sym-1881439"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 560 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_content() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881741)

<a id="sym-1881440"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 561 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_content(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881441"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 562 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_content()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881743)

<a id="sym-1881442"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 566 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_generated_code_info() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881746)

Комментарий исходника

```
optional .google.protobuf.GeneratedCodeInfo generated_code_info = 16;
```

<a id="sym-1881443"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 567 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_generated_code_info()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881444"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 568 · prototype

```
const::google::protobuf::GeneratedCodeInfo & google::protobuf::compiler::CodeGeneratorResponse_File::generated_code_info() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881748)

<a id="sym-1881445"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 569 · prototype

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_generated_code_info()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881750)

<a id="sym-1881446"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 570 · prototype

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_generated_code_info()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881753)

<a id="sym-1881447"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 571 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_generated_code_info(::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881754)

<a id="sym-1881448"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_set_allocated_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 572 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_set_allocated_generated_code_info(::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881749)

<a id="sym-1881449"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_release_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 573 · prototype

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_release_generated_code_info()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881751)

<a id="sym-1881450"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 576 · prototype

```
const::google::protobuf::GeneratedCodeInfo & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_generated_code_info() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881747)

<a id="sym-1881451"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 577 · prototype

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_generated_code_info()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881752)

<a id="sym-1881452"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 596 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse_File::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881453"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 597 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse_File::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881454"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 600 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse_File::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const CodeGeneratorResponse_File & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881455"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 622 · function

```
google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse()
```

AST · строки 622–622

```
622 Инициализирует — : CodeGeneratorResponse(nullptr)
622 Пустое тело функции.
```

<a id="sym-1881456"></a>

## google::protobuf::compiler::CodeGeneratorResponse::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 626 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::operator delete(CodeGeneratorResponse * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 626–629

```
627 Вызывает SharedDtor(*msg)
628 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(CodeGeneratorResponse))
```

<a id="sym-1881457"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 633 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881458"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 635 · function

```
google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse(const CodeGeneratorResponse & from)
```

AST · строки 635–635

```
635 Инициализирует — : CodeGeneratorResponse(nullptr, from)
635 Пустое тело функции.
```

<a id="sym-1881459"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 636 · function

```
google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse(CodeGeneratorResponse && from)
```

AST · строки 636–637

```
637 Инициализирует — : CodeGeneratorResponse(nullptr, std::move(from))
637 Пустое тело функции.
```

<a id="sym-1881460"></a>

## google::protobuf::compiler::CodeGeneratorResponse::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 638 · function

```
CodeGeneratorResponse & google::protobuf::compiler::CodeGeneratorResponse::operator =(const CodeGeneratorResponse & from)
```

Границы Ctags · строки 638–641

```
639 Вызывает CopyFrom(from)
640 Возвращает *this
```

<a id="sym-1881461"></a>

## google::protobuf::compiler::CodeGeneratorResponse::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 642 · function

```
CodeGeneratorResponse & google::protobuf::compiler::CodeGeneratorResponse::operator =(CodeGeneratorResponse && from)
```

Границы Ctags · строки 642–650

```
643 Если (this == &from)
643   Возвращает *this
644 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
645   Вызывает InternalSwap(&from)
646 Иначе
647   Вызывает CopyFrom(from)
649 Возвращает *this
```

<a id="sym-1881462"></a>

## google::protobuf::compiler::CodeGeneratorResponse::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 652 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::compiler::CodeGeneratorResponse::unknown_fields() const
```

Границы Ctags · строки 652–655

```
654 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1881463"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 656 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_unknown_fields()
```

AST · строки 656–659

```
658 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1881464"></a>

## google::protobuf::compiler::CodeGeneratorResponse::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 661 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–663

```
662 Возвращает GetDescriptor()
```

<a id="sym-1881465"></a>

## google::protobuf::compiler::CodeGeneratorResponse::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 664 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::GetDescriptor()
```

AST · строки 664–666

```
665 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1881466"></a>

## google::protobuf::compiler::CodeGeneratorResponse::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 667 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::GetReflection()
```

AST · строки 667–669

```
668 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1881467"></a>

## google::protobuf::compiler::CodeGeneratorResponse::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 670 · function

```
const CodeGeneratorResponse & google::protobuf::compiler::CodeGeneratorResponse::default_instance()
```

Границы Ctags · строки 670–673

```
671 Возвращает *reinterpret_cast<const CodeGeneratorResponse*>( &_CodeGeneratorResponse_default_instance_)
```

<a id="sym-1881468"></a>

## google::protobuf::compiler::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 675 · function

```
void google::protobuf::compiler::swap(CodeGeneratorResponse & a,CodeGeneratorResponse & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 675–675

```
675 Вызывает a.Swap(&b)
```

<a id="sym-1881469"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 676 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::Swap(CodeGeneratorResponse * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 676–683

```
677 Если (other == this)
677   Завершает вызов без значения
678 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
679   Вызывает InternalSwap(other)
680 Иначе
681   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1881470"></a>

## google::protobuf::compiler::CodeGeneratorResponse::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 684 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::UnsafeArenaSwap(CodeGeneratorResponse * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 684–688

```
685 Если (other == this)
685   Завершает вызов без значения
686 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
687 Вызывает InternalSwap(other)
```

<a id="sym-1881471"></a>

## google::protobuf::compiler::CodeGeneratorResponse::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 692 · function

```
CodeGeneratorResponse * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 692–694

```
693 Возвращает ::google::protobuf::Message::DefaultConstruct<CodeGeneratorResponse>(arena)
```

<a id="sym-1881472"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 696 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::CopyFrom(const CodeGeneratorResponse & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 639](symbols-1882.md#sym-1881460) · [строка 647](symbols-1882.md#sym-1881461)

<a id="sym-1881473"></a>

## google::protobuf::compiler::CodeGeneratorResponse::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 698 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::MergeFrom(const CodeGeneratorResponse & from)
```

Передаёт управление CodeGeneratorResponse::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 698–698

```
698 Вызывает CodeGeneratorResponse::MergeImpl(*this, from)
```

<a id="sym-1881474"></a>

## google::protobuf::compiler::CodeGeneratorResponse::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 701 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881475"></a>

## google::protobuf::compiler::CodeGeneratorResponse::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 705 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 705–707

```
706 Возвращает true
```

<a id="sym-1881476"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 708 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::compiler::CodeGeneratorResponse::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881477"></a>

## google::protobuf::compiler::CodeGeneratorResponse::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 711 · prototype

```
::size_t google::protobuf::compiler::CodeGeneratorResponse::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881478"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 712 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881479"></a>

## google::protobuf::compiler::CodeGeneratorResponse::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 717 · function

```
::size_t google::protobuf::compiler::CodeGeneratorResponse::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–717

```
717 Возвращает ByteSizeLong(*this)
```

<a id="sym-1881480"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 718 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–722

```
721 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1881481"></a>

## google::protobuf::compiler::CodeGeneratorResponse::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 724 · prototype

```
::size_t google::protobuf::compiler::CodeGeneratorResponse::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881479)

<a id="sym-1881482"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 725 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881480)

<a id="sym-1881483"></a>

## google::protobuf::compiler::CodeGeneratorResponse::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 729 · function

```
int google::protobuf::compiler::CodeGeneratorResponse::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–729

```
729 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1881484"></a>

## google::protobuf::compiler::CodeGeneratorResponse::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 732 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881485"></a>

## google::protobuf::compiler::CodeGeneratorResponse::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 733 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 627](symbols-1882.md#sym-1881456)

<a id="sym-1881486"></a>

## google::protobuf::compiler::CodeGeneratorResponse::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 734 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::InternalSwap(CodeGeneratorResponse * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 645](symbols-1882.md#sym-1881461) · [строка 679](symbols-1882.md#sym-1881469) · [строка 687](symbols-1882.md#sym-1881470)

<a id="sym-1881487"></a>

## google::protobuf::compiler::CodeGeneratorResponse::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 738 · function

```
::absl::string_view google::protobuf::compiler::CodeGeneratorResponse::FullMessageName()
```

AST · строки 738–738

```
738 Возвращает "google.protobuf.compiler.CodeGeneratorResponse"
```

<a id="sym-1881488"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 741 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881489"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 742 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const CodeGeneratorResponse & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881490"></a>

## google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 743 · function

```
google::protobuf::compiler::CodeGeneratorResponse::CodeGeneratorResponse(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,CodeGeneratorResponse && from)
```

Границы Ctags · строки 743–747

```
746 Записывает в *this значение ::std::move(from)
```

<a id="sym-1881491"></a>

## google::protobuf::compiler::CodeGeneratorResponse::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 748 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881492"></a>

## google::protobuf::compiler::CodeGeneratorResponse::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 749 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881493"></a>

## google::protobuf::compiler::CodeGeneratorResponse::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 752 · prototype

```
auto google::protobuf::compiler::CodeGeneratorResponse::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881494"></a>

## google::protobuf::compiler::CodeGeneratorResponse::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 755 · prototype

```
auto google::protobuf::compiler::CodeGeneratorResponse::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881495"></a>

## google::protobuf::compiler::CodeGeneratorResponse::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 757 · prototype

```
::google::protobuf::Metadata google::protobuf::compiler::CodeGeneratorResponse::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881496"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Feature_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 764 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::Feature_IsValid(int value)
```

Возвращает результат CodeGeneratorResponse_Feature_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–766

```
765 Возвращает CodeGeneratorResponse_Feature_IsValid(value)
```

<a id="sym-1881497"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Feature_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 770 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::Feature_descriptor()
```

Возвращает результат CodeGeneratorResponse_Feature_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–772

```
771 Возвращает CodeGeneratorResponse_Feature_descriptor()
```

<a id="sym-1881498"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Feature_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 774 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse::Feature_Name(T value)
```

Возвращает результат CodeGeneratorResponse_Feature_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 774–776

```
775 Возвращает CodeGeneratorResponse_Feature_Name(value)
```

<a id="sym-1881499"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Feature_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 777 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::Feature_Parse(absl::string_view name,Feature * PROTOBUF_NONNULL value)
```

Возвращает результат CodeGeneratorResponse_Feature_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает CodeGeneratorResponse_Feature_Parse(name, value)
```

<a id="sym-1881500"></a>

## google::protobuf::compiler::CodeGeneratorResponse::file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 791 · prototype

```
int google::protobuf::compiler::CodeGeneratorResponse::file_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881784)

Комментарий исходника

```
repeated .google.protobuf.compiler.CodeGeneratorResponse.File file = 15;
```

<a id="sym-1881501"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 793 · prototype

```
int google::protobuf::compiler::CodeGeneratorResponse::_internal_file_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881783)

<a id="sym-1881502"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 796 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881785)

<a id="sym-1881503"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 797 · prototype

```
::google::protobuf::compiler::CodeGeneratorResponse_File * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_file(int index)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881786)

<a id="sym-1881504"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 798 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881787)

<a id="sym-1881505"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 801 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> & google::protobuf::compiler::CodeGeneratorResponse::_internal_file() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881791)

<a id="sym-1881506"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 802 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881792)

<a id="sym-1881507"></a>

## google::protobuf::compiler::CodeGeneratorResponse::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 804 · prototype

```
const::google::protobuf::compiler::CodeGeneratorResponse_File & google::protobuf::compiler::CodeGeneratorResponse::file(int index) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881788)

<a id="sym-1881508"></a>

## google::protobuf::compiler::CodeGeneratorResponse::add_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 805 · prototype

```
::google::protobuf::compiler::CodeGeneratorResponse_File * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::add_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881789)

<a id="sym-1881509"></a>

## google::protobuf::compiler::CodeGeneratorResponse::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 806 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> & google::protobuf::compiler::CodeGeneratorResponse::file() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881790)

<a id="sym-1881510"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 808 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_error() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881755)

Комментарий исходника

```
optional string error = 1;
```

<a id="sym-1881511"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 809 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_error()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881756)

<a id="sym-1881512"></a>

## google::protobuf::compiler::CodeGeneratorResponse::error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 810 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse::error() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881757)

<a id="sym-1881513"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 812 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::set_error(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881514"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 813 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_error()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881759)

<a id="sym-1881515"></a>

## google::protobuf::compiler::CodeGeneratorResponse::release_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 814 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse::release_error()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881763)

<a id="sym-1881516"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_allocated_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 815 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::set_allocated_error(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881764)

<a id="sym-1881517"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 818 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse::_internal_error() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881760)

<a id="sym-1881518"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 819 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_error(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881519"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 820 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_error()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881762)

<a id="sym-1881520"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 824 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_supported_features() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881765)

Комментарий исходника

```
optional uint64 supported_features = 2;
```

<a id="sym-1881521"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 825 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_supported_features()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881766)

<a id="sym-1881522"></a>

## google::protobuf::compiler::CodeGeneratorResponse::supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 826 · prototype

```
::uint64_t google::protobuf::compiler::CodeGeneratorResponse::supported_features() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881767)

<a id="sym-1881523"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 827 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::set_supported_features(::uint64_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881768)

<a id="sym-1881524"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 830 · prototype

```
::uint64_t google::protobuf::compiler::CodeGeneratorResponse::_internal_supported_features() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881769)

<a id="sym-1881525"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 831 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_supported_features(::uint64_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881770)

<a id="sym-1881526"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 835 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_minimum_edition() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881771)

Комментарий исходника

```
optional int32 minimum_edition = 3;
```

<a id="sym-1881527"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 836 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_minimum_edition()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881772)

<a id="sym-1881528"></a>

## google::protobuf::compiler::CodeGeneratorResponse::minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 837 · prototype

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::minimum_edition() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881773)

<a id="sym-1881529"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 838 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::set_minimum_edition(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881774)

<a id="sym-1881530"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 841 · prototype

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::_internal_minimum_edition() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881775)

<a id="sym-1881531"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 842 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_minimum_edition(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881776)

<a id="sym-1881532"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 846 · prototype

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_maximum_edition() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881777)

Комментарий исходника

```
optional int32 maximum_edition = 4;
```

<a id="sym-1881533"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 847 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_maximum_edition()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881778)

<a id="sym-1881534"></a>

## google::protobuf::compiler::CodeGeneratorResponse::maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 848 · prototype

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::maximum_edition() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881779)

<a id="sym-1881535"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 849 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::set_maximum_edition(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881780)

<a id="sym-1881536"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 852 · prototype

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::_internal_maximum_edition() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881781)

<a id="sym-1881537"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 853 · prototype

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_maximum_edition(::int32_t value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881782)

<a id="sym-1881538"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 872 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881539"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 873 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881540"></a>

## google::protobuf::compiler::CodeGeneratorResponse::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 876 · prototype

```
google::protobuf::compiler::CodeGeneratorResponse::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const CodeGeneratorResponse & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881541"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 899 · function

```
google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest()
```

AST · строки 899–899

```
899 Инициализирует — : CodeGeneratorRequest(nullptr)
899 Пустое тело функции.
```

<a id="sym-1881542"></a>

## google::protobuf::compiler::CodeGeneratorRequest::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 903 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::operator delete(CodeGeneratorRequest * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 903–906

```
904 Вызывает SharedDtor(*msg)
905 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(CodeGeneratorRequest))
```

<a id="sym-1881543"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 910 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881544"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 912 · function

```
google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest(const CodeGeneratorRequest & from)
```

AST · строки 912–912

```
912 Инициализирует — : CodeGeneratorRequest(nullptr, from)
912 Пустое тело функции.
```

<a id="sym-1881545"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 913 · function

```
google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest(CodeGeneratorRequest && from)
```

AST · строки 913–914

```
914 Инициализирует — : CodeGeneratorRequest(nullptr, std::move(from))
914 Пустое тело функции.
```

<a id="sym-1881546"></a>

## google::protobuf::compiler::CodeGeneratorRequest::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 915 · function

```
CodeGeneratorRequest & google::protobuf::compiler::CodeGeneratorRequest::operator =(const CodeGeneratorRequest & from)
```

Границы Ctags · строки 915–918

```
916 Вызывает CopyFrom(from)
917 Возвращает *this
```

<a id="sym-1881547"></a>

## google::protobuf::compiler::CodeGeneratorRequest::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 919 · function

```
CodeGeneratorRequest & google::protobuf::compiler::CodeGeneratorRequest::operator =(CodeGeneratorRequest && from)
```

Границы Ctags · строки 919–927

```
920 Если (this == &from)
920   Возвращает *this
921 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
922   Вызывает InternalSwap(&from)
923 Иначе
924   Вызывает CopyFrom(from)
926 Возвращает *this
```

<a id="sym-1881548"></a>

## google::protobuf::compiler::CodeGeneratorRequest::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 929 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::compiler::CodeGeneratorRequest::unknown_fields() const
```

Границы Ctags · строки 929–932

```
931 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1881549"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 933 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_unknown_fields()
```

AST · строки 933–936

```
935 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1881550"></a>

## google::protobuf::compiler::CodeGeneratorRequest::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 938 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–940

```
939 Возвращает GetDescriptor()
```

<a id="sym-1881551"></a>

## google::protobuf::compiler::CodeGeneratorRequest::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 941 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::GetDescriptor()
```

AST · строки 941–943

```
942 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1881552"></a>

## google::protobuf::compiler::CodeGeneratorRequest::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 944 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::GetReflection()
```

AST · строки 944–946

```
945 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1881553"></a>

## google::protobuf::compiler::CodeGeneratorRequest::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 947 · function

```
const CodeGeneratorRequest & google::protobuf::compiler::CodeGeneratorRequest::default_instance()
```

Границы Ctags · строки 947–950

```
948 Возвращает *reinterpret_cast<const CodeGeneratorRequest*>( &_CodeGeneratorRequest_default_instance_)
```

<a id="sym-1881554"></a>

## google::protobuf::compiler::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 952 · function

```
void google::protobuf::compiler::swap(CodeGeneratorRequest & a,CodeGeneratorRequest & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 952–952

```
952 Вызывает a.Swap(&b)
```

<a id="sym-1881555"></a>

## google::protobuf::compiler::CodeGeneratorRequest::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 953 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::Swap(CodeGeneratorRequest * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 953–960

```
954 Если (other == this)
954   Завершает вызов без значения
955 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
956   Вызывает InternalSwap(other)
957 Иначе
958   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1881556"></a>

## google::protobuf::compiler::CodeGeneratorRequest::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 961 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::UnsafeArenaSwap(CodeGeneratorRequest * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 961–965

```
962 Если (other == this)
962   Завершает вызов без значения
963 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
964 Вызывает InternalSwap(other)
```

<a id="sym-1881557"></a>

## google::protobuf::compiler::CodeGeneratorRequest::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 969 · function

```
CodeGeneratorRequest * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 969–971

```
970 Возвращает ::google::protobuf::Message::DefaultConstruct<CodeGeneratorRequest>(arena)
```

<a id="sym-1881558"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 973 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::CopyFrom(const CodeGeneratorRequest & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 916](symbols-1882.md#sym-1881546) · [строка 924](symbols-1882.md#sym-1881547)

<a id="sym-1881559"></a>

## google::protobuf::compiler::CodeGeneratorRequest::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 975 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::MergeFrom(const CodeGeneratorRequest & from)
```

Передаёт управление CodeGeneratorRequest::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 975–975

```
975 Вызывает CodeGeneratorRequest::MergeImpl(*this, from)
```

<a id="sym-1881560"></a>

## google::protobuf::compiler::CodeGeneratorRequest::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 978 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881561"></a>

## google::protobuf::compiler::CodeGeneratorRequest::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 982 · function

```
bool google::protobuf::compiler::CodeGeneratorRequest::IsInitialized() const
```

Возвращает результат IsInitializedImpl с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–984

```
983 Возвращает IsInitializedImpl(*this)
```

<a id="sym-1881562"></a>

## google::protobuf::compiler::CodeGeneratorRequest::IsInitializedImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 987 · prototype

```
bool google::protobuf::compiler::CodeGeneratorRequest::IsInitializedImpl(const MessageLite & msg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 983](symbols-1882.md#sym-1881561)

<a id="sym-1881563"></a>

## google::protobuf::compiler::CodeGeneratorRequest::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 990 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::compiler::CodeGeneratorRequest::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881564"></a>

## google::protobuf::compiler::CodeGeneratorRequest::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 993 · prototype

```
::size_t google::protobuf::compiler::CodeGeneratorRequest::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881565"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 994 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881566"></a>

## google::protobuf::compiler::CodeGeneratorRequest::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 999 · function

```
::size_t google::protobuf::compiler::CodeGeneratorRequest::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–999

```
999 Возвращает ByteSizeLong(*this)
```

<a id="sym-1881567"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1000 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1004

```
1003 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1881568"></a>

## google::protobuf::compiler::CodeGeneratorRequest::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1006 · prototype

```
::size_t google::protobuf::compiler::CodeGeneratorRequest::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881566)

<a id="sym-1881569"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1007 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881567)

<a id="sym-1881570"></a>

## google::protobuf::compiler::CodeGeneratorRequest::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1011 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1011–1011

```
1011 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1881571"></a>

## google::protobuf::compiler::CodeGeneratorRequest::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1014 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881572"></a>

## google::protobuf::compiler::CodeGeneratorRequest::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1015 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 904](symbols-1882.md#sym-1881542)

<a id="sym-1881573"></a>

## google::protobuf::compiler::CodeGeneratorRequest::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1016 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::InternalSwap(CodeGeneratorRequest * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 922](symbols-1882.md#sym-1881547) · [строка 956](symbols-1882.md#sym-1881555) · [строка 964](symbols-1882.md#sym-1881556)

<a id="sym-1881574"></a>

## google::protobuf::compiler::CodeGeneratorRequest::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1020 · function

```
::absl::string_view google::protobuf::compiler::CodeGeneratorRequest::FullMessageName()
```

AST · строки 1020–1020

```
1020 Возвращает "google.protobuf.compiler.CodeGeneratorRequest"
```

<a id="sym-1881575"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1023 · prototype

```
google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881576"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1024 · prototype

```
google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const CodeGeneratorRequest & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881577"></a>

## google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1025 · function

```
google::protobuf::compiler::CodeGeneratorRequest::CodeGeneratorRequest(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,CodeGeneratorRequest && from)
```

Границы Ctags · строки 1025–1029

```
1028 Записывает в *this значение ::std::move(from)
```

<a id="sym-1881578"></a>

## google::protobuf::compiler::CodeGeneratorRequest::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1030 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881579"></a>

## google::protobuf::compiler::CodeGeneratorRequest::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1031 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881580"></a>

## google::protobuf::compiler::CodeGeneratorRequest::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1034 · prototype

```
auto google::protobuf::compiler::CodeGeneratorRequest::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881581"></a>

## google::protobuf::compiler::CodeGeneratorRequest::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1037 · prototype

```
auto google::protobuf::compiler::CodeGeneratorRequest::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881582"></a>

## google::protobuf::compiler::CodeGeneratorRequest::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1039 · prototype

```
::google::protobuf::Metadata google::protobuf::compiler::CodeGeneratorRequest::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881583"></a>

## google::protobuf::compiler::CodeGeneratorRequest::file_to_generate_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1051 · prototype

```
int google::protobuf::compiler::CodeGeneratorRequest::file_to_generate_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881667)

Комментарий исходника

```
repeated string file_to_generate = 1;
```

<a id="sym-1881584"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1053 · prototype

```
int google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881666)

<a id="sym-1881585"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1056 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_file_to_generate()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881668)

<a id="sym-1881586"></a>

## google::protobuf::compiler::CodeGeneratorRequest::file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1057 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorRequest::file_to_generate(int index) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881670)

<a id="sym-1881587"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1058 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate(int index)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881671)

<a id="sym-1881588"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1060 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::set_file_to_generate(int index,Arg_ && value,Args_...args)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881672)

<a id="sym-1881589"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1061 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881669)

<a id="sym-1881590"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1063 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate(Arg_ && value,Args_...args)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881673)

<a id="sym-1881591"></a>

## google::protobuf::compiler::CodeGeneratorRequest::file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1064 · prototype

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::compiler::CodeGeneratorRequest::file_to_generate() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881674)

<a id="sym-1881592"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1065 · prototype

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881675)

<a id="sym-1881593"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1068 · prototype

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881676)

<a id="sym-1881594"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1069 · prototype

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_file_to_generate()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881677)

<a id="sym-1881595"></a>

## google::protobuf::compiler::CodeGeneratorRequest::proto_file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1073 · prototype

```
int google::protobuf::compiler::CodeGeneratorRequest::proto_file_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881689)

Комментарий исходника

```
repeated .google.protobuf.FileDescriptorProto proto_file = 15;
```

<a id="sym-1881596"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1075 · prototype

```
int google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881688)

<a id="sym-1881597"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1078 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_proto_file()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881598"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1079 · prototype

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file(int index)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881690)

<a id="sym-1881599"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1080 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881691)

<a id="sym-1881600"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1083 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881695)

<a id="sym-1881601"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1084 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_proto_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881696)

<a id="sym-1881602"></a>

## google::protobuf::compiler::CodeGeneratorRequest::proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1086 · prototype

```
const::google::protobuf::FileDescriptorProto & google::protobuf::compiler::CodeGeneratorRequest::proto_file(int index) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881692)

<a id="sym-1881603"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1087 · prototype

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::add_proto_file()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881693)

<a id="sym-1881604"></a>

## google::protobuf::compiler::CodeGeneratorRequest::proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1088 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::proto_file() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881694)

<a id="sym-1881605"></a>

## google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1090 · prototype

```
int google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881698)

Комментарий исходника

```
repeated .google.protobuf.FileDescriptorProto source_file_descriptors = 17;
```

<a id="sym-1881606"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1092 · prototype

```
int google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors_size() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881697)

<a id="sym-1881607"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1095 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_source_file_descriptors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881608"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1096 · prototype

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors(int index)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881699)

<a id="sym-1881609"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1097 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881700)

<a id="sym-1881610"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1100 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881704)

<a id="sym-1881611"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1101 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_source_file_descriptors()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881705)

<a id="sym-1881612"></a>

## google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1103 · prototype

```
const::google::protobuf::FileDescriptorProto & google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors(int index) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881701)

<a id="sym-1881613"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1104 · prototype

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::add_source_file_descriptors()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881702)

<a id="sym-1881614"></a>

## google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1105 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881703)

<a id="sym-1881615"></a>

## google::protobuf::compiler::CodeGeneratorRequest::has_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1107 · prototype

```
bool google::protobuf::compiler::CodeGeneratorRequest::has_parameter() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881678)

Комментарий исходника

```
optional string parameter = 2;
```

<a id="sym-1881616"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1108 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_parameter()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881679)

<a id="sym-1881617"></a>

## google::protobuf::compiler::CodeGeneratorRequest::parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1109 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorRequest::parameter() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881680)

<a id="sym-1881618"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1111 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::set_parameter(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881619"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1112 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_parameter()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881682)

<a id="sym-1881620"></a>

## google::protobuf::compiler::CodeGeneratorRequest::release_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1113 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorRequest::release_parameter()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881686)

<a id="sym-1881621"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_allocated_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1114 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::set_allocated_parameter(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881687)

<a id="sym-1881622"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1117 · prototype

```
const std::string & google::protobuf::compiler::CodeGeneratorRequest::_internal_parameter() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881683)

<a id="sym-1881623"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_set_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1118 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorRequest::_internal_set_parameter(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881624"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1119 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_parameter()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881685)

<a id="sym-1881625"></a>

## google::protobuf::compiler::CodeGeneratorRequest::has_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1123 · prototype

```
bool google::protobuf::compiler::CodeGeneratorRequest::has_compiler_version() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881706)

Комментарий исходника

```
optional .google.protobuf.compiler.Version compiler_version = 3;
```

<a id="sym-1881626"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1124 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_compiler_version()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881707)

<a id="sym-1881627"></a>

## google::protobuf::compiler::CodeGeneratorRequest::compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1125 · prototype

```
const::google::protobuf::compiler::Version & google::protobuf::compiler::CodeGeneratorRequest::compiler_version() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881709)

<a id="sym-1881628"></a>

## google::protobuf::compiler::CodeGeneratorRequest::release_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1126 · prototype

```
::google::protobuf::compiler::Version * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorRequest::release_compiler_version()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881711)

<a id="sym-1881629"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1127 · prototype

```
::google::protobuf::compiler::Version * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_compiler_version()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881714)

<a id="sym-1881630"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_allocated_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1128 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::set_allocated_compiler_version(::google::protobuf::compiler::Version * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881715)

<a id="sym-1881631"></a>

## google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_set_allocated_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1129 · prototype

```
void google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_set_allocated_compiler_version(::google::protobuf::compiler::Version * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881710)

<a id="sym-1881632"></a>

## google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_release_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1130 · prototype

```
::google::protobuf::compiler::Version * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_release_compiler_version()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881712)

<a id="sym-1881633"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1133 · prototype

```
const::google::protobuf::compiler::Version & google::protobuf::compiler::CodeGeneratorRequest::_internal_compiler_version() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881708)

<a id="sym-1881634"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1134 · prototype

```
::google::protobuf::compiler::Version * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_compiler_version()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881713)

<a id="sym-1881635"></a>

## google::protobuf::compiler::CodeGeneratorRequest::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1153 · prototype

```
google::protobuf::compiler::CodeGeneratorRequest::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881636"></a>

## google::protobuf::compiler::CodeGeneratorRequest::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1154 · prototype

```
google::protobuf::compiler::CodeGeneratorRequest::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881637"></a>

## google::protobuf::compiler::CodeGeneratorRequest::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1157 · prototype

```
google::protobuf::compiler::CodeGeneratorRequest::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const CodeGeneratorRequest & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881638"></a>

## google::protobuf::compiler::Version::has_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1193 · function

```
bool google::protobuf::compiler::Version::has_major() const
```

AST · строки 1193–1196

```
1194 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
1195 Возвращает value
```

<a id="sym-1881639"></a>

## google::protobuf::compiler::Version::clear_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1197 · function

```
void google::protobuf::compiler::Version::clear_major()
```

AST · строки 1197–1201

```
1198 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1199 Записывает в _impl_.major_ значение 0
1200 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881640"></a>

## google::protobuf::compiler::Version::major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1202 · function

```
::int32_t google::protobuf::compiler::Version::major() const
```

Возвращает результат _internal_major без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1202–1205

```
1204 Возвращает _internal_major()
```

<a id="sym-1881641"></a>

## google::protobuf::compiler::Version::set_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1206 · function

```
void google::protobuf::compiler::Version::set_major(::int32_t value)
```

AST · строки 1206–1210

```
1207 Вызывает _internal_set_major(value)
1208 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1881642"></a>

## google::protobuf::compiler::Version::_internal_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1211 · function

```
::int32_t google::protobuf::compiler::Version::_internal_major() const
```

AST · строки 1211–1214

```
1212 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1213 Возвращает _impl_.major_
```

<a id="sym-1881643"></a>

## google::protobuf::compiler::Version::_internal_set_major

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1215 · function

```
void google::protobuf::compiler::Version::_internal_set_major(::int32_t value)
```

AST · строки 1215–1218

```
1216 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1217 Записывает в _impl_.major_ значение value
```

<a id="sym-1881644"></a>

## google::protobuf::compiler::Version::has_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1221 · function

```
bool google::protobuf::compiler::Version::has_minor() const
```

AST · строки 1221–1224

```
1222 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
1223 Возвращает value
```

<a id="sym-1881645"></a>

## google::protobuf::compiler::Version::clear_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1225 · function

```
void google::protobuf::compiler::Version::clear_minor()
```

AST · строки 1225–1229

```
1226 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1227 Записывает в _impl_.minor_ значение 0
1228 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1881646"></a>

## google::protobuf::compiler::Version::minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1230 · function

```
::int32_t google::protobuf::compiler::Version::minor() const
```

Возвращает результат _internal_minor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1233

```
1232 Возвращает _internal_minor()
```

<a id="sym-1881647"></a>

## google::protobuf::compiler::Version::set_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1234 · function

```
void google::protobuf::compiler::Version::set_minor(::int32_t value)
```

AST · строки 1234–1238

```
1235 Вызывает _internal_set_minor(value)
1236 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1881648"></a>

## google::protobuf::compiler::Version::_internal_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1239 · function

```
::int32_t google::protobuf::compiler::Version::_internal_minor() const
```

AST · строки 1239–1242

```
1240 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1241 Возвращает _impl_.minor_
```

<a id="sym-1881649"></a>

## google::protobuf::compiler::Version::_internal_set_minor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1243 · function

```
void google::protobuf::compiler::Version::_internal_set_minor(::int32_t value)
```

AST · строки 1243–1246

```
1244 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1245 Записывает в _impl_.minor_ значение value
```

<a id="sym-1881650"></a>

## google::protobuf::compiler::Version::has_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1249 · function

```
bool google::protobuf::compiler::Version::has_patch() const
```

AST · строки 1249–1252

```
1250 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
1251 Возвращает value
```

<a id="sym-1881651"></a>

## google::protobuf::compiler::Version::clear_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1253 · function

```
void google::protobuf::compiler::Version::clear_patch()
```

AST · строки 1253–1257

```
1254 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1255 Записывает в _impl_.patch_ значение 0
1256 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1881652"></a>

## google::protobuf::compiler::Version::patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1258 · function

```
::int32_t google::protobuf::compiler::Version::patch() const
```

Возвращает результат _internal_patch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1261

```
1260 Возвращает _internal_patch()
```

<a id="sym-1881653"></a>

## google::protobuf::compiler::Version::set_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1262 · function

```
void google::protobuf::compiler::Version::set_patch(::int32_t value)
```

AST · строки 1262–1266

```
1263 Вызывает _internal_set_patch(value)
1264 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1881654"></a>

## google::protobuf::compiler::Version::_internal_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1267 · function

```
::int32_t google::protobuf::compiler::Version::_internal_patch() const
```

AST · строки 1267–1270

```
1268 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1269 Возвращает _impl_.patch_
```

<a id="sym-1881655"></a>

## google::protobuf::compiler::Version::_internal_set_patch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1271 · function

```
void google::protobuf::compiler::Version::_internal_set_patch(::int32_t value)
```

AST · строки 1271–1274

```
1272 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1273 Записывает в _impl_.patch_ значение value
```

<a id="sym-1881656"></a>

## google::protobuf::compiler::Version::has_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1277 · function

```
bool google::protobuf::compiler::Version::has_suffix() const
```

AST · строки 1277–1280

```
1278 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
1279 Возвращает value
```

<a id="sym-1881657"></a>

## google::protobuf::compiler::Version::clear_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1281 · function

```
void google::protobuf::compiler::Version::clear_suffix()
```

AST · строки 1281–1285

```
1282 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1283 Вызывает _impl_.suffix_.ClearToEmpty()
1284 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1881658"></a>

## google::protobuf::compiler::Version::suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1286 · function

```
const std::string & google::protobuf::compiler::Version::suffix() const
```

Возвращает результат _internal_suffix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1286–1290

```
1289 Возвращает _internal_suffix()
```

<a id="sym-1881659"></a>

## google::protobuf::compiler::Version::set_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1292 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::Version::set_suffix(Arg_ && arg,Args_...args)
```

AST · строки 1292–1297

```
1293 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1294 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1295 Вызывает _impl_.suffix_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1881660"></a>

## google::protobuf::compiler::Version::mutable_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1298 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::Version::mutable_suffix()
```

AST · строки 1298–1303

```
1300 Объявляет — std::string* _s = _internal_mutable_suffix();
1302 Возвращает _s
```

<a id="sym-1881661"></a>

## google::protobuf::compiler::Version::_internal_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1304 · function

```
const std::string & google::protobuf::compiler::Version::_internal_suffix() const
```

Границы Ctags · строки 1304–1307

```
1305 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1306 Возвращает _impl_.suffix_.Get()
```

<a id="sym-1881662"></a>

## google::protobuf::compiler::Version::_internal_set_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1308 · function

```
void google::protobuf::compiler::Version::_internal_set_suffix(const std::string & value)
```

AST · строки 1308–1312

```
1309 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1310 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1311 Вызывает _impl_.suffix_.Set(value, GetArena())
```

<a id="sym-1881663"></a>

## google::protobuf::compiler::Version::_internal_mutable_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1313 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::Version::_internal_mutable_suffix()
```

AST · строки 1313–1317

```
1314 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1315 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1316 Возвращает _impl_.suffix_.Mutable( GetArena())
```

<a id="sym-1881664"></a>

## google::protobuf::compiler::Version::release_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1318 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::Version::release_suffix()
```

AST · строки 1318–1330

```
1319 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1321 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
1322   Возвращает nullptr
1324 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1325 Объявляет — auto* released = _impl_.suffix_.Release();
1326 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1327   Вызывает _impl_.suffix_.Set("", GetArena())
1329 Возвращает released
```

<a id="sym-1881665"></a>

## google::protobuf::compiler::Version::set_allocated_suffix

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1331 · function

```
void google::protobuf::compiler::Version::set_allocated_suffix(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1331–1343

```
1332 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1333 Если (value != nullptr)
1334   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1335 Иначе
1336   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1338 Вызывает _impl_.suffix_.SetAllocated(value, GetArena())
1339 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.suffix_.IsDefault())
1340   Вызывает _impl_.suffix_.Set("", GetArena())
```

<a id="sym-1881666"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1350 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate_size() const
```

AST · строки 1350–1352

```
1351 Возвращает _internal_file_to_generate().size()
```

<a id="sym-1881667"></a>

## google::protobuf::compiler::CodeGeneratorRequest::file_to_generate_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1353 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::file_to_generate_size() const
```

Возвращает результат _internal_file_to_generate_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1355

```
1354 Возвращает _internal_file_to_generate_size()
```

<a id="sym-1881668"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1356 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_file_to_generate()
```

AST · строки 1356–1359

```
1357 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1358 Вызывает _impl_.file_to_generate_.Clear()
```

<a id="sym-1881669"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1360 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate()
```

Границы Ctags · строки 1360–1366

```
1362 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1363 Объявляет — std::string* _s = _internal_mutable_file_to_generate()->Add();
1365 Возвращает _s
```

<a id="sym-1881670"></a>

## google::protobuf::compiler::CodeGeneratorRequest::file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1367 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorRequest::file_to_generate(int index) const
```

Границы Ctags · строки 1367–1371

```
1370 Возвращает _internal_file_to_generate().Get(index)
```

<a id="sym-1881671"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1372 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate(int index)
```

Границы Ctags · строки 1372–1376

```
1375 Возвращает _internal_mutable_file_to_generate()->Mutable(index)
```

<a id="sym-1881672"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1378 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::set_file_to_generate(int index,Arg_ && value,Args_...args)
```

AST · строки 1378–1382

```
1379 Вызывает ::google::protobuf::internal::AssignToString(*_internal_mutable_file_to_generate()->Mutable(index), std::forward<Arg_>(value), args... )
```

<a id="sym-1881673"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1384 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::add_file_to_generate(Arg_ && value,Args_...args)
```

AST · строки 1384–1390

```
1385 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1386 Вызывает ::google::protobuf::internal::AddToRepeatedPtrField(*_internal_mutable_file_to_generate(), std::forward<Arg_>(value), args... )
```

<a id="sym-1881674"></a>

## google::protobuf::compiler::CodeGeneratorRequest::file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1391 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::compiler::CodeGeneratorRequest::file_to_generate() const
```

Возвращает результат _internal_file_to_generate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1391–1395

```
1394 Возвращает _internal_file_to_generate()
```

<a id="sym-1881675"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1397 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_file_to_generate()
```

Границы Ctags · строки 1397–1401

```
1399 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1400 Возвращает _internal_mutable_file_to_generate()
```

<a id="sym-1881676"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1403 · function

```
const::google::protobuf::RepeatedPtrField<std::string> & google::protobuf::compiler::CodeGeneratorRequest::_internal_file_to_generate() const
```

AST · строки 1403–1406

```
1404 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1405 Возвращает _impl_.file_to_generate_
```

<a id="sym-1881677"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_file_to_generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1408 · function

```
::google::protobuf::RepeatedPtrField<std::string> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_file_to_generate()
```

AST · строки 1408–1411

```
1409 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1410 Возвращает &_impl_.file_to_generate_
```

<a id="sym-1881678"></a>

## google::protobuf::compiler::CodeGeneratorRequest::has_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1414 · function

```
bool google::protobuf::compiler::CodeGeneratorRequest::has_parameter() const
```

AST · строки 1414–1417

```
1415 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
1416 Возвращает value
```

<a id="sym-1881679"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1418 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_parameter()
```

AST · строки 1418–1422

```
1419 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1420 Вызывает _impl_.parameter_.ClearToEmpty()
1421 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1881680"></a>

## google::protobuf::compiler::CodeGeneratorRequest::parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1423 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorRequest::parameter() const
```

Возвращает результат _internal_parameter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1423–1427

```
1426 Возвращает _internal_parameter()
```

<a id="sym-1881681"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1429 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorRequest::set_parameter(Arg_ && arg,Args_...args)
```

AST · строки 1429–1434

```
1430 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1431 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1432 Вызывает _impl_.parameter_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1881682"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1435 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_parameter()
```

Границы Ctags · строки 1435–1440

```
1437 Объявляет — std::string* _s = _internal_mutable_parameter();
1439 Возвращает _s
```

<a id="sym-1881683"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1441 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorRequest::_internal_parameter() const
```

Границы Ctags · строки 1441–1444

```
1442 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1443 Возвращает _impl_.parameter_.Get()
```

<a id="sym-1881684"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_set_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1445 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::_internal_set_parameter(const std::string & value)
```

AST · строки 1445–1449

```
1446 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1447 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1448 Вызывает _impl_.parameter_.Set(value, GetArena())
```

<a id="sym-1881685"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1450 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_parameter()
```

Границы Ctags · строки 1450–1454

```
1451 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1452 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1453 Возвращает _impl_.parameter_.Mutable( GetArena())
```

<a id="sym-1881686"></a>

## google::protobuf::compiler::CodeGeneratorRequest::release_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1455 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorRequest::release_parameter()
```

Границы Ctags · строки 1455–1467

```
1456 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1458 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
1459   Возвращает nullptr
1461 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1462 Объявляет — auto* released = _impl_.parameter_.Release();
1463 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1464   Вызывает _impl_.parameter_.Set("", GetArena())
1466 Возвращает released
```

<a id="sym-1881687"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_allocated_parameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1468 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::set_allocated_parameter(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1468–1480

```
1469 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1470 Если (value != nullptr)
1471   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1472 Иначе
1473   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1475 Вызывает _impl_.parameter_.SetAllocated(value, GetArena())
1476 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.parameter_.IsDefault())
1477   Вызывает _impl_.parameter_.Set("", GetArena())
```

<a id="sym-1881688"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1483 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file_size() const
```

AST · строки 1483–1485

```
1484 Возвращает _internal_proto_file().size()
```

<a id="sym-1881689"></a>

## google::protobuf::compiler::CodeGeneratorRequest::proto_file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1486 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::proto_file_size() const
```

Возвращает результат _internal_proto_file_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1488

```
1487 Возвращает _internal_proto_file_size()
```

<a id="sym-1881690"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1489 · function

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file(int index)
```

Границы Ctags · строки 1489–1493

```
1492 Возвращает _internal_mutable_proto_file()->Mutable(index)
```

<a id="sym-1881691"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1494 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_proto_file()
```

Границы Ctags · строки 1494–1499

```
1497 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1498 Возвращает _internal_mutable_proto_file()
```

<a id="sym-1881692"></a>

## google::protobuf::compiler::CodeGeneratorRequest::proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1500 · function

```
const::google::protobuf::FileDescriptorProto & google::protobuf::compiler::CodeGeneratorRequest::proto_file(int index) const
```

Границы Ctags · строки 1500–1504

```
1503 Возвращает _internal_proto_file().Get(index)
```

<a id="sym-1881693"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1505 · function

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::add_proto_file()
```

Границы Ctags · строки 1505–1511

```
1507 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1508 Объявляет — ::google::protobuf::FileDescriptorProto* _add = _internal_mutable_proto_file()->Add();
1510 Возвращает _add
```

<a id="sym-1881694"></a>

## google::protobuf::compiler::CodeGeneratorRequest::proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1512 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::proto_file() const
```

Возвращает результат _internal_proto_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1512–1516

```
1515 Возвращает _internal_proto_file()
```

<a id="sym-1881695"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1518 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::_internal_proto_file() const
```

AST · строки 1518–1521

```
1519 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1520 Возвращает _impl_.proto_file_
```

<a id="sym-1881696"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_proto_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1523 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_proto_file()
```

AST · строки 1523–1526

```
1524 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1525 Возвращает &_impl_.proto_file_
```

<a id="sym-1881697"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1529 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors_size() const
```

AST · строки 1529–1531

```
1530 Возвращает _internal_source_file_descriptors().size()
```

<a id="sym-1881698"></a>

## google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1532 · function

```
int google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors_size() const
```

Возвращает результат _internal_source_file_descriptors_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1532–1534

```
1533 Возвращает _internal_source_file_descriptors_size()
```

<a id="sym-1881699"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1535 · function

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors(int index)
```

Границы Ctags · строки 1535–1539

```
1538 Возвращает _internal_mutable_source_file_descriptors()->Mutable(index)
```

<a id="sym-1881700"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1540 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_source_file_descriptors()
```

Границы Ctags · строки 1540–1545

```
1543 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1544 Возвращает _internal_mutable_source_file_descriptors()
```

<a id="sym-1881701"></a>

## google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1546 · function

```
const::google::protobuf::FileDescriptorProto & google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors(int index) const
```

Границы Ctags · строки 1546–1550

```
1549 Возвращает _internal_source_file_descriptors().Get(index)
```

<a id="sym-1881702"></a>

## google::protobuf::compiler::CodeGeneratorRequest::add_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1551 · function

```
::google::protobuf::FileDescriptorProto * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::add_source_file_descriptors()
```

Границы Ctags · строки 1551–1557

```
1553 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1554 Объявляет — ::google::protobuf::FileDescriptorProto* _add = _internal_mutable_source_file_descriptors()->Add();
1556 Возвращает _add
```

<a id="sym-1881703"></a>

## google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1558 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::source_file_descriptors() const
```

Возвращает результат _internal_source_file_descriptors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1558–1562

```
1561 Возвращает _internal_source_file_descriptors()
```

<a id="sym-1881704"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1564 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> & google::protobuf::compiler::CodeGeneratorRequest::_internal_source_file_descriptors() const
```

AST · строки 1564–1567

```
1565 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1566 Возвращает _impl_.source_file_descriptors_
```

<a id="sym-1881705"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_source_file_descriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1569 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::FileDescriptorProto> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_source_file_descriptors()
```

AST · строки 1569–1572

```
1570 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1571 Возвращает &_impl_.source_file_descriptors_
```

<a id="sym-1881706"></a>

## google::protobuf::compiler::CodeGeneratorRequest::has_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1575 · function

```
bool google::protobuf::compiler::CodeGeneratorRequest::has_compiler_version() const
```

AST · строки 1575–1579

```
1576 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
1577 Вызывает PROTOBUF_ASSUME(!value || _impl_.compiler_version_ != nullptr)
1578 Возвращает value
```

<a id="sym-1881707"></a>

## google::protobuf::compiler::CodeGeneratorRequest::clear_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1580 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::clear_compiler_version()
```

AST · строки 1580–1584

```
1581 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1582 Если (_impl_.compiler_version_ != nullptr)
1582   Вызывает _impl_.compiler_version_->Clear()
1583 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881708"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1585 · function

```
const::google::protobuf::compiler::Version & google::protobuf::compiler::CodeGeneratorRequest::_internal_compiler_version() const
```

Границы Ctags · строки 1585–1589

```
1586 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1587 Объявляет — const ::google::protobuf::compiler::Version* p = _impl_.compiler_version_;
1588 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::compiler::Version&>(::google::protobuf::compiler::_Version_default_instance_)
```

<a id="sym-1881709"></a>

## google::protobuf::compiler::CodeGeneratorRequest::compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1590 · function

```
const::google::protobuf::compiler::Version & google::protobuf::compiler::CodeGeneratorRequest::compiler_version() const
```

Возвращает результат _internal_compiler_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1590–1593

```
1592 Возвращает _internal_compiler_version()
```

<a id="sym-1881710"></a>

## google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_set_allocated_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1594 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_set_allocated_compiler_version(::google::protobuf::compiler::Version * PROTOBUF_NULLABLE value)
```

AST · строки 1594–1607

```
1596 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1597 Если (GetArena() == nullptr)
1598   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.compiler_version_)
1600 Записывает в _impl_.compiler_version_ значение reinterpret_cast<::google::protobuf::compiler::Version*>(value)
1601 Если (value != nullptr)
1602   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1603 Иначе
1604   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881711"></a>

## google::protobuf::compiler::CodeGeneratorRequest::release_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1608 · function

```
::google::protobuf::compiler::Version * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorRequest::release_compiler_version()
```

Границы Ctags · строки 1608–1626

```
1609 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1611 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1612 Объявляет — ::google::protobuf::compiler::Version* released = _impl_.compiler_version_;
1613 Записывает в _impl_.compiler_version_ значение nullptr
1614 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
1615   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
1616   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
1617   Если (GetArena() == nullptr)
1618     Операция — delete old
1620 Иначе
1621   Если (GetArena() != nullptr)
1622     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
1625 Возвращает released
```

<a id="sym-1881712"></a>

## google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_release_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1627 · function

```
::google::protobuf::compiler::Version * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorRequest::unsafe_arena_release_compiler_version()
```

Границы Ctags · строки 1627–1635

```
1628 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1631 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1632 Объявляет — ::google::protobuf::compiler::Version* temp = _impl_.compiler_version_;
1633 Записывает в _impl_.compiler_version_ значение nullptr
1634 Возвращает temp
```

<a id="sym-1881713"></a>

## google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1636 · function

```
::google::protobuf::compiler::Version * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::_internal_mutable_compiler_version()
```

Границы Ctags · строки 1636–1643

```
1637 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1638 Если (_impl_.compiler_version_ == nullptr)
1639   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::compiler::Version>(GetArena());
1640   Записывает в _impl_.compiler_version_ значение reinterpret_cast<::google::protobuf::compiler::Version*>(p)
1642 Возвращает _impl_.compiler_version_
```

<a id="sym-1881714"></a>

## google::protobuf::compiler::CodeGeneratorRequest::mutable_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1644 · function

```
::google::protobuf::compiler::Version * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorRequest::mutable_compiler_version()
```

Границы Ctags · строки 1644–1650

```
1646 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1647 Объявляет — ::google::protobuf::compiler::Version* _msg = _internal_mutable_compiler_version();
1649 Возвращает _msg
```

<a id="sym-1881715"></a>

## google::protobuf::compiler::CodeGeneratorRequest::set_allocated_compiler_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1651 · function

```
void google::protobuf::compiler::CodeGeneratorRequest::set_allocated_compiler_version(::google::protobuf::compiler::Version * PROTOBUF_NULLABLE value)
```

AST · строки 1651–1670

```
1652 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
1653 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1654 Если (message_arena == nullptr)
1655   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.compiler_version_)
1658 Если (value != nullptr)
1659   Объявляет — ::google::protobuf::Arena* submessage_arena = value->GetArena();
1660   Если (message_arena != submessage_arena)
1661     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
1663   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1664 Иначе
1665   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1668 Записывает в _impl_.compiler_version_ значение reinterpret_cast<::google::protobuf::compiler::Version*>(value)
```

<a id="sym-1881716"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1677 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_name() const
```

AST · строки 1677–1680

```
1678 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
1679 Возвращает value
```

<a id="sym-1881717"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1681 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_name()
```

AST · строки 1681–1685

```
1682 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1683 Вызывает _impl_.name_.ClearToEmpty()
1684 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1881718"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1686 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1686–1690

```
1689 Возвращает _internal_name()
```

<a id="sym-1881719"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1692 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse_File::set_name(Arg_ && arg,Args_...args)
```

AST · строки 1692–1697

```
1693 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1694 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1695 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1881720"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1698 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_name()
```

Границы Ctags · строки 1698–1703

```
1700 Объявляет — std::string* _s = _internal_mutable_name();
1702 Возвращает _s
```

<a id="sym-1881721"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1704 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_name() const
```

Границы Ctags · строки 1704–1707

```
1705 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1706 Возвращает _impl_.name_.Get()
```

<a id="sym-1881722"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1708 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_name(const std::string & value)
```

AST · строки 1708–1712

```
1709 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1710 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1711 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1881723"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1713 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_name()
```

Границы Ctags · строки 1713–1717

```
1714 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1715 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1716 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1881724"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1718 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_name()
```

Границы Ctags · строки 1718–1730

```
1719 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1721 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
1722   Возвращает nullptr
1724 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1725 Объявляет — auto* released = _impl_.name_.Release();
1726 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1727   Вызывает _impl_.name_.Set("", GetArena())
1729 Возвращает released
```

<a id="sym-1881725"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1731 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1731–1743

```
1732 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1733 Если (value != nullptr)
1734   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1735 Иначе
1736   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1738 Вызывает _impl_.name_.SetAllocated(value, GetArena())
1739 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
1740   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1881726"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1746 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_insertion_point() const
```

AST · строки 1746–1749

```
1747 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
1748 Возвращает value
```

<a id="sym-1881727"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1750 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_insertion_point()
```

AST · строки 1750–1754

```
1751 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1752 Вызывает _impl_.insertion_point_.ClearToEmpty()
1753 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881728"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1755 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::insertion_point() const
```

Возвращает результат _internal_insertion_point без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1755–1759

```
1758 Возвращает _internal_insertion_point()
```

<a id="sym-1881729"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1761 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse_File::set_insertion_point(Arg_ && arg,Args_...args)
```

AST · строки 1761–1766

```
1762 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1763 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1764 Вызывает _impl_.insertion_point_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1881730"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1767 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_insertion_point()
```

Границы Ctags · строки 1767–1772

```
1769 Объявляет — std::string* _s = _internal_mutable_insertion_point();
1771 Возвращает _s
```

<a id="sym-1881731"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1773 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_insertion_point() const
```

Границы Ctags · строки 1773–1776

```
1774 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1775 Возвращает _impl_.insertion_point_.Get()
```

<a id="sym-1881732"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1777 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_insertion_point(const std::string & value)
```

AST · строки 1777–1781

```
1778 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1779 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1780 Вызывает _impl_.insertion_point_.Set(value, GetArena())
```

<a id="sym-1881733"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1782 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_insertion_point()
```

Границы Ctags · строки 1782–1786

```
1783 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1784 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1785 Возвращает _impl_.insertion_point_.Mutable( GetArena())
```

<a id="sym-1881734"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1787 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_insertion_point()
```

Границы Ctags · строки 1787–1799

```
1788 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1790 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
1791   Возвращает nullptr
1793 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1794 Объявляет — auto* released = _impl_.insertion_point_.Release();
1795 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1796   Вызывает _impl_.insertion_point_.Set("", GetArena())
1798 Возвращает released
```

<a id="sym-1881735"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_insertion_point

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1800 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_insertion_point(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1800–1812

```
1801 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1802 Если (value != nullptr)
1803   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1804 Иначе
1805   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1807 Вызывает _impl_.insertion_point_.SetAllocated(value, GetArena())
1808 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.insertion_point_.IsDefault())
1809   Вызывает _impl_.insertion_point_.Set("", GetArena())
```

<a id="sym-1881736"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1815 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_content() const
```

AST · строки 1815–1818

```
1816 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
1817 Возвращает value
```

<a id="sym-1881737"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::clear_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1819 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::clear_content()
```

AST · строки 1819–1823

```
1820 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1821 Вызывает _impl_.content_.ClearToEmpty()
1822 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1881738"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1824 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::content() const
```

Возвращает результат _internal_content без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1824–1828

```
1827 Возвращает _internal_content()
```

<a id="sym-1881739"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1830 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse_File::set_content(Arg_ && arg,Args_...args)
```

AST · строки 1830–1835

```
1831 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1832 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1833 Вызывает _impl_.content_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1881740"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1836 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_content()
```

Границы Ctags · строки 1836–1841

```
1838 Объявляет — std::string* _s = _internal_mutable_content();
1840 Возвращает _s
```

<a id="sym-1881741"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1842 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_content() const
```

Границы Ctags · строки 1842–1845

```
1843 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1844 Возвращает _impl_.content_.Get()
```

<a id="sym-1881742"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1846 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::_internal_set_content(const std::string & value)
```

AST · строки 1846–1850

```
1847 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1848 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1849 Вызывает _impl_.content_.Set(value, GetArena())
```

<a id="sym-1881743"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1851 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_content()
```

Границы Ctags · строки 1851–1855

```
1852 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1853 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1854 Возвращает _impl_.content_.Mutable( GetArena())
```

<a id="sym-1881744"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1856 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_content()
```

Границы Ctags · строки 1856–1868

```
1857 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1859 Если ((_impl_._has_bits_[0] & 0x00000004u) == 0)
1860   Возвращает nullptr
1862 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1863 Объявляет — auto* released = _impl_.content_.Release();
1864 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1865   Вызывает _impl_.content_.Set("", GetArena())
1867 Возвращает released
```

<a id="sym-1881745"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_content

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1869 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_content(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1869–1881

```
1870 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1871 Если (value != nullptr)
1872   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1873 Иначе
1874   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1876 Вызывает _impl_.content_.SetAllocated(value, GetArena())
1877 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.content_.IsDefault())
1878   Вызывает _impl_.content_.Set("", GetArena())
```

<a id="sym-1881746"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::has_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1884 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse_File::has_generated_code_info() const
```

AST · строки 1884–1888

```
1885 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
1886 Вызывает PROTOBUF_ASSUME(!value || _impl_.generated_code_info_ != nullptr)
1887 Возвращает value
```

<a id="sym-1881747"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1889 · function

```
const::google::protobuf::GeneratedCodeInfo & google::protobuf::compiler::CodeGeneratorResponse_File::_internal_generated_code_info() const
```

Границы Ctags · строки 1889–1893

```
1890 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1891 Объявляет — const ::google::protobuf::GeneratedCodeInfo* p = _impl_.generated_code_info_;
1892 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::GeneratedCodeInfo&>(::google::protobuf::_GeneratedCodeInfo_default_instance_)
```

<a id="sym-1881748"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1894 · function

```
const::google::protobuf::GeneratedCodeInfo & google::protobuf::compiler::CodeGeneratorResponse_File::generated_code_info() const
```

Возвращает результат _internal_generated_code_info без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1894–1897

```
1896 Возвращает _internal_generated_code_info()
```

<a id="sym-1881749"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_set_allocated_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1898 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_set_allocated_generated_code_info(::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE value)
```

AST · строки 1898–1911

```
1900 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1901 Если (GetArena() == nullptr)
1902   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.generated_code_info_)
1904 Записывает в _impl_.generated_code_info_ значение reinterpret_cast<::google::protobuf::GeneratedCodeInfo*>(value)
1905 Если (value != nullptr)
1906   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
1907 Иначе
1908   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1881750"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::release_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1912 · function

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::release_generated_code_info()
```

Границы Ctags · строки 1912–1930

```
1913 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1915 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
1916 Объявляет — ::google::protobuf::GeneratedCodeInfo* released = _impl_.generated_code_info_;
1917 Записывает в _impl_.generated_code_info_ значение nullptr
1918 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
1919   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
1920   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
1921   Если (GetArena() == nullptr)
1922     Операция — delete old
1924 Иначе
1925   Если (GetArena() != nullptr)
1926     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
1929 Возвращает released
```

<a id="sym-1881751"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_release_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1931 · function

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse_File::unsafe_arena_release_generated_code_info()
```

Границы Ctags · строки 1931–1939

```
1932 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1935 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
1936 Объявляет — ::google::protobuf::GeneratedCodeInfo* temp = _impl_.generated_code_info_;
1937 Записывает в _impl_.generated_code_info_ значение nullptr
1938 Возвращает temp
```

<a id="sym-1881752"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1940 · function

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::_internal_mutable_generated_code_info()
```

Границы Ctags · строки 1940–1947

```
1941 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1942 Если (_impl_.generated_code_info_ == nullptr)
1943   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::GeneratedCodeInfo>(GetArena());
1944   Записывает в _impl_.generated_code_info_ значение reinterpret_cast<::google::protobuf::GeneratedCodeInfo*>(p)
1946 Возвращает _impl_.generated_code_info_
```

<a id="sym-1881753"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::mutable_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1948 · function

```
::google::protobuf::GeneratedCodeInfo * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse_File::mutable_generated_code_info()
```

Границы Ctags · строки 1948–1954

```
1950 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
1951 Объявляет — ::google::protobuf::GeneratedCodeInfo* _msg = _internal_mutable_generated_code_info();
1953 Возвращает _msg
```

<a id="sym-1881754"></a>

## google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_generated_code_info

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1955 · function

```
void google::protobuf::compiler::CodeGeneratorResponse_File::set_allocated_generated_code_info(::google::protobuf::GeneratedCodeInfo * PROTOBUF_NULLABLE value)
```

AST · строки 1955–1974

```
1956 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
1957 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1958 Если (message_arena == nullptr)
1959   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.generated_code_info_)
1962 Если (value != nullptr)
1963   Объявляет — ::google::protobuf::Arena* submessage_arena = reinterpret_cast<::google::protobuf::Message*>(value)->GetArena();
1964   Если (message_arena != submessage_arena)
1965     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
1967   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
1968 Иначе
1969   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
1972 Записывает в _impl_.generated_code_info_ значение reinterpret_cast<::google::protobuf::GeneratedCodeInfo*>(value)
```

<a id="sym-1881755"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1981 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_error() const
```

AST · строки 1981–1984

```
1982 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
1983 Возвращает value
```

<a id="sym-1881756"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1985 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_error()
```

AST · строки 1985–1989

```
1986 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1987 Вызывает _impl_.error_.ClearToEmpty()
1988 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1881757"></a>

## google::protobuf::compiler::CodeGeneratorResponse::error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1990 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse::error() const
```

Возвращает результат _internal_error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1990–1994

```
1993 Возвращает _internal_error()
```

<a id="sym-1881758"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 1996 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::compiler::CodeGeneratorResponse::set_error(Arg_ && arg,Args_...args)
```

AST · строки 1996–2001

```
1997 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1998 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1999 Вызывает _impl_.error_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1881759"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2002 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_error()
```

Границы Ctags · строки 2002–2007

```
2004 Объявляет — std::string* _s = _internal_mutable_error();
2006 Возвращает _s
```

<a id="sym-1881760"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2008 · function

```
const std::string & google::protobuf::compiler::CodeGeneratorResponse::_internal_error() const
```

Границы Ctags · строки 2008–2011

```
2009 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2010 Возвращает _impl_.error_.Get()
```

<a id="sym-1881761"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2012 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_error(const std::string & value)
```

AST · строки 2012–2016

```
2013 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2014 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2015 Вызывает _impl_.error_.Set(value, GetArena())
```

<a id="sym-1881762"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2017 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_error()
```

Границы Ctags · строки 2017–2021

```
2018 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2019 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2020 Возвращает _impl_.error_.Mutable( GetArena())
```

<a id="sym-1881763"></a>

## google::protobuf::compiler::CodeGeneratorResponse::release_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2022 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::compiler::CodeGeneratorResponse::release_error()
```

Границы Ctags · строки 2022–2034

```
2023 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2025 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
2026   Возвращает nullptr
2028 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
2029 Объявляет — auto* released = _impl_.error_.Release();
2030 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
2031   Вызывает _impl_.error_.Set("", GetArena())
2033 Возвращает released
```

<a id="sym-1881764"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_allocated_error

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2035 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::set_allocated_error(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 2035–2047

```
2036 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2037 Если (value != nullptr)
2038   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
2039 Иначе
2040   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
2042 Вызывает _impl_.error_.SetAllocated(value, GetArena())
2043 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.error_.IsDefault())
2044   Вызывает _impl_.error_.Set("", GetArena())
```

<a id="sym-1881765"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2050 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_supported_features() const
```

AST · строки 2050–2053

```
2051 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
2052 Возвращает value
```

<a id="sym-1881766"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2054 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_supported_features()
```

AST · строки 2054–2058

```
2055 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2056 Записывает в _impl_.supported_features_ значение ::uint64_t{0u}
2057 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881767"></a>

## google::protobuf::compiler::CodeGeneratorResponse::supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2059 · function

```
::uint64_t google::protobuf::compiler::CodeGeneratorResponse::supported_features() const
```

Возвращает результат _internal_supported_features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2059–2062

```
2061 Возвращает _internal_supported_features()
```

<a id="sym-1881768"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2063 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::set_supported_features(::uint64_t value)
```

AST · строки 2063–2067

```
2064 Вызывает _internal_set_supported_features(value)
2065 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1881769"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2068 · function

```
::uint64_t google::protobuf::compiler::CodeGeneratorResponse::_internal_supported_features() const
```

AST · строки 2068–2071

```
2069 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2070 Возвращает _impl_.supported_features_
```

<a id="sym-1881770"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_supported_features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2072 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_supported_features(::uint64_t value)
```

AST · строки 2072–2075

```
2073 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2074 Записывает в _impl_.supported_features_ значение value
```

<a id="sym-1881771"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2078 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_minimum_edition() const
```

AST · строки 2078–2081

```
2079 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
2080 Возвращает value
```

<a id="sym-1881772"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2082 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_minimum_edition()
```

AST · строки 2082–2086

```
2083 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2084 Записывает в _impl_.minimum_edition_ значение 0
2085 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1881773"></a>

## google::protobuf::compiler::CodeGeneratorResponse::minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2087 · function

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::minimum_edition() const
```

Возвращает результат _internal_minimum_edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2087–2090

```
2089 Возвращает _internal_minimum_edition()
```

<a id="sym-1881774"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2091 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::set_minimum_edition(::int32_t value)
```

AST · строки 2091–2095

```
2092 Вызывает _internal_set_minimum_edition(value)
2093 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1881775"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2096 · function

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::_internal_minimum_edition() const
```

AST · строки 2096–2099

```
2097 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2098 Возвращает _impl_.minimum_edition_
```

<a id="sym-1881776"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_minimum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2100 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_minimum_edition(::int32_t value)
```

AST · строки 2100–2103

```
2101 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2102 Записывает в _impl_.minimum_edition_ значение value
```

<a id="sym-1881777"></a>

## google::protobuf::compiler::CodeGeneratorResponse::has_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2106 · function

```
bool google::protobuf::compiler::CodeGeneratorResponse::has_maximum_edition() const
```

AST · строки 2106–2109

```
2107 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000008u) != 0;
2108 Возвращает value
```

<a id="sym-1881778"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2110 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_maximum_edition()
```

AST · строки 2110–2114

```
2111 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2112 Записывает в _impl_.maximum_edition_ значение 0
2113 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1881779"></a>

## google::protobuf::compiler::CodeGeneratorResponse::maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2115 · function

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::maximum_edition() const
```

Возвращает результат _internal_maximum_edition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2115–2118

```
2117 Возвращает _internal_maximum_edition()
```

<a id="sym-1881780"></a>

## google::protobuf::compiler::CodeGeneratorResponse::set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2119 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::set_maximum_edition(::int32_t value)
```

AST · строки 2119–2123

```
2120 Вызывает _internal_set_maximum_edition(value)
2121 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1881781"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2124 · function

```
::int32_t google::protobuf::compiler::CodeGeneratorResponse::_internal_maximum_edition() const
```

AST · строки 2124–2127

```
2125 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2126 Возвращает _impl_.maximum_edition_
```

<a id="sym-1881782"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_set_maximum_edition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2128 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::_internal_set_maximum_edition(::int32_t value)
```

AST · строки 2128–2131

```
2129 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2130 Записывает в _impl_.maximum_edition_ значение value
```

<a id="sym-1881783"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2134 · function

```
int google::protobuf::compiler::CodeGeneratorResponse::_internal_file_size() const
```

AST · строки 2134–2136

```
2135 Возвращает _internal_file().size()
```

<a id="sym-1881784"></a>

## google::protobuf::compiler::CodeGeneratorResponse::file_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2137 · function

```
int google::protobuf::compiler::CodeGeneratorResponse::file_size() const
```

Возвращает результат _internal_file_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2137–2139

```
2138 Возвращает _internal_file_size()
```

<a id="sym-1881785"></a>

## google::protobuf::compiler::CodeGeneratorResponse::clear_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2140 · function

```
void google::protobuf::compiler::CodeGeneratorResponse::clear_file()
```

AST · строки 2140–2143

```
2141 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2142 Вызывает _impl_.file_.Clear()
```

<a id="sym-1881786"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2144 · function

```
::google::protobuf::compiler::CodeGeneratorResponse_File * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_file(int index)
```

Границы Ctags · строки 2144–2148

```
2147 Возвращает _internal_mutable_file()->Mutable(index)
```

<a id="sym-1881787"></a>

## google::protobuf::compiler::CodeGeneratorResponse::mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2149 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::mutable_file()
```

Границы Ctags · строки 2149–2154

```
2152 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2153 Возвращает _internal_mutable_file()
```

<a id="sym-1881788"></a>

## google::protobuf::compiler::CodeGeneratorResponse::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2155 · function

```
const::google::protobuf::compiler::CodeGeneratorResponse_File & google::protobuf::compiler::CodeGeneratorResponse::file(int index) const
```

Границы Ctags · строки 2155–2159

```
2158 Возвращает _internal_file().Get(index)
```

<a id="sym-1881789"></a>

## google::protobuf::compiler::CodeGeneratorResponse::add_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2160 · function

```
::google::protobuf::compiler::CodeGeneratorResponse_File * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::add_file()
```

Границы Ctags · строки 2160–2166

```
2162 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
2163 Объявляет — ::google::protobuf::compiler::CodeGeneratorResponse_File* _add = _internal_mutable_file()->Add();
2165 Возвращает _add
```

<a id="sym-1881790"></a>

## google::protobuf::compiler::CodeGeneratorResponse::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2167 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> & google::protobuf::compiler::CodeGeneratorResponse::file() const
```

Возвращает результат _internal_file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2167–2171

```
2170 Возвращает _internal_file()
```

<a id="sym-1881791"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2173 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> & google::protobuf::compiler::CodeGeneratorResponse::_internal_file() const
```

AST · строки 2173–2176

```
2174 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2175 Возвращает _impl_.file_
```

<a id="sym-1881792"></a>

## google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2178 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::compiler::CodeGeneratorResponse_File> * PROTOBUF_NONNULL google::protobuf::compiler::CodeGeneratorResponse::_internal_mutable_file()
```

AST · строки 2178–2181

```
2179 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
2180 Возвращает &_impl_.file_
```

<a id="sym-1881793"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/plugin.pb.h, строка 2199 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 2199–2201

```
2200 Возвращает ::google::protobuf::compiler::CodeGeneratorResponse_Feature_descriptor()
```

<a id="sym-1881794"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 25 · prototype

```
PROTOC_EXPORT FileDescriptorProto google::protobuf::compiler::StripSourceRetentionOptions(const FileDescriptor & file,bool include_source_code_info=false)
```

Комментарий исходника

```
Returns a FileDescriptorProto for this file, with all RETENTION_SOURCE
options stripped out. If include_source_code_info is true, this function
will also populate the source code info but strip out the parts of it
corresponding to source-retention options.
```

<a id="sym-1881795"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 27 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::StripSourceRetentionOptions(const DescriptorPool & pool,FileDescriptorProto & file_proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881796"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 30 · prototype

```
PROTOC_EXPORT DescriptorProto google::protobuf::compiler::StripSourceRetentionOptions(const Descriptor & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881797"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 31 · prototype

```
PROTOC_EXPORT DescriptorProto::ExtensionRange google::protobuf::compiler::StripSourceRetentionOptions(const Descriptor & message,const Descriptor::ExtensionRange & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881798"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 34 · prototype

```
PROTOC_EXPORT EnumDescriptorProto google::protobuf::compiler::StripSourceRetentionOptions(const EnumDescriptor & enm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881799"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 36 · prototype

```
PROTOC_EXPORT FieldDescriptorProto google::protobuf::compiler::StripSourceRetentionOptions(const FieldDescriptor & field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881800"></a>

## google::protobuf::compiler::StripSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 38 · prototype

```
PROTOC_EXPORT OneofDescriptorProto google::protobuf::compiler::StripSourceRetentionOptions(const OneofDescriptor & oneof)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881801"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 46 · prototype

```
PROTOC_EXPORT EnumOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const EnumDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881802"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 48 · prototype

```
PROTOC_EXPORT EnumValueOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const EnumValueDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881803"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 50 · prototype

```
PROTOC_EXPORT FieldOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const FieldDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881804"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 52 · prototype

```
PROTOC_EXPORT FileOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const FileDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881805"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 54 · prototype

```
PROTOC_EXPORT MessageOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const Descriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881806"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 55 · prototype

```
PROTOC_EXPORT ExtensionRangeOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const Descriptor & descriptor,const Descriptor::ExtensionRange & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881807"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 58 · prototype

```
PROTOC_EXPORT MethodOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const MethodDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881808"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 60 · prototype

```
PROTOC_EXPORT OneofOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const OneofDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881809"></a>

## google::protobuf::compiler::StripLocalSourceRetentionOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/retention.h, строка 62 · prototype

```
PROTOC_EXPORT ServiceOptions google::protobuf::compiler::StripLocalSourceRetentionOptions(const ServiceDescriptor & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881810"></a>

## google::protobuf::compiler::SCC::GetRepresentative

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 33 · function

```
const Descriptor * google::protobuf::compiler::SCC::GetRepresentative() const
```

Возвращает результат индексирования descriptors значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа descriptors.

AST · строки 33–33

```
33 Возвращает descriptors[0]
```

<a id="sym-1881811"></a>

## google::protobuf::compiler::SCC::GetFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 36 · function

```
const FileDescriptor * google::protobuf::compiler::SCC::GetFile() const
```

AST · строки 36–36

```
36 Возвращает descriptors[0]->file()
```

<a id="sym-1881812"></a>

## google::protobuf::compiler::SCCAnalyzer::SCCAnalyzer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 45 · function

```
google::protobuf::compiler::SCCAnalyzer::SCCAnalyzer()
```

AST · строки 45–45

```
45 Инициализирует — : index_(0)
45 Пустое тело функции.
```

<a id="sym-1881813"></a>

## google::protobuf::compiler::SCCAnalyzer::SCCAnalyzer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 46 · prototype

```
google::protobuf::compiler::SCCAnalyzer::SCCAnalyzer(const SCCAnalyzer &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1881814"></a>

## google::protobuf::compiler::SCCAnalyzer::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 47 · prototype

```
SCCAnalyzer & google::protobuf::compiler::SCCAnalyzer::operator =(const SCCAnalyzer &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1881815"></a>

## google::protobuf::compiler::SCCAnalyzer::GetSCC

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 49 · function

```
const SCC * google::protobuf::compiler::SCCAnalyzer::GetSCC(const Descriptor * descriptor)
```

AST · строки 49–55

```
50 Объявляет — auto it = cache_.find(descriptor);
51 Если (it == cache_.end())
52   Возвращает DFS(descriptor).scc
54 Возвращает it->second->scc
```

<a id="sym-1881816"></a>

## google::protobuf::compiler::SCCAnalyzer::CreateSCC

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 69 · function

```
SCC * google::protobuf::compiler::SCCAnalyzer::CreateSCC()
```

AST · строки 69–72

```
70 Вызывает garbage_bin_.emplace_back(new SCC())
71 Возвращает garbage_bin_.back().get()
```

<a id="sym-1881817"></a>

## google::protobuf::compiler::SCCAnalyzer::DFS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 75 · function

```
NodeData google::protobuf::compiler::SCCAnalyzer::DFS(const Descriptor * descriptor)
```

AST · строки 75–123

```
77 Объявляет — auto ins = cache_.try_emplace(descriptor, absl::make_unique<NodeData>());
79 Вызывает ABSL_DCHECK(ins.second)
80 Объявляет — NodeData& result = *ins.first->second;
82 Записывает в result.index значение result.lowlink = index_++
83 Вызывает stack_.push_back(descriptor)
86 Перебор — for (const auto* dep : DepsGenerator()(descriptor))
87   Вызывает ABSL_CHECK(dep)
88   Объявляет — auto it = cache_.find(dep);
89   Если (it == cache_.end())
91     Объявляет — NodeData child_data = DFS(dep);
92     Записывает в result.lowlink значение std::min(result.lowlink, child_data.lowlink)
93   Иначе
94     Объявляет — NodeData& child_data = *it->second;
95     Если (child_data.scc == nullptr)
97       Записывает в result.lowlink значение std::min(result.lowlink, child_data.index)
101 Если (result.index == result.lowlink)
103   Объявляет — SCC* scc = CreateSCC();
104   Цикл с условием — while (true)
105     Объявляет — const Descriptor* scc_desc = stack_.back();
106     Вызывает scc->descriptors.push_back(scc_desc)
108     Вызывает stack_.pop_back()
109     Записывает в cache_[scc_desc]->scc значение scc
111     Если (scc_desc == descriptor)
111       Выходит из ближайшего цикла или switch — break;
116   Вызывает std::sort(scc->descriptors.begin(), scc->descriptors.end(), [](const Descriptor* a, const Descriptor* b) { return a->full_name() < b->full_name(); })
120   Вызывает AddChildren(scc)
122 Возвращает result
```

<a id="sym-1881818"></a>

## google::protobuf::compiler::SCCAnalyzer::DFS::__anon4e541b470102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 117 · function

```
google::protobuf::compiler::SCCAnalyzer::DFS::__anon4e541b470102(const Descriptor* a, const Descriptor* b)
```

Лямбда AST · строки 117–119

```
117 Захват лямбды — []
118 Возвращает a->full_name() < b->full_name()
```

<a id="sym-1881819"></a>

## google::protobuf::compiler::SCCAnalyzer::AddChildren

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/scc.h, строка 126 · function

```
void google::protobuf::compiler::SCCAnalyzer::AddChildren(SCC * scc)
```

AST · строки 126–138

```
127 Объявляет — absl::flat_hash_set<const SCC*> seen;
128 Перебор — for (auto descriptor : scc->descriptors)
129   Перебор — for (auto child_msg : DepsGenerator()(descriptor))
130     Вызывает ABSL_CHECK(child_msg)
131     Объявляет — const SCC* child = GetSCC(child_msg);
132     Если (child == scc)
132       Переходит к следующей итерации — continue;
133     Если (seen.insert(child).second)
134       Вызывает scc->children.push_back(child)
```

<a id="sym-1881820"></a>

## google::protobuf::compiler::Subprocess::Subprocess

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/subprocess.h, строка 39 · prototype

```
google::protobuf::compiler::Subprocess::Subprocess()
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается Subprocess(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1881821"></a>

## google::protobuf::compiler::Subprocess::~Subprocess

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/subprocess.h, строка 40 · prototype

```
google::protobuf::compiler::Subprocess::~Subprocess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881822"></a>

## google::protobuf::compiler::Subprocess::Start

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/subprocess.h, строка 49 · prototype

```
void google::protobuf::compiler::Subprocess::Start(const std::string & program,SearchMode search_mode)
```

Комментарий исходника

```
Start the subprocess.  Currently we don't provide a way to specify
arguments as protoc plugins don't have any.
```

<a id="sym-1881823"></a>

## google::protobuf::compiler::Subprocess::Communicate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/subprocess.h, строка 56 · prototype

```
bool google::protobuf::compiler::Subprocess::Communicate(const Message & input,Message * output,std::string * error)
```

Комментарий исходника

```
Serialize the input message and pipe it to the subprocess's stdin, then
close the pipe.  Meanwhile, read from the subprocess's stdout and parse
the data into *output.  All this is done carefully to avoid deadlocks.
Returns true if successful.  On any sort of error, returns false and sets
*error to a description of the problem.
```

<a id="sym-1881824"></a>

## google::protobuf::compiler::Subprocess::Win32ErrorMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/subprocess.h, строка 61 · prototype

```
std::string google::protobuf::compiler::Subprocess::Win32ErrorMessage(DWORD error_code)
```

Комментарий исходника

```
Given an error code, returns a human-readable error message.  This is
defined here so that CommandLineInterface can share it.
```

<a id="sym-1881825"></a>

## google::protobuf::compiler::internal::ParseProtobufVersion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/versions.h, строка 67 · prototype

```
PROTOC_EXPORT Version google::protobuf::compiler::internal::ParseProtobufVersion(absl::string_view version)
```

Комментарий исходника

```
For internal use to parse the Protobuf language version strings.
```

<a id="sym-1881826"></a>

## google::protobuf::compiler::GetProtobufCPPVersion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/versions.h, строка 71 · prototype

```
const Version & google::protobuf::compiler::GetProtobufCPPVersion(bool oss_runtime)
```

Комментарий исходника

```
Gets the version message according to the version strings defined above.
```

<a id="sym-1881827"></a>

## google::protobuf::compiler::GetProtobufJavaVersion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/versions.h, строка 72 · prototype

```
const Version & google::protobuf::compiler::GetProtobufJavaVersion(bool oss_runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881828"></a>

## google::protobuf::compiler::GetProtobufPythonVersion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/versions.h, строка 73 · prototype

```
const Version & google::protobuf::compiler::GetProtobufPythonVersion(bool oss_runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881829"></a>

## google::protobuf::compiler::ZipWriter::ZipWriter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/zip_writer.h, строка 24 · prototype

```
google::protobuf::compiler::ZipWriter::ZipWriter(io::ZeroCopyOutputStream * raw_output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881830"></a>

## google::protobuf::compiler::ZipWriter::~ZipWriter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/zip_writer.h, строка 25 · prototype

```
google::protobuf::compiler::ZipWriter::~ZipWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881831"></a>

## google::protobuf::compiler::ZipWriter::Write

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/zip_writer.h, строка 27 · prototype

```
bool google::protobuf::compiler::ZipWriter::Write(const std::string & filename,const std::string & contents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881832"></a>

## google::protobuf::compiler::ZipWriter::WriteDirectory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/zip_writer.h, строка 28 · prototype

```
bool google::protobuf::compiler::ZipWriter::WriteDirectory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881833"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 45 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1881834"></a>

## pb::CppFeatures_StringType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 86 · function

```
bool pb::CppFeatures_StringType_IsValid(int value)
```

AST · строки 86–88

```
87 Возвращает 0 <= value && value <= 3
```

<a id="sym-1881835"></a>

## pb::CppFeatures_StringType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 90 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL pb::CppFeatures_StringType_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881836"></a>

## pb::CppFeatures_StringType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 92 · function

```
const std::string & pb::CppFeatures_StringType_Name(T value)
```

Границы Ctags · строки 92–97

```
93 Операция — static_assert(std::is_same<T, CppFeatures_StringType>::value || std::is_integral<T>::value, "Incorrect type passed to StringType_Name().");
96 Возвращает CppFeatures_StringType_Name(static_cast<CppFeatures_StringType>(value))
```

<a id="sym-1881837"></a>

## pb::CppFeatures_StringType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 99 · function

```
const std::string & pb::CppFeatures_StringType_Name(CppFeatures_StringType value)
```

Границы Ctags · строки 99–102

```
100 Возвращает ::google::protobuf::internal::NameOfDenseEnum<CppFeatures_StringType_descriptor, 0, 3>( static_cast<int>(value))
```

<a id="sym-1881838"></a>

## pb::CppFeatures_StringType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 103 · function

```
bool pb::CppFeatures_StringType_Parse(absl::string_view name,CppFeatures_StringType * PROTOBUF_NONNULL value)
```

AST · строки 103–107

```
105 Возвращает ::google::protobuf::internal::ParseNamedEnum<CppFeatures_StringType>(CppFeatures_StringType_descriptor(), name, value)
```

<a id="sym-1881839"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 117 · function

```
pb::CppFeatures::CppFeatures()
```

AST · строки 117–117

```
117 Инициализирует — : CppFeatures(nullptr)
117 Пустое тело функции.
```

<a id="sym-1881840"></a>

## pb::CppFeatures::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 121 · function

```
void pb::CppFeatures::operator delete(CppFeatures * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 121–124

```
122 Вызывает SharedDtor(*msg)
123 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(CppFeatures))
```

<a id="sym-1881841"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 128 · prototype

```
PROTOBUF_CONSTEXPR pb::CppFeatures::CppFeatures(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881842"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 130 · function

```
pb::CppFeatures::CppFeatures(const CppFeatures & from)
```

AST · строки 130–130

```
130 Инициализирует — : CppFeatures(nullptr, from)
130 Пустое тело функции.
```

<a id="sym-1881843"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 131 · function

```
pb::CppFeatures::CppFeatures(CppFeatures && from)
```

AST · строки 131–132

```
132 Инициализирует — : CppFeatures(nullptr, std::move(from))
132 Пустое тело функции.
```

<a id="sym-1881844"></a>

## pb::CppFeatures::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 133 · function

```
CppFeatures & pb::CppFeatures::operator =(const CppFeatures & from)
```

Границы Ctags · строки 133–136

```
134 Вызывает CopyFrom(from)
135 Возвращает *this
```

<a id="sym-1881845"></a>

## pb::CppFeatures::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 137 · function

```
CppFeatures & pb::CppFeatures::operator =(CppFeatures && from)
```

Границы Ctags · строки 137–145

```
138 Если (this == &from)
138   Возвращает *this
139 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
140   Вызывает InternalSwap(&from)
141 Иначе
142   Вызывает CopyFrom(from)
144 Возвращает *this
```

<a id="sym-1881846"></a>

## pb::CppFeatures::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 147 · function

```
const::google::protobuf::UnknownFieldSet & pb::CppFeatures::unknown_fields() const
```

Границы Ctags · строки 147–150

```
149 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1881847"></a>

## pb::CppFeatures::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 151 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL pb::CppFeatures::mutable_unknown_fields()
```

AST · строки 151–154

```
153 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1881848"></a>

## pb::CppFeatures::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 156 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL pb::CppFeatures::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает GetDescriptor()
```

<a id="sym-1881849"></a>

## pb::CppFeatures::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 159 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL pb::CppFeatures::GetDescriptor()
```

AST · строки 159–161

```
160 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1881850"></a>

## pb::CppFeatures::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 162 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL pb::CppFeatures::GetReflection()
```

AST · строки 162–164

```
163 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1881851"></a>

## pb::CppFeatures::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 165 · function

```
const CppFeatures & pb::CppFeatures::default_instance()
```

Границы Ctags · строки 165–168

```
166 Возвращает *reinterpret_cast<const CppFeatures*>( &_CppFeatures_default_instance_)
```

<a id="sym-1881852"></a>

## pb::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 170 · function

```
void pb::swap(CppFeatures & a,CppFeatures & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 170–170

```
170 Вызывает a.Swap(&b)
```

<a id="sym-1881853"></a>

## pb::CppFeatures::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 171 · function

```
void pb::CppFeatures::Swap(CppFeatures * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 171–178

```
172 Если (other == this)
172   Завершает вызов без значения
173 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
174   Вызывает InternalSwap(other)
175 Иначе
176   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1881854"></a>

## pb::CppFeatures::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 179 · function

```
void pb::CppFeatures::UnsafeArenaSwap(CppFeatures * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 179–183

```
180 Если (other == this)
180   Завершает вызов без значения
181 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
182 Вызывает InternalSwap(other)
```

<a id="sym-1881855"></a>

## pb::CppFeatures::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 187 · function

```
CppFeatures * PROTOBUF_NONNULL pb::CppFeatures::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 187–189

```
188 Возвращает ::google::protobuf::Message::DefaultConstruct<CppFeatures>(arena)
```

<a id="sym-1881856"></a>

## pb::CppFeatures::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 191 · prototype

```
void pb::CppFeatures::CopyFrom(const CppFeatures & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 134](symbols-1882.md#sym-1881844) · [строка 142](symbols-1882.md#sym-1881845)

<a id="sym-1881857"></a>

## pb::CppFeatures::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 193 · function

```
void pb::CppFeatures::MergeFrom(const CppFeatures & from)
```

Передаёт управление CppFeatures::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает CppFeatures::MergeImpl(*this, from)
```

<a id="sym-1881858"></a>

## pb::CppFeatures::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 196 · prototype

```
void pb::CppFeatures::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881859"></a>

## pb::CppFeatures::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 200 · function

```
bool pb::CppFeatures::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–202

```
201 Возвращает true
```

<a id="sym-1881860"></a>

## pb::CppFeatures::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 203 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void pb::CppFeatures::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881861"></a>

## pb::CppFeatures::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 206 · prototype

```
::size_t pb::CppFeatures::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881862"></a>

## pb::CppFeatures::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 207 · prototype

```
::uint8_t * PROTOBUF_NONNULL pb::CppFeatures::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881863"></a>

## pb::CppFeatures::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 212 · function

```
::size_t pb::CppFeatures::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает ByteSizeLong(*this)
```

<a id="sym-1881864"></a>

## pb::CppFeatures::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 213 · function

```
::uint8_t * PROTOBUF_NONNULL pb::CppFeatures::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–217

```
216 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1881865"></a>

## pb::CppFeatures::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 219 · prototype

```
::size_t pb::CppFeatures::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881863)

<a id="sym-1881866"></a>

## pb::CppFeatures::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 220 · prototype

```
::uint8_t * PROTOBUF_NONNULL pb::CppFeatures::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881864)

<a id="sym-1881867"></a>

## pb::CppFeatures::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 224 · function

```
int pb::CppFeatures::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1881868"></a>

## pb::CppFeatures::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 227 · prototype

```
void pb::CppFeatures::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881869"></a>

## pb::CppFeatures::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 228 · prototype

```
void pb::CppFeatures::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122](symbols-1882.md#sym-1881840)

<a id="sym-1881870"></a>

## pb::CppFeatures::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 229 · prototype

```
void pb::CppFeatures::InternalSwap(CppFeatures * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1882.md#sym-1881845) · [строка 174](symbols-1882.md#sym-1881853) · [строка 182](symbols-1882.md#sym-1881854)

<a id="sym-1881871"></a>

## pb::CppFeatures::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 233 · function

```
::absl::string_view pb::CppFeatures::FullMessageName()
```

AST · строки 233–233

```
233 Возвращает "pb.CppFeatures"
```

<a id="sym-1881872"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 236 · prototype

```
pb::CppFeatures::CppFeatures(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881873"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 237 · prototype

```
pb::CppFeatures::CppFeatures(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const CppFeatures & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881874"></a>

## pb::CppFeatures::CppFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 238 · function

```
pb::CppFeatures::CppFeatures(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,CppFeatures && from)
```

Границы Ctags · строки 238–242

```
241 Записывает в *this значение ::std::move(from)
```

<a id="sym-1881875"></a>

## pb::CppFeatures::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 243 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL pb::CppFeatures::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881876"></a>

## pb::CppFeatures::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 244 · prototype

```
void * PROTOBUF_NONNULL pb::CppFeatures::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881877"></a>

## pb::CppFeatures::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 247 · prototype

```
auto pb::CppFeatures::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881878"></a>

## pb::CppFeatures::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 250 · prototype

```
auto pb::CppFeatures::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1881879"></a>

## pb::CppFeatures::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 252 · prototype

```
::google::protobuf::Metadata pb::CppFeatures::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881880"></a>

## pb::CppFeatures::StringType_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 259 · function

```
bool pb::CppFeatures::StringType_IsValid(int value)
```

Возвращает результат CppFeatures_StringType_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–261

```
260 Возвращает CppFeatures_StringType_IsValid(value)
```

<a id="sym-1881881"></a>

## pb::CppFeatures::StringType_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 265 · function

```
const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL pb::CppFeatures::StringType_descriptor()
```

Возвращает результат CppFeatures_StringType_descriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–267

```
266 Возвращает CppFeatures_StringType_descriptor()
```

<a id="sym-1881882"></a>

## pb::CppFeatures::StringType_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 269 · function

```
const std::string & pb::CppFeatures::StringType_Name(T value)
```

Возвращает результат CppFeatures_StringType_Name с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–271

```
270 Возвращает CppFeatures_StringType_Name(value)
```

<a id="sym-1881883"></a>

## pb::CppFeatures::StringType_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 272 · function

```
bool pb::CppFeatures::StringType_Parse(absl::string_view name,StringType * PROTOBUF_NONNULL value)
```

Возвращает результат CppFeatures_StringType_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает CppFeatures_StringType_Parse(name, value)
```

<a id="sym-1881884"></a>

## pb::CppFeatures::has_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 284 · prototype

```
bool pb::CppFeatures::has_string_type() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881911)

Комментарий исходника

```
optional .pb.CppFeatures.StringType string_type = 2 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1881885"></a>

## pb::CppFeatures::clear_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 285 · prototype

```
void pb::CppFeatures::clear_string_type()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881912)

<a id="sym-1881886"></a>

## pb::CppFeatures::string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 286 · prototype

```
::pb::CppFeatures_StringType pb::CppFeatures::string_type() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881913)

<a id="sym-1881887"></a>

## pb::CppFeatures::set_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 287 · prototype

```
void pb::CppFeatures::set_string_type(::pb::CppFeatures_StringType value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881914)

<a id="sym-1881888"></a>

## pb::CppFeatures::_internal_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 290 · prototype

```
::pb::CppFeatures_StringType pb::CppFeatures::_internal_string_type() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881915)

<a id="sym-1881889"></a>

## pb::CppFeatures::_internal_set_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 291 · prototype

```
void pb::CppFeatures::_internal_set_string_type(::pb::CppFeatures_StringType value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881916)

<a id="sym-1881890"></a>

## pb::CppFeatures::has_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 295 · prototype

```
bool pb::CppFeatures::has_legacy_closed_enum() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881905)

Комментарий исходника

```
optional bool legacy_closed_enum = 1 [retention = RETENTION_RUNTIME, targets = TARGET_TYPE_FIELD, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1881891"></a>

## pb::CppFeatures::clear_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 296 · prototype

```
void pb::CppFeatures::clear_legacy_closed_enum()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881906)

<a id="sym-1881892"></a>

## pb::CppFeatures::legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 297 · prototype

```
bool pb::CppFeatures::legacy_closed_enum() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881907)

<a id="sym-1881893"></a>

## pb::CppFeatures::set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 298 · prototype

```
void pb::CppFeatures::set_legacy_closed_enum(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881908)

<a id="sym-1881894"></a>

## pb::CppFeatures::_internal_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 301 · prototype

```
bool pb::CppFeatures::_internal_legacy_closed_enum() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881909)

<a id="sym-1881895"></a>

## pb::CppFeatures::_internal_set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 302 · prototype

```
void pb::CppFeatures::_internal_set_legacy_closed_enum(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881910)

<a id="sym-1881896"></a>

## pb::CppFeatures::has_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 306 · prototype

```
bool pb::CppFeatures::has_enum_name_uses_string_view() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881917)

Комментарий исходника

```
optional bool enum_name_uses_string_view = 3 [retention = RETENTION_SOURCE, targets = TARGET_TYPE_ENUM, targets = TARGET_TYPE_FILE, edition_defaults = {
```

<a id="sym-1881897"></a>

## pb::CppFeatures::clear_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 307 · prototype

```
void pb::CppFeatures::clear_enum_name_uses_string_view()
```

[Разбор связанной реализации](symbols-1882.md#sym-1881918)

<a id="sym-1881898"></a>

## pb::CppFeatures::enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 308 · prototype

```
bool pb::CppFeatures::enum_name_uses_string_view() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881919)

<a id="sym-1881899"></a>

## pb::CppFeatures::set_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 309 · prototype

```
void pb::CppFeatures::set_enum_name_uses_string_view(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881920)

<a id="sym-1881900"></a>

## pb::CppFeatures::_internal_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 312 · prototype

```
bool pb::CppFeatures::_internal_enum_name_uses_string_view() const
```

[Разбор связанной реализации](symbols-1882.md#sym-1881921)

<a id="sym-1881901"></a>

## pb::CppFeatures::_internal_set_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 313 · prototype

```
void pb::CppFeatures::_internal_set_enum_name_uses_string_view(bool value)
```

[Разбор связанной реализации](symbols-1882.md#sym-1881922)

<a id="sym-1881902"></a>

## pb::CppFeatures::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 332 · prototype

```
pb::CppFeatures::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881903"></a>

## pb::CppFeatures::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 333 · prototype

```
pb::CppFeatures::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881904"></a>

## pb::CppFeatures::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 336 · prototype

```
pb::CppFeatures::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const CppFeatures & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881905"></a>

## pb::CppFeatures::has_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 375 · function

```
bool pb::CppFeatures::has_legacy_closed_enum() const
```

AST · строки 375–378

```
376 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000002u) != 0;
377 Возвращает value
```

<a id="sym-1881906"></a>

## pb::CppFeatures::clear_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 379 · function

```
void pb::CppFeatures::clear_legacy_closed_enum()
```

AST · строки 379–383

```
380 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
381 Записывает в _impl_.legacy_closed_enum_ значение false
382 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1881907"></a>

## pb::CppFeatures::legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 384 · function

```
bool pb::CppFeatures::legacy_closed_enum() const
```

Возвращает результат _internal_legacy_closed_enum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает _internal_legacy_closed_enum()
```

<a id="sym-1881908"></a>

## pb::CppFeatures::set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 388 · function

```
void pb::CppFeatures::set_legacy_closed_enum(bool value)
```

AST · строки 388–392

```
389 Вызывает _internal_set_legacy_closed_enum(value)
390 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1881909"></a>

## pb::CppFeatures::_internal_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 393 · function

```
bool pb::CppFeatures::_internal_legacy_closed_enum() const
```

AST · строки 393–396

```
394 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
395 Возвращает _impl_.legacy_closed_enum_
```

<a id="sym-1881910"></a>

## pb::CppFeatures::_internal_set_legacy_closed_enum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 397 · function

```
void pb::CppFeatures::_internal_set_legacy_closed_enum(bool value)
```

AST · строки 397–400

```
398 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
399 Записывает в _impl_.legacy_closed_enum_ значение value
```

<a id="sym-1881911"></a>

## pb::CppFeatures::has_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 403 · function

```
bool pb::CppFeatures::has_string_type() const
```

AST · строки 403–406

```
404 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000001u) != 0;
405 Возвращает value
```

<a id="sym-1881912"></a>

## pb::CppFeatures::clear_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 407 · function

```
void pb::CppFeatures::clear_string_type()
```

AST · строки 407–411

```
408 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
409 Записывает в _impl_.string_type_ значение 0
410 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1881913"></a>

## pb::CppFeatures::string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 412 · function

```
::pb::CppFeatures_StringType pb::CppFeatures::string_type() const
```

Возвращает результат _internal_string_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает _internal_string_type()
```

<a id="sym-1881914"></a>

## pb::CppFeatures::set_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 416 · function

```
void pb::CppFeatures::set_string_type(::pb::CppFeatures_StringType value)
```

AST · строки 416–420

```
417 Вызывает _internal_set_string_type(value)
418 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1881915"></a>

## pb::CppFeatures::_internal_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 421 · function

```
::pb::CppFeatures_StringType pb::CppFeatures::_internal_string_type() const
```

AST · строки 421–424

```
422 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
423 Возвращает static_cast<::pb::CppFeatures_StringType>(_impl_.string_type_)
```

<a id="sym-1881916"></a>

## pb::CppFeatures::_internal_set_string_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 425 · function

```
void pb::CppFeatures::_internal_set_string_type(::pb::CppFeatures_StringType value)
```

AST · строки 425–431

```
426 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
428 Вызывает assert(::google::protobuf::internal::ValidateEnum( value, ::pb::CppFeatures_StringType_internal_data_))
430 Записывает в _impl_.string_type_ значение value
```

<a id="sym-1881917"></a>

## pb::CppFeatures::has_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 434 · function

```
bool pb::CppFeatures::has_enum_name_uses_string_view() const
```

AST · строки 434–437

```
435 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
436 Возвращает value
```

<a id="sym-1881918"></a>

## pb::CppFeatures::clear_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 438 · function

```
void pb::CppFeatures::clear_enum_name_uses_string_view()
```

AST · строки 438–442

```
439 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
440 Записывает в _impl_.enum_name_uses_string_view_ значение false
441 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1881919"></a>

## pb::CppFeatures::enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 443 · function

```
bool pb::CppFeatures::enum_name_uses_string_view() const
```

Возвращает результат _internal_enum_name_uses_string_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает _internal_enum_name_uses_string_view()
```

<a id="sym-1881920"></a>

## pb::CppFeatures::set_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 447 · function

```
void pb::CppFeatures::set_enum_name_uses_string_view(bool value)
```

AST · строки 447–451

```
448 Вызывает _internal_set_enum_name_uses_string_view(value)
449 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
```

<a id="sym-1881921"></a>

## pb::CppFeatures::_internal_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 452 · function

```
bool pb::CppFeatures::_internal_enum_name_uses_string_view() const
```

AST · строки 452–455

```
453 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
454 Возвращает _impl_.enum_name_uses_string_view_
```

<a id="sym-1881922"></a>

## pb::CppFeatures::_internal_set_enum_name_uses_string_view

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 456 · function

```
void pb::CppFeatures::_internal_set_enum_name_uses_string_view(bool value)
```

AST · строки 456–459

```
457 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
458 Записывает в _impl_.enum_name_uses_string_view_ значение value
```

<a id="sym-1881923"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/cpp_features.pb.h, строка 475 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 475–477

```
476 Возвращает ::pb::CppFeatures_StringType_descriptor()
```

<a id="sym-1881924"></a>

## google::protobuf::DebugStringOptions::DebugStringOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 175 · function

```
google::protobuf::DebugStringOptions::DebugStringOptions()
```

AST · строки 175–179

```
176 Инициализирует — : include_comments(false), elide_group_body(false), elide_oneof_body(false)
178 Пустое тело функции.
```

<a id="sym-1881925"></a>

## google::protobuf::internal::LazyDescriptor::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 212 · function

```
void google::protobuf::internal::LazyDescriptor::Init()
```

AST · строки 212–215

```
213 Записывает в descriptor_ значение nullptr
214 Записывает в once_ значение nullptr
```

<a id="sym-1881926"></a>

## google::protobuf::internal::LazyDescriptor::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 221 · prototype

```
void google::protobuf::internal::LazyDescriptor::Set(const Descriptor * descriptor)
```

Комментарий исходника

```
Sets the value of the descriptor if it is known during the descriptor
building process. Not thread safe, should only be called during the
descriptor build process. Should not be called after SetLazy has been
called.
```

<a id="sym-1881927"></a>

## google::protobuf::internal::LazyDescriptor::SetLazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 228 · prototype

```
void google::protobuf::internal::LazyDescriptor::SetLazy(absl::string_view name,const FileDescriptor * file)
```

Комментарий исходника

```
Sets the information needed to lazily cross link the descriptor at a later
time, SetLazy is not thread safe, should be called only once at descriptor
build time if the symbol wasn't found and building of the file containing
that type is delayed because lazily_build_dependencies_ is set on the pool.
Should not be called after Set() has been called.
```

<a id="sym-1881928"></a>

## google::protobuf::internal::LazyDescriptor::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 233 · function

```
const Descriptor * google::protobuf::internal::LazyDescriptor::Get(const ServiceDescriptor * service)
```

AST · строки 233–236

```
234 Вызывает Once(service)
235 Возвращает descriptor_
```

<a id="sym-1881929"></a>

## google::protobuf::internal::LazyDescriptor::Once

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 239 · prototype

```
void google::protobuf::internal::LazyDescriptor::Once(const ServiceDescriptor * service)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 234](symbols-1882.md#sym-1881928)

<a id="sym-1881930"></a>

## google::protobuf::internal::InternalFeatureHelper::GetFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 266 · function

```
const FeatureSet & google::protobuf::internal::InternalFeatureHelper::GetFeatures(const DescriptorT & desc)
```

Возвращает результат desc.features без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–268

```
267 Возвращает desc.features()
```

<a id="sym-1881931"></a>

## google::protobuf::internal::InternalFeatureHelper::GetUnresolvedFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 281 · function

```
TypeTraitsT::ConstType google::protobuf::internal::InternalFeatureHelper::GetUnresolvedFeatures(const DescriptorT & descriptor,const google::protobuf::internal::ExtensionIdentifier<FeatureSet,TypeTraitsT,field_type,is_packed> & extension)
```

Возвращает результат descriptor.proto_features_->GetExtension с аргументами extension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–286

```
285 Возвращает descriptor.proto_features_->GetExtension(extension)
```

<a id="sym-1881932"></a>

## google::protobuf::internal::InternalFeatureHelper::GetEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 291 · prototype

```
Edition google::protobuf::internal::InternalFeatureHelper::GetEdition(const FileDescriptor & desc)
```

Комментарий исходника

```
Provides a restricted view exclusively to code generators to query the
edition of files being processed.  While most people should never write
edition-dependent code, generators frequently will need to.
```

<a id="sym-1881933"></a>

## google::protobuf::internal::ShortEditionName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 294 · prototype

```
PROTOBUF_EXPORT absl::string_view google::protobuf::internal::ShortEditionName(Edition edition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1881934"></a>

## google::protobuf::internal::IsEnumFullySequential

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 296 · prototype

```
bool google::protobuf::internal::IsEnumFullySequential(const EnumDescriptor * enum_desc)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882341)

<a id="sym-1881935"></a>

## google::protobuf::internal::DefaultValueStringAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 298 · prototype

```
const std::string & google::protobuf::internal::DefaultValueStringAsString(const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882339)

<a id="sym-1881936"></a>

## google::protobuf::internal::NameOfEnumAsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 299 · prototype

```
const std::string & google::protobuf::internal::NameOfEnumAsString(const EnumValueDescriptor * descriptor)
```

[Разбор связанной реализации](symbols-1883.md#sym-1882340)

<a id="sym-1881937"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 305 · function

```
void google::protobuf::AbslStringify(Sink & sink,Edition edition)
```

AST · строки 305–307

```
306 Вызывает absl::Format(&sink, "%v", internal::ShortEditionName(edition))
```

<a id="sym-1881938"></a>

## google::protobuf::Descriptor::Descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 318 · prototype

```
google::protobuf::Descriptor::Descriptor(const Descriptor &)
```

Явное объявление · строки 318–318

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1881939"></a>

## google::protobuf::Descriptor::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 319 · prototype

```
Descriptor & google::protobuf::Descriptor::operator =(const Descriptor &)
```

Явное объявление · строки 319–319

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1881940"></a>

## google::protobuf::Descriptor::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 323 · prototype

```
internal::DescriptorStringView google::protobuf::Descriptor::name() const
```

Комментарий исходника

```
The name of the message type, not including its scope.
```

<a id="sym-1881941"></a>

## google::protobuf::Descriptor::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 330 · prototype

```
internal::DescriptorStringView google::protobuf::Descriptor::full_name() const
```

Комментарий исходника

```
The fully-qualified name of the message type, scope delimited by
periods.  For example, message type "Foo" which is declared in package
"bar" has full name "bar.Foo".  If a type "Baz" is nested within
Foo, Baz's full_name is "bar.Foo.Baz".  To get only the part that
comes after the last '.', use name().
```

<a id="sym-1881942"></a>

## google::protobuf::Descriptor::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 334 · prototype

```
int google::protobuf::Descriptor::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882319)

Комментарий исходника

```
Index of this descriptor within the file or containing type's message
type array.
```

<a id="sym-1881943"></a>

## google::protobuf::Descriptor::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 337 · prototype

```
const FileDescriptor * google::protobuf::Descriptor::file() const
```

Комментарий исходника

```
The .proto file in which this message type was defined.  Never nullptr.
```

<a id="sym-1881944"></a>

## google::protobuf::Descriptor::containing_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 341 · prototype

```
const Descriptor * google::protobuf::Descriptor::containing_type() const
```

Комментарий исходника

```
If this Descriptor describes a nested type, this returns the type
in which it is nested.  Otherwise, returns nullptr.
```

<a id="sym-1881945"></a>

## google::protobuf::Descriptor::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 347 · prototype

```
const MessageOptions & google::protobuf::Descriptor::options() const
```

Комментарий исходника

```
Get options for this message type.  These are specified in the .proto file
by placing lines like "option foo = 1234;" in the message definition.
Allowed options are defined by MessageOptions in descriptor.proto, and any
available extensions of that message.
```

<a id="sym-1881946"></a>

## google::protobuf::Descriptor::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 352 · prototype

```
void google::protobuf::Descriptor::CopyTo(DescriptorProto * proto) const
```

Комментарий исходника

```
Write the contents of this Descriptor into the given DescriptorProto.
The target DescriptorProto must be clear before calling this; if it
isn't, the result may be garbage.
```

<a id="sym-1881947"></a>

## google::protobuf::Descriptor::CopyHeadingTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 358 · prototype

```
void google::protobuf::Descriptor::CopyHeadingTo(DescriptorProto * proto) const
```

Комментарий исходника

```
Fills in the message-level settings of this message (e.g. name, reserved
fields, message options) to `proto`.  This is essentially all of the
metadata owned exclusively by this descriptor, and not any nested
descriptors.
```

<a id="sym-1881948"></a>

## google::protobuf::Descriptor::DebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 362 · prototype

```
std::string google::protobuf::Descriptor::DebugString() const
```

Комментарий исходника

```
Write the contents of this descriptor in a human-readable form. Output
will be suitable for re-parsing.
```

<a id="sym-1881949"></a>

## google::protobuf::Descriptor::DebugStringWithOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 366 · prototype

```
std::string google::protobuf::Descriptor::DebugStringWithOptions(const DebugStringOptions & options) const
```

Комментарий исходника

```
Similar to DebugString(), but additionally takes options (e.g.,
include original user comments in output).
```

<a id="sym-1881950"></a>

## google::protobuf::AbslStringify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 370 · function

```
void google::protobuf::AbslStringify(Sink & sink,const Descriptor & d)
```

AST · строки 370–372

```
371 Вызывает absl::Format(&sink, "%s", d.DebugString())
```

<a id="sym-1881951"></a>

## google::protobuf::Descriptor::is_placeholder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 377 · prototype

```
bool google::protobuf::Descriptor::is_placeholder() const
```

Комментарий исходника

```
Returns true if this is a placeholder for an unknown type. This will
only be the case if this descriptor comes from a DescriptorPool
with AllowUnknownDependencies() set.
```

<a id="sym-1881952"></a>

## google::protobuf::Descriptor::well_known_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 407 · prototype

```
WellKnownType google::protobuf::Descriptor::well_known_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1881953"></a>

## google::protobuf::Descriptor::field_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 412 · prototype

```
int google::protobuf::Descriptor::field_count() const
```

Комментарий исходника

```
The number of fields in this message type.
```

<a id="sym-1881954"></a>

## google::protobuf::Descriptor::field

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 417 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::field(int index) const
```

Комментарий исходника

```
Gets a field by index, where 0 <= index < field_count().
These are returned in the order they were defined in the .proto file, not
the field number order. (Use `FindFieldByNumber()` for
tag number -> value lookup).
```

<a id="sym-1881955"></a>

## google::protobuf::Descriptor::FindFieldByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 421 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindFieldByNumber(int number) const
```

Комментарий исходника

```
Looks up a field by declared tag number.  Returns nullptr if no such field
exists.
```

<a id="sym-1881956"></a>

## google::protobuf::Descriptor::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 423 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindFieldByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up a field by name.  Returns nullptr if no such field exists.
```

<a id="sym-1881957"></a>

## google::protobuf::Descriptor::FindFieldByLowercaseName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 428 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindFieldByLowercaseName(absl::string_view lowercase_name) const
```

Комментарий исходника

```
Looks up a field by lowercased name (as returned by lowercase_name()).
This lookup may be ambiguous if multiple field names differ only by case,
in which case the field returned is chosen arbitrarily from the matches.
```

<a id="sym-1881958"></a>

## google::protobuf::Descriptor::FindFieldByCamelcaseName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 435 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindFieldByCamelcaseName(absl::string_view camelcase_name) const
```

Комментарий исходника

```
Looks up a field by camel-case name (as returned by camelcase_name()).
This lookup may be ambiguous if multiple field names differ in a way that
leads them to have identical camel-case names, in which case the field
returned is chosen arbitrarily from the matches.
```

<a id="sym-1881959"></a>

## google::protobuf::Descriptor::oneof_decl_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 439 · prototype

```
int google::protobuf::Descriptor::oneof_decl_count() const
```

Комментарий исходника

```
The number of oneofs in this message type.
```

<a id="sym-1881960"></a>

## google::protobuf::Descriptor::real_oneof_decl_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 443 · prototype

```
int google::protobuf::Descriptor::real_oneof_decl_count() const
```

Комментарий исходника

```
The number of oneofs in this message type, excluding synthetic oneofs.
Real oneofs always come first, so iterating up to real_oneof_decl_cout()
will yield all real oneofs.
```

<a id="sym-1881961"></a>

## google::protobuf::Descriptor::oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 446 · prototype

```
const OneofDescriptor * google::protobuf::Descriptor::oneof_decl(int index) const
```

Комментарий исходника

```
Get a oneof by index, where 0 <= index < oneof_decl_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1881962"></a>

## google::protobuf::Descriptor::real_oneof_decl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 450 · prototype

```
const OneofDescriptor * google::protobuf::Descriptor::real_oneof_decl(int index) const
```

Комментарий исходника

```
Get a oneof by index, excluding synthetic oneofs, where 0 <= index <
real_oneof_decl_count(). These are returned in the order they were defined
in the .proto file.
```

<a id="sym-1881963"></a>

## google::protobuf::Descriptor::FindOneofByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 453 · prototype

```
const OneofDescriptor * google::protobuf::Descriptor::FindOneofByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up a oneof by name.  Returns nullptr if no such oneof exists.
```

<a id="sym-1881964"></a>

## google::protobuf::Descriptor::nested_type_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 458 · prototype

```
int google::protobuf::Descriptor::nested_type_count() const
```

Комментарий исходника

```
The number of nested types in this message type.
```

<a id="sym-1881965"></a>

## google::protobuf::Descriptor::nested_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 461 · prototype

```
const Descriptor * google::protobuf::Descriptor::nested_type(int index) const
```

Комментарий исходника

```
Gets a nested type by index, where 0 <= index < nested_type_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1881966"></a>

## google::protobuf::Descriptor::FindNestedTypeByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 465 · prototype

```
const Descriptor * google::protobuf::Descriptor::FindNestedTypeByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up a nested type by name.  Returns nullptr if no such nested type
exists.
```

<a id="sym-1881967"></a>

## google::protobuf::Descriptor::enum_type_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 470 · prototype

```
int google::protobuf::Descriptor::enum_type_count() const
```

Комментарий исходника

```
The number of enum types in this message type.
```

<a id="sym-1881968"></a>

## google::protobuf::Descriptor::enum_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 473 · prototype

```
const EnumDescriptor * google::protobuf::Descriptor::enum_type(int index) const
```

Комментарий исходника

```
Gets an enum type by index, where 0 <= index < enum_type_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1881969"></a>

## google::protobuf::Descriptor::FindEnumTypeByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 477 · prototype

```
const EnumDescriptor * google::protobuf::Descriptor::FindEnumTypeByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up an enum type by name.  Returns nullptr if no such enum type
exists.
```

<a id="sym-1881970"></a>

## google::protobuf::Descriptor::FindEnumValueByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 481 · prototype

```
const EnumValueDescriptor * google::protobuf::Descriptor::FindEnumValueByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up an enum value by name, among all enum types in this message.
Returns nullptr if no such value exists.
```

<a id="sym-1881971"></a>

## google::protobuf::Descriptor::ExtensionRange::CopyTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 494 · prototype

```
void google::protobuf::Descriptor::ExtensionRange::CopyTo(DescriptorProto_ExtensionRange * proto) const
```

Комментарий исходника

```
See Descriptor::CopyTo().
```

<a id="sym-1881972"></a>

## google::protobuf::Descriptor::ExtensionRange::start_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 497 · function

```
int google::protobuf::Descriptor::ExtensionRange::start_number() const
```

AST · строки 497–497

```
497 Возвращает start_
```

<a id="sym-1881973"></a>

## google::protobuf::Descriptor::ExtensionRange::end_number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 500 · function

```
int google::protobuf::Descriptor::ExtensionRange::end_number() const
```

AST · строки 500–500

```
500 Возвращает end_
```

<a id="sym-1881974"></a>

## google::protobuf::Descriptor::ExtensionRange::index

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 504 · prototype

```
int google::protobuf::Descriptor::ExtensionRange::index() const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882320)

Комментарий исходника

```
Returns the index of this extension range within the message's extension
range array.
```

<a id="sym-1881975"></a>

## google::protobuf::Descriptor::ExtensionRange::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 507 · function

```
const ExtensionRangeOptions & google::protobuf::Descriptor::ExtensionRange::options() const
```

Границы Ctags · строки 507–507

```
507 Возвращает *options_
```

<a id="sym-1881976"></a>

## google::protobuf::Descriptor::ExtensionRange::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 510 · function

```
internal::DescriptorStringView google::protobuf::Descriptor::ExtensionRange::name() const
```

Возвращает результат containing_type_->name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–512

```
511 Возвращает containing_type_->name()
```

<a id="sym-1881977"></a>

## google::protobuf::Descriptor::ExtensionRange::full_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 515 · function

```
internal::DescriptorStringView google::protobuf::Descriptor::ExtensionRange::full_name() const
```

Возвращает результат containing_type_->full_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–517

```
516 Возвращает containing_type_->full_name()
```

<a id="sym-1881978"></a>

## google::protobuf::Descriptor::ExtensionRange::file

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 521 · function

```
const FileDescriptor * google::protobuf::Descriptor::ExtensionRange::file() const
```

Возвращает результат containing_type_->file без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–521

```
521 Возвращает containing_type_->file()
```

<a id="sym-1881979"></a>

## google::protobuf::Descriptor::ExtensionRange::containing_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 525 · function

```
const Descriptor * google::protobuf::Descriptor::ExtensionRange::containing_type() const
```

AST · строки 525–525

```
525 Возвращает containing_type_
```

<a id="sym-1881980"></a>

## google::protobuf::Descriptor::ExtensionRange::features

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 541 · function

```
const FeatureSet & google::protobuf::Descriptor::ExtensionRange::features() const
```

Границы Ctags · строки 541–541

```
541 Возвращает *merged_features_
```

<a id="sym-1881981"></a>

## google::protobuf::Descriptor::ExtensionRange::GetLocationPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 546 · prototype

```
void google::protobuf::Descriptor::ExtensionRange::GetLocationPath(std::vector<int> * output) const
```

Комментарий исходника

```
Walks up the descriptor tree to generate the source location path
to this descriptor from the file root.
```

<a id="sym-1881982"></a>

## google::protobuf::Descriptor::extension_range_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 554 · prototype

```
int google::protobuf::Descriptor::extension_range_count() const
```

Комментарий исходника

```
The number of extension ranges in this message type.
```

<a id="sym-1881983"></a>

## google::protobuf::Descriptor::extension_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 558 · prototype

```
const ExtensionRange * google::protobuf::Descriptor::extension_range(int index) const
```

Комментарий исходника

```
Gets an extension range by index, where 0 <= index <
extension_range_count(). These are returned in the order they were defined
in the .proto file.
```

<a id="sym-1881984"></a>

## google::protobuf::Descriptor::IsExtensionNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 561 · prototype

```
bool google::protobuf::Descriptor::IsExtensionNumber(int number) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882298)

Комментарий исходника

```
Returns true if the number is in one of the extension ranges.
```

<a id="sym-1881985"></a>

## google::protobuf::Descriptor::FindExtensionRangeContainingNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 564 · prototype

```
const ExtensionRange * google::protobuf::Descriptor::FindExtensionRangeContainingNumber(int number) const
```

Комментарий исходника

```
Returns nullptr if no extension range contains the given number.
```

<a id="sym-1881986"></a>

## google::protobuf::Descriptor::extension_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 590 · prototype

```
int google::protobuf::Descriptor::extension_count() const
```

Комментарий исходника

```
The number of extensions defined nested within this message type's scope.
See doc:
https://developers.google.com/protocol-buffers/docs/proto#nested-extensions

Note that the extensions may be extending *other* messages.

For example:
message M1 {
extensions 1 to max;
}

message M2 {
extend M1 {
optional int32 foo = 1;
}
}

In this case,
DescriptorPool::generated_pool()
->FindMessageTypeByName("M2")
->extension(0)
will return "foo", even though "foo" is an extension of M1.
To find all known extensions of a given message, instead use
DescriptorPool::FindAllExtensions.
```

<a id="sym-1881987"></a>

## google::protobuf::Descriptor::extension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 593 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::extension(int index) const
```

Комментарий исходника

```
Get an extension by index, where 0 <= index < extension_count().
These are returned in the order they were defined in the .proto file.
```

<a id="sym-1881988"></a>

## google::protobuf::Descriptor::FindExtensionByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 597 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindExtensionByName(absl::string_view name) const
```

Комментарий исходника

```
Looks up a named extension (which extends some *other* message type)
defined within this message type's scope.
```

<a id="sym-1881989"></a>

## google::protobuf::Descriptor::FindExtensionByLowercaseName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 601 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindExtensionByLowercaseName(absl::string_view name) const
```

Комментарий исходника

```
Similar to FindFieldByLowercaseName(), but finds extensions defined within
this message type's scope.
```

<a id="sym-1881990"></a>

## google::protobuf::Descriptor::FindExtensionByCamelcaseName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 606 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::FindExtensionByCamelcaseName(absl::string_view name) const
```

Комментарий исходника

```
Similar to FindFieldByCamelcaseName(), but finds extensions defined within
this message type's scope.
```

<a id="sym-1881991"></a>

## google::protobuf::Descriptor::reserved_range_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 618 · prototype

```
int google::protobuf::Descriptor::reserved_range_count() const
```

Комментарий исходника

```
The number of reserved ranges in this message type.
```

<a id="sym-1881992"></a>

## google::protobuf::Descriptor::reserved_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 622 · prototype

```
const ReservedRange * google::protobuf::Descriptor::reserved_range(int index) const
```

Комментарий исходника

```
Gets an reserved range by index, where 0 <= index <
reserved_range_count(). These are returned in the order they were defined
in the .proto file.
```

<a id="sym-1881993"></a>

## google::protobuf::Descriptor::IsReservedNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 625 · prototype

```
bool google::protobuf::Descriptor::IsReservedNumber(int number) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882299)

Комментарий исходника

```
Returns true if the number is in one of the reserved ranges.
```

<a id="sym-1881994"></a>

## google::protobuf::Descriptor::FindReservedRangeContainingNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 628 · prototype

```
const ReservedRange * google::protobuf::Descriptor::FindReservedRangeContainingNumber(int number) const
```

Комментарий исходника

```
Returns nullptr if no reserved range contains the given number.
```

<a id="sym-1881995"></a>

## google::protobuf::Descriptor::reserved_name_count

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 631 · prototype

```
int google::protobuf::Descriptor::reserved_name_count() const
```

Комментарий исходника

```
The number of reserved field names in this message type.
```

<a id="sym-1881996"></a>

## google::protobuf::Descriptor::reserved_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 634 · prototype

```
internal::DescriptorStringView google::protobuf::Descriptor::reserved_name(int index) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882301)

Комментарий исходника

```
Gets a reserved name by index, where 0 <= index < reserved_name_count().
```

<a id="sym-1881997"></a>

## google::protobuf::Descriptor::IsReservedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 637 · prototype

```
bool google::protobuf::Descriptor::IsReservedName(absl::string_view name) const
```

[Разбор связанной реализации](symbols-1883.md#sym-1882300)

Комментарий исходника

```
Returns true if the field name is reserved.
```

<a id="sym-1881998"></a>

## google::protobuf::Descriptor::GetSourceLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 644 · prototype

```
bool google::protobuf::Descriptor::GetSourceLocation(SourceLocation * out_location) const
```

Комментарий исходника

```
Updates |*out_location| to the source location of the complete
extent of this message declaration.  Returns false and leaves
|*out_location| unchanged iff location information was not available.
```

<a id="sym-1881999"></a>

## google::protobuf::Descriptor::map_key

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 650 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::map_key() const
```

Комментарий исходника

```
Returns the FieldDescriptor for the "key" field. If this isn't a map entry
field, returns nullptr.
```

<a id="sym-1882000"></a>

## google::protobuf::Descriptor::map_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/descriptor.h, строка 654 · prototype

```
const FieldDescriptor * google::protobuf::Descriptor::map_value() const
```

Комментарий исходника

```
Returns the FieldDescriptor for the "value" field. If this isn't a map
entry field, returns nullptr.
```

