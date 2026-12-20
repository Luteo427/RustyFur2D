# Записи 1880001–1881000

[По модулям](README.md) · [Предыдущий том](symbols-1880.md) · [Следующий том](symbols-1882.md)

<a id="sym-1880001"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 309 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Method::Method(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880002"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 311 · function

```
google::protobuf::Method::Method(const Method & from)
```

AST · строки 311–311

```
311 Инициализирует — : Method(nullptr, from)
311 Пустое тело функции.
```

<a id="sym-1880003"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 312 · function

```
google::protobuf::Method::Method(Method && from)
```

AST · строки 312–313

```
313 Инициализирует — : Method(nullptr, std::move(from))
313 Пустое тело функции.
```

<a id="sym-1880004"></a>

## google::protobuf::Method::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 314 · function

```
Method & google::protobuf::Method::operator =(const Method & from)
```

Границы Ctags · строки 314–317

```
315 Вызывает CopyFrom(from)
316 Возвращает *this
```

<a id="sym-1880005"></a>

## google::protobuf::Method::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 318 · function

```
Method & google::protobuf::Method::operator =(Method && from)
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

<a id="sym-1880006"></a>

## google::protobuf::Method::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 328 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Method::unknown_fields() const
```

Границы Ctags · строки 328–331

```
330 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1880007"></a>

## google::protobuf::Method::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 332 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Method::mutable_unknown_fields()
```

AST · строки 332–335

```
334 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1880008"></a>

## google::protobuf::Method::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 337 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Method::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает GetDescriptor()
```

<a id="sym-1880009"></a>

## google::protobuf::Method::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 340 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Method::GetDescriptor()
```

AST · строки 340–342

```
341 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1880010"></a>

## google::protobuf::Method::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 343 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Method::GetReflection()
```

AST · строки 343–345

```
344 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1880011"></a>

## google::protobuf::Method::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 346 · function

```
const Method & google::protobuf::Method::default_instance()
```

Границы Ctags · строки 346–349

```
347 Возвращает *reinterpret_cast<const Method*>( &_Method_default_instance_)
```

<a id="sym-1880012"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 351 · function

```
void google::protobuf::swap(Method & a,Method & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 351–351

```
351 Вызывает a.Swap(&b)
```

<a id="sym-1880013"></a>

## google::protobuf::Method::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 352 · function

```
void google::protobuf::Method::Swap(Method * PROTOBUF_NONNULL other)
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

<a id="sym-1880014"></a>

## google::protobuf::Method::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 360 · function

```
void google::protobuf::Method::UnsafeArenaSwap(Method * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 360–364

```
361 Если (other == this)
361   Завершает вызов без значения
362 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
363 Вызывает InternalSwap(other)
```

<a id="sym-1880015"></a>

## google::protobuf::Method::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 368 · function

```
Method * PROTOBUF_NONNULL google::protobuf::Method::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 368–370

```
369 Возвращает ::google::protobuf::Message::DefaultConstruct<Method>(arena)
```

<a id="sym-1880016"></a>

## google::protobuf::Method::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 372 · prototype

```
void google::protobuf::Method::CopyFrom(const Method & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 315](symbols-1881.md#sym-1880004) · [строка 323](symbols-1881.md#sym-1880005)

<a id="sym-1880017"></a>

## google::protobuf::Method::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 374 · function

```
void google::protobuf::Method::MergeFrom(const Method & from)
```

Передаёт управление Method::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 374–374

```
374 Вызывает Method::MergeImpl(*this, from)
```

<a id="sym-1880018"></a>

## google::protobuf::Method::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 377 · prototype

```
void google::protobuf::Method::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880019"></a>

## google::protobuf::Method::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 381 · function

```
bool google::protobuf::Method::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 381–383

```
382 Возвращает true
```

<a id="sym-1880020"></a>

## google::protobuf::Method::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 384 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Method::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880021"></a>

## google::protobuf::Method::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 387 · prototype

```
::size_t google::protobuf::Method::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880022"></a>

## google::protobuf::Method::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 388 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Method::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880023"></a>

## google::protobuf::Method::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 393 · function

```
::size_t google::protobuf::Method::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–393

```
393 Возвращает ByteSizeLong(*this)
```

<a id="sym-1880024"></a>

## google::protobuf::Method::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 394 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Method::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–398

```
397 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1880025"></a>

## google::protobuf::Method::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 400 · prototype

```
::size_t google::protobuf::Method::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880023)

<a id="sym-1880026"></a>

## google::protobuf::Method::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 401 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Method::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880024)

<a id="sym-1880027"></a>

## google::protobuf::Method::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 405 · function

```
int google::protobuf::Method::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1880028"></a>

## google::protobuf::Method::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 408 · prototype

```
void google::protobuf::Method::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880029"></a>

## google::protobuf::Method::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 409 · prototype

```
void google::protobuf::Method::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-1880.md#sym-1880000)

<a id="sym-1880030"></a>

## google::protobuf::Method::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 410 · prototype

```
void google::protobuf::Method::InternalSwap(Method * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 321](symbols-1881.md#sym-1880005) · [строка 355](symbols-1881.md#sym-1880013) · [строка 363](symbols-1881.md#sym-1880014)

<a id="sym-1880031"></a>

## google::protobuf::Method::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 414 · function

```
::absl::string_view google::protobuf::Method::FullMessageName()
```

AST · строки 414–414

```
414 Возвращает "google.protobuf.Method"
```

<a id="sym-1880032"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 417 · prototype

```
google::protobuf::Method::Method(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880033"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 418 · prototype

```
google::protobuf::Method::Method(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Method & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880034"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 419 · function

```
google::protobuf::Method::Method(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Method && from)
```

Границы Ctags · строки 419–423

```
422 Записывает в *this значение ::std::move(from)
```

<a id="sym-1880035"></a>

## google::protobuf::Method::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 424 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Method::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880036"></a>

## google::protobuf::Method::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 425 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Method::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880037"></a>

## google::protobuf::Method::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 428 · prototype

```
auto google::protobuf::Method::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880038"></a>

## google::protobuf::Method::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 431 · prototype

```
auto google::protobuf::Method::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880039"></a>

## google::protobuf::Method::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 433 · prototype

```
::google::protobuf::Metadata google::protobuf::Method::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880040"></a>

## google::protobuf::Method::options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 447 · prototype

```
int google::protobuf::Method::options_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880301)

Комментарий исходника

```
repeated .google.protobuf.Option options = 6;
```

<a id="sym-1880041"></a>

## google::protobuf::Method::_internal_options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 449 · prototype

```
int google::protobuf::Method::_internal_options_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880300)

<a id="sym-1880042"></a>

## google::protobuf::Method::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 452 · prototype

```
void google::protobuf::Method::clear_options()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880043"></a>

## google::protobuf::Method::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 453 · prototype

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Method::mutable_options(int index)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880302)

<a id="sym-1880044"></a>

## google::protobuf::Method::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 454 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Method::mutable_options()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880303)

<a id="sym-1880045"></a>

## google::protobuf::Method::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 457 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Method::_internal_options() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880307)

<a id="sym-1880046"></a>

## google::protobuf::Method::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 458 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_options()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880308)

<a id="sym-1880047"></a>

## google::protobuf::Method::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 460 · prototype

```
const::google::protobuf::Option & google::protobuf::Method::options(int index) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880304)

<a id="sym-1880048"></a>

## google::protobuf::Method::add_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 461 · prototype

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Method::add_options()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880305)

<a id="sym-1880049"></a>

## google::protobuf::Method::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 462 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Method::options() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880306)

<a id="sym-1880050"></a>

## google::protobuf::Method::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 464 · prototype

```
void google::protobuf::Method::clear_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880263)

Комментарий исходника

```
string name = 1;
```

<a id="sym-1880051"></a>

## google::protobuf::Method::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 465 · prototype

```
const std::string & google::protobuf::Method::name() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880264)

<a id="sym-1880052"></a>

## google::protobuf::Method::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 467 · prototype

```
void google::protobuf::Method::set_name(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880053"></a>

## google::protobuf::Method::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 468 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::mutable_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880266)

<a id="sym-1880054"></a>

## google::protobuf::Method::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 469 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Method::release_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880270)

<a id="sym-1880055"></a>

## google::protobuf::Method::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 470 · prototype

```
void google::protobuf::Method::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880271)

<a id="sym-1880056"></a>

## google::protobuf::Method::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 473 · prototype

```
const std::string & google::protobuf::Method::_internal_name() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880267)

<a id="sym-1880057"></a>

## google::protobuf::Method::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 474 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Method::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880058"></a>

## google::protobuf::Method::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 475 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880269)

<a id="sym-1880059"></a>

## google::protobuf::Method::clear_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 479 · prototype

```
void google::protobuf::Method::clear_request_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880272)

Комментарий исходника

```
string request_type_url = 2;
```

<a id="sym-1880060"></a>

## google::protobuf::Method::request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 480 · prototype

```
const std::string & google::protobuf::Method::request_type_url() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880273)

<a id="sym-1880061"></a>

## google::protobuf::Method::set_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 482 · prototype

```
void google::protobuf::Method::set_request_type_url(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880062"></a>

## google::protobuf::Method::mutable_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 483 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::mutable_request_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880275)

<a id="sym-1880063"></a>

## google::protobuf::Method::release_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 484 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Method::release_request_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880279)

<a id="sym-1880064"></a>

## google::protobuf::Method::set_allocated_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 485 · prototype

```
void google::protobuf::Method::set_allocated_request_type_url(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880280)

<a id="sym-1880065"></a>

## google::protobuf::Method::_internal_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 488 · prototype

```
const std::string & google::protobuf::Method::_internal_request_type_url() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880276)

<a id="sym-1880066"></a>

## google::protobuf::Method::_internal_set_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 489 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Method::_internal_set_request_type_url(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880067"></a>

## google::protobuf::Method::_internal_mutable_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 490 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_request_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880278)

<a id="sym-1880068"></a>

## google::protobuf::Method::clear_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 494 · prototype

```
void google::protobuf::Method::clear_response_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880286)

Комментарий исходника

```
string response_type_url = 4;
```

<a id="sym-1880069"></a>

## google::protobuf::Method::response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 495 · prototype

```
const std::string & google::protobuf::Method::response_type_url() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880287)

<a id="sym-1880070"></a>

## google::protobuf::Method::set_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 497 · prototype

```
void google::protobuf::Method::set_response_type_url(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880071"></a>

## google::protobuf::Method::mutable_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 498 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::mutable_response_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880289)

<a id="sym-1880072"></a>

## google::protobuf::Method::release_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 499 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Method::release_response_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880293)

<a id="sym-1880073"></a>

## google::protobuf::Method::set_allocated_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 500 · prototype

```
void google::protobuf::Method::set_allocated_response_type_url(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880294)

<a id="sym-1880074"></a>

## google::protobuf::Method::_internal_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 503 · prototype

```
const std::string & google::protobuf::Method::_internal_response_type_url() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880290)

<a id="sym-1880075"></a>

## google::protobuf::Method::_internal_set_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 504 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Method::_internal_set_response_type_url(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880076"></a>

## google::protobuf::Method::_internal_mutable_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 505 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_response_type_url()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880292)

<a id="sym-1880077"></a>

## google::protobuf::Method::clear_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 509 · prototype

```
void google::protobuf::Method::clear_request_streaming()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880281)

Комментарий исходника

```
bool request_streaming = 3;
```

<a id="sym-1880078"></a>

## google::protobuf::Method::request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 510 · prototype

```
bool google::protobuf::Method::request_streaming() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880282)

<a id="sym-1880079"></a>

## google::protobuf::Method::set_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 511 · prototype

```
void google::protobuf::Method::set_request_streaming(bool value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880283)

<a id="sym-1880080"></a>

## google::protobuf::Method::_internal_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 514 · prototype

```
bool google::protobuf::Method::_internal_request_streaming() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880284)

<a id="sym-1880081"></a>

## google::protobuf::Method::_internal_set_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 515 · prototype

```
void google::protobuf::Method::_internal_set_request_streaming(bool value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880285)

<a id="sym-1880082"></a>

## google::protobuf::Method::clear_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 519 · prototype

```
void google::protobuf::Method::clear_response_streaming()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880295)

Комментарий исходника

```
bool response_streaming = 5;
```

<a id="sym-1880083"></a>

## google::protobuf::Method::response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 520 · prototype

```
bool google::protobuf::Method::response_streaming() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880296)

<a id="sym-1880084"></a>

## google::protobuf::Method::set_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 521 · prototype

```
void google::protobuf::Method::set_response_streaming(bool value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880297)

<a id="sym-1880085"></a>

## google::protobuf::Method::_internal_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 524 · prototype

```
bool google::protobuf::Method::_internal_response_streaming() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880298)

<a id="sym-1880086"></a>

## google::protobuf::Method::_internal_set_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 525 · prototype

```
void google::protobuf::Method::_internal_set_response_streaming(bool value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880299)

<a id="sym-1880087"></a>

## google::protobuf::Method::clear_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 529 · prototype

```
void google::protobuf::Method::clear_syntax()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880309)

Комментарий исходника

```
.google.protobuf.Syntax syntax = 7;
```

<a id="sym-1880088"></a>

## google::protobuf::Method::syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 530 · prototype

```
::google::protobuf::Syntax google::protobuf::Method::syntax() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880310)

<a id="sym-1880089"></a>

## google::protobuf::Method::set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 531 · prototype

```
void google::protobuf::Method::set_syntax(::google::protobuf::Syntax value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880311)

<a id="sym-1880090"></a>

## google::protobuf::Method::_internal_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 534 · prototype

```
::google::protobuf::Syntax google::protobuf::Method::_internal_syntax() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880312)

<a id="sym-1880091"></a>

## google::protobuf::Method::_internal_set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 535 · prototype

```
void google::protobuf::Method::_internal_set_syntax(::google::protobuf::Syntax value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880313)

<a id="sym-1880092"></a>

## google::protobuf::Method::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 554 · prototype

```
google::protobuf::Method::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880093"></a>

## google::protobuf::Method::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 555 · prototype

```
google::protobuf::Method::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880094"></a>

## google::protobuf::Method::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 558 · prototype

```
google::protobuf::Method::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Method & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880095"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 583 · function

```
google::protobuf::Api::Api()
```

AST · строки 583–583

```
583 Инициализирует — : Api(nullptr)
583 Пустое тело функции.
```

<a id="sym-1880096"></a>

## google::protobuf::Api::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 587 · function

```
void google::protobuf::Api::operator delete(Api * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 587–590

```
588 Вызывает SharedDtor(*msg)
589 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Api))
```

<a id="sym-1880097"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 594 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Api::Api(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880098"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 596 · function

```
google::protobuf::Api::Api(const Api & from)
```

AST · строки 596–596

```
596 Инициализирует — : Api(nullptr, from)
596 Пустое тело функции.
```

<a id="sym-1880099"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 597 · function

```
google::protobuf::Api::Api(Api && from)
```

AST · строки 597–598

```
598 Инициализирует — : Api(nullptr, std::move(from))
598 Пустое тело функции.
```

<a id="sym-1880100"></a>

## google::protobuf::Api::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 599 · function

```
Api & google::protobuf::Api::operator =(const Api & from)
```

Границы Ctags · строки 599–602

```
600 Вызывает CopyFrom(from)
601 Возвращает *this
```

<a id="sym-1880101"></a>

## google::protobuf::Api::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 603 · function

```
Api & google::protobuf::Api::operator =(Api && from)
```

Границы Ctags · строки 603–611

```
604 Если (this == &from)
604   Возвращает *this
605 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
606   Вызывает InternalSwap(&from)
607 Иначе
608   Вызывает CopyFrom(from)
610 Возвращает *this
```

<a id="sym-1880102"></a>

## google::protobuf::Api::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 613 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Api::unknown_fields() const
```

Границы Ctags · строки 613–616

```
615 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1880103"></a>

## google::protobuf::Api::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 617 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Api::mutable_unknown_fields()
```

AST · строки 617–620

```
619 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1880104"></a>

## google::protobuf::Api::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 622 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Api::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–624

```
623 Возвращает GetDescriptor()
```

<a id="sym-1880105"></a>

## google::protobuf::Api::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 625 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Api::GetDescriptor()
```

AST · строки 625–627

```
626 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1880106"></a>

## google::protobuf::Api::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 628 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Api::GetReflection()
```

AST · строки 628–630

```
629 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1880107"></a>

## google::protobuf::Api::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 631 · function

```
const Api & google::protobuf::Api::default_instance()
```

Границы Ctags · строки 631–634

```
632 Возвращает *reinterpret_cast<const Api*>( &_Api_default_instance_)
```

<a id="sym-1880108"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 636 · function

```
void google::protobuf::swap(Api & a,Api & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 636–636

```
636 Вызывает a.Swap(&b)
```

<a id="sym-1880109"></a>

## google::protobuf::Api::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 637 · function

```
void google::protobuf::Api::Swap(Api * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 637–644

```
638 Если (other == this)
638   Завершает вызов без значения
639 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
640   Вызывает InternalSwap(other)
641 Иначе
642   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1880110"></a>

## google::protobuf::Api::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 645 · function

```
void google::protobuf::Api::UnsafeArenaSwap(Api * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 645–649

```
646 Если (other == this)
646   Завершает вызов без значения
647 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
648 Вызывает InternalSwap(other)
```

<a id="sym-1880111"></a>

## google::protobuf::Api::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 653 · function

```
Api * PROTOBUF_NONNULL google::protobuf::Api::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 653–655

```
654 Возвращает ::google::protobuf::Message::DefaultConstruct<Api>(arena)
```

<a id="sym-1880112"></a>

## google::protobuf::Api::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 657 · prototype

```
void google::protobuf::Api::CopyFrom(const Api & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 600](symbols-1881.md#sym-1880100) · [строка 608](symbols-1881.md#sym-1880101)

<a id="sym-1880113"></a>

## google::protobuf::Api::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 659 · function

```
void google::protobuf::Api::MergeFrom(const Api & from)
```

Передаёт управление Api::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 659–659

```
659 Вызывает Api::MergeImpl(*this, from)
```

<a id="sym-1880114"></a>

## google::protobuf::Api::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 662 · prototype

```
void google::protobuf::Api::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880115"></a>

## google::protobuf::Api::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 666 · function

```
bool google::protobuf::Api::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 666–668

```
667 Возвращает true
```

<a id="sym-1880116"></a>

## google::protobuf::Api::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 669 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Api::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880117"></a>

## google::protobuf::Api::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 672 · prototype

```
::size_t google::protobuf::Api::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880118"></a>

## google::protobuf::Api::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 673 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Api::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880119"></a>

## google::protobuf::Api::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 678 · function

```
::size_t google::protobuf::Api::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–678

```
678 Возвращает ByteSizeLong(*this)
```

<a id="sym-1880120"></a>

## google::protobuf::Api::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 679 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Api::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–683

```
682 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1880121"></a>

## google::protobuf::Api::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 685 · prototype

```
::size_t google::protobuf::Api::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880119)

<a id="sym-1880122"></a>

## google::protobuf::Api::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 686 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Api::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880120)

<a id="sym-1880123"></a>

## google::protobuf::Api::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 690 · function

```
int google::protobuf::Api::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–690

```
690 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1880124"></a>

## google::protobuf::Api::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 693 · prototype

```
void google::protobuf::Api::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880125"></a>

## google::protobuf::Api::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 694 · prototype

```
void google::protobuf::Api::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 588](symbols-1881.md#sym-1880096)

<a id="sym-1880126"></a>

## google::protobuf::Api::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 695 · prototype

```
void google::protobuf::Api::InternalSwap(Api * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 606](symbols-1881.md#sym-1880101) · [строка 640](symbols-1881.md#sym-1880109) · [строка 648](symbols-1881.md#sym-1880110)

<a id="sym-1880127"></a>

## google::protobuf::Api::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 699 · function

```
::absl::string_view google::protobuf::Api::FullMessageName()
```

AST · строки 699–699

```
699 Возвращает "google.protobuf.Api"
```

<a id="sym-1880128"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 702 · prototype

```
google::protobuf::Api::Api(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880129"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 703 · prototype

```
google::protobuf::Api::Api(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Api & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880130"></a>

## google::protobuf::Api::Api

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 704 · function

```
google::protobuf::Api::Api(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Api && from)
```

Границы Ctags · строки 704–708

```
707 Записывает в *this значение ::std::move(from)
```

<a id="sym-1880131"></a>

## google::protobuf::Api::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 709 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Api::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880132"></a>

## google::protobuf::Api::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 710 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Api::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880133"></a>

## google::protobuf::Api::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 713 · prototype

```
auto google::protobuf::Api::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880134"></a>

## google::protobuf::Api::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 716 · prototype

```
auto google::protobuf::Api::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880135"></a>

## google::protobuf::Api::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 718 · prototype

```
::google::protobuf::Metadata google::protobuf::Api::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880136"></a>

## google::protobuf::Api::methods_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 732 · prototype

```
int google::protobuf::Api::methods_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880212)

Комментарий исходника

```
repeated .google.protobuf.Method methods = 2;
```

<a id="sym-1880137"></a>

## google::protobuf::Api::_internal_methods_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 734 · prototype

```
int google::protobuf::Api::_internal_methods_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880211)

<a id="sym-1880138"></a>

## google::protobuf::Api::clear_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 737 · prototype

```
void google::protobuf::Api::clear_methods()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880213)

<a id="sym-1880139"></a>

## google::protobuf::Api::mutable_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 738 · prototype

```
::google::protobuf::Method * PROTOBUF_NONNULL google::protobuf::Api::mutable_methods(int index)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880214)

<a id="sym-1880140"></a>

## google::protobuf::Api::mutable_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 739 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Method> * PROTOBUF_NONNULL google::protobuf::Api::mutable_methods()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880215)

<a id="sym-1880141"></a>

## google::protobuf::Api::_internal_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 742 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Method> & google::protobuf::Api::_internal_methods() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880219)

<a id="sym-1880142"></a>

## google::protobuf::Api::_internal_mutable_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 743 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Method> * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_methods()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880220)

<a id="sym-1880143"></a>

## google::protobuf::Api::methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 745 · prototype

```
const::google::protobuf::Method & google::protobuf::Api::methods(int index) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880216)

<a id="sym-1880144"></a>

## google::protobuf::Api::add_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 746 · prototype

```
::google::protobuf::Method * PROTOBUF_NONNULL google::protobuf::Api::add_methods()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880217)

<a id="sym-1880145"></a>

## google::protobuf::Api::methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 747 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Method> & google::protobuf::Api::methods() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880218)

<a id="sym-1880146"></a>

## google::protobuf::Api::options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 749 · prototype

```
int google::protobuf::Api::options_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880222)

Комментарий исходника

```
repeated .google.protobuf.Option options = 3;
```

<a id="sym-1880147"></a>

## google::protobuf::Api::_internal_options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 751 · prototype

```
int google::protobuf::Api::_internal_options_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880221)

<a id="sym-1880148"></a>

## google::protobuf::Api::clear_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 754 · prototype

```
void google::protobuf::Api::clear_options()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880149"></a>

## google::protobuf::Api::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 755 · prototype

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Api::mutable_options(int index)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880223)

<a id="sym-1880150"></a>

## google::protobuf::Api::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 756 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Api::mutable_options()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880224)

<a id="sym-1880151"></a>

## google::protobuf::Api::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 759 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Api::_internal_options() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880228)

<a id="sym-1880152"></a>

## google::protobuf::Api::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 760 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_options()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880229)

<a id="sym-1880153"></a>

## google::protobuf::Api::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 762 · prototype

```
const::google::protobuf::Option & google::protobuf::Api::options(int index) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880225)

<a id="sym-1880154"></a>

## google::protobuf::Api::add_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 763 · prototype

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Api::add_options()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880226)

<a id="sym-1880155"></a>

## google::protobuf::Api::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 764 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Api::options() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880227)

<a id="sym-1880156"></a>

## google::protobuf::Api::mixins_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 766 · prototype

```
int google::protobuf::Api::mixins_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880249)

Комментарий исходника

```
repeated .google.protobuf.Mixin mixins = 6;
```

<a id="sym-1880157"></a>

## google::protobuf::Api::_internal_mixins_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 768 · prototype

```
int google::protobuf::Api::_internal_mixins_size() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880248)

<a id="sym-1880158"></a>

## google::protobuf::Api::clear_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 771 · prototype

```
void google::protobuf::Api::clear_mixins()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880250)

<a id="sym-1880159"></a>

## google::protobuf::Api::mutable_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 772 · prototype

```
::google::protobuf::Mixin * PROTOBUF_NONNULL google::protobuf::Api::mutable_mixins(int index)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880251)

<a id="sym-1880160"></a>

## google::protobuf::Api::mutable_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 773 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> * PROTOBUF_NONNULL google::protobuf::Api::mutable_mixins()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880252)

<a id="sym-1880161"></a>

## google::protobuf::Api::_internal_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 776 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> & google::protobuf::Api::_internal_mixins() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880256)

<a id="sym-1880162"></a>

## google::protobuf::Api::_internal_mutable_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 777 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_mixins()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880257)

<a id="sym-1880163"></a>

## google::protobuf::Api::mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 779 · prototype

```
const::google::protobuf::Mixin & google::protobuf::Api::mixins(int index) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880253)

<a id="sym-1880164"></a>

## google::protobuf::Api::add_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 780 · prototype

```
::google::protobuf::Mixin * PROTOBUF_NONNULL google::protobuf::Api::add_mixins()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880254)

<a id="sym-1880165"></a>

## google::protobuf::Api::mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 781 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> & google::protobuf::Api::mixins() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880255)

<a id="sym-1880166"></a>

## google::protobuf::Api::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 783 · prototype

```
void google::protobuf::Api::clear_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880202)

Комментарий исходника

```
string name = 1;
```

<a id="sym-1880167"></a>

## google::protobuf::Api::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 784 · prototype

```
const std::string & google::protobuf::Api::name() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880203)

<a id="sym-1880168"></a>

## google::protobuf::Api::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 786 · prototype

```
void google::protobuf::Api::set_name(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880169"></a>

## google::protobuf::Api::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 787 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::mutable_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880205)

<a id="sym-1880170"></a>

## google::protobuf::Api::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 788 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Api::release_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880209)

<a id="sym-1880171"></a>

## google::protobuf::Api::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 789 · prototype

```
void google::protobuf::Api::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880210)

<a id="sym-1880172"></a>

## google::protobuf::Api::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 792 · prototype

```
const std::string & google::protobuf::Api::_internal_name() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880206)

<a id="sym-1880173"></a>

## google::protobuf::Api::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 793 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Api::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880174"></a>

## google::protobuf::Api::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 794 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880208)

<a id="sym-1880175"></a>

## google::protobuf::Api::clear_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 798 · prototype

```
void google::protobuf::Api::clear_version()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880230)

Комментарий исходника

```
string version = 4;
```

<a id="sym-1880176"></a>

## google::protobuf::Api::version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 799 · prototype

```
const std::string & google::protobuf::Api::version() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880231)

<a id="sym-1880177"></a>

## google::protobuf::Api::set_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 801 · prototype

```
void google::protobuf::Api::set_version(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880178"></a>

## google::protobuf::Api::mutable_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 802 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::mutable_version()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880233)

<a id="sym-1880179"></a>

## google::protobuf::Api::release_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 803 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Api::release_version()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880237)

<a id="sym-1880180"></a>

## google::protobuf::Api::set_allocated_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 804 · prototype

```
void google::protobuf::Api::set_allocated_version(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880238)

<a id="sym-1880181"></a>

## google::protobuf::Api::_internal_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 807 · prototype

```
const std::string & google::protobuf::Api::_internal_version() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880234)

<a id="sym-1880182"></a>

## google::protobuf::Api::_internal_set_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 808 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Api::_internal_set_version(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880183"></a>

## google::protobuf::Api::_internal_mutable_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 809 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_version()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880236)

<a id="sym-1880184"></a>

## google::protobuf::Api::has_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 813 · prototype

```
bool google::protobuf::Api::has_source_context() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880239)

Комментарий исходника

```
.google.protobuf.SourceContext source_context = 5;
```

<a id="sym-1880185"></a>

## google::protobuf::Api::clear_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 814 · prototype

```
void google::protobuf::Api::clear_source_context()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880186"></a>

## google::protobuf::Api::source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 815 · prototype

```
const::google::protobuf::SourceContext & google::protobuf::Api::source_context() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880241)

<a id="sym-1880187"></a>

## google::protobuf::Api::release_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 816 · prototype

```
::google::protobuf::SourceContext * PROTOBUF_NULLABLE google::protobuf::Api::release_source_context()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880243)

<a id="sym-1880188"></a>

## google::protobuf::Api::mutable_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 817 · prototype

```
::google::protobuf::SourceContext * PROTOBUF_NONNULL google::protobuf::Api::mutable_source_context()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880246)

<a id="sym-1880189"></a>

## google::protobuf::Api::set_allocated_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 818 · prototype

```
void google::protobuf::Api::set_allocated_source_context(::google::protobuf::SourceContext * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880247)

<a id="sym-1880190"></a>

## google::protobuf::Api::unsafe_arena_set_allocated_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 819 · prototype

```
void google::protobuf::Api::unsafe_arena_set_allocated_source_context(::google::protobuf::SourceContext * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880242)

<a id="sym-1880191"></a>

## google::protobuf::Api::unsafe_arena_release_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 820 · prototype

```
::google::protobuf::SourceContext * PROTOBUF_NULLABLE google::protobuf::Api::unsafe_arena_release_source_context()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880244)

<a id="sym-1880192"></a>

## google::protobuf::Api::_internal_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 823 · prototype

```
const::google::protobuf::SourceContext & google::protobuf::Api::_internal_source_context() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880240)

<a id="sym-1880193"></a>

## google::protobuf::Api::_internal_mutable_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 824 · prototype

```
::google::protobuf::SourceContext * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_source_context()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880245)

<a id="sym-1880194"></a>

## google::protobuf::Api::clear_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 828 · prototype

```
void google::protobuf::Api::clear_syntax()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880258)

Комментарий исходника

```
.google.protobuf.Syntax syntax = 7;
```

<a id="sym-1880195"></a>

## google::protobuf::Api::syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 829 · prototype

```
::google::protobuf::Syntax google::protobuf::Api::syntax() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880259)

<a id="sym-1880196"></a>

## google::protobuf::Api::set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 830 · prototype

```
void google::protobuf::Api::set_syntax(::google::protobuf::Syntax value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880260)

<a id="sym-1880197"></a>

## google::protobuf::Api::_internal_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 833 · prototype

```
::google::protobuf::Syntax google::protobuf::Api::_internal_syntax() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880261)

<a id="sym-1880198"></a>

## google::protobuf::Api::_internal_set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 834 · prototype

```
void google::protobuf::Api::_internal_set_syntax(::google::protobuf::Syntax value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880262)

<a id="sym-1880199"></a>

## google::protobuf::Api::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 853 · prototype

```
google::protobuf::Api::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880200"></a>

## google::protobuf::Api::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 854 · prototype

```
google::protobuf::Api::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880201"></a>

## google::protobuf::Api::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 857 · prototype

```
google::protobuf::Api::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Api & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880202"></a>

## google::protobuf::Api::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 895 · function

```
void google::protobuf::Api::clear_name()
```

AST · строки 895–899

```
896 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
897 Вызывает _impl_.name_.ClearToEmpty()
898 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1880203"></a>

## google::protobuf::Api::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 900 · function

```
const std::string & google::protobuf::Api::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 900–904

```
903 Возвращает _internal_name()
```

<a id="sym-1880204"></a>

## google::protobuf::Api::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 906 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Api::set_name(Arg_ && arg,Args_...args)
```

AST · строки 906–911

```
907 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
908 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
909 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880205"></a>

## google::protobuf::Api::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 912 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::mutable_name()
```

AST · строки 912–917

```
914 Объявляет — std::string* _s = _internal_mutable_name();
916 Возвращает _s
```

<a id="sym-1880206"></a>

## google::protobuf::Api::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 918 · function

```
const std::string & google::protobuf::Api::_internal_name() const
```

Границы Ctags · строки 918–921

```
919 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
920 Возвращает _impl_.name_.Get()
```

<a id="sym-1880207"></a>

## google::protobuf::Api::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 922 · function

```
void google::protobuf::Api::_internal_set_name(const std::string & value)
```

AST · строки 922–926

```
923 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
924 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
925 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1880208"></a>

## google::protobuf::Api::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 927 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_name()
```

AST · строки 927–931

```
928 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
929 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
930 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1880209"></a>

## google::protobuf::Api::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 932 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Api::release_name()
```

AST · строки 932–944

```
933 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
935 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
936   Возвращает nullptr
938 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
939 Объявляет — auto* released = _impl_.name_.Release();
940 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
941   Вызывает _impl_.name_.Set("", GetArena())
943 Возвращает released
```

<a id="sym-1880210"></a>

## google::protobuf::Api::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 945 · function

```
void google::protobuf::Api::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 945–957

```
946 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
947 Если (value != nullptr)
948   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
949 Иначе
950   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
952 Вызывает _impl_.name_.SetAllocated(value, GetArena())
953 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
954   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1880211"></a>

## google::protobuf::Api::_internal_methods_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 960 · function

```
int google::protobuf::Api::_internal_methods_size() const
```

AST · строки 960–962

```
961 Возвращает _internal_methods().size()
```

<a id="sym-1880212"></a>

## google::protobuf::Api::methods_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 963 · function

```
int google::protobuf::Api::methods_size() const
```

Возвращает результат _internal_methods_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–965

```
964 Возвращает _internal_methods_size()
```

<a id="sym-1880213"></a>

## google::protobuf::Api::clear_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 966 · function

```
void google::protobuf::Api::clear_methods()
```

AST · строки 966–969

```
967 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
968 Вызывает _impl_.methods_.Clear()
```

<a id="sym-1880214"></a>

## google::protobuf::Api::mutable_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 970 · function

```
::google::protobuf::Method * PROTOBUF_NONNULL google::protobuf::Api::mutable_methods(int index)
```

AST · строки 970–974

```
973 Возвращает _internal_mutable_methods()->Mutable(index)
```

<a id="sym-1880215"></a>

## google::protobuf::Api::mutable_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 975 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Method> * PROTOBUF_NONNULL google::protobuf::Api::mutable_methods()
```

AST · строки 975–980

```
978 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
979 Возвращает _internal_mutable_methods()
```

<a id="sym-1880216"></a>

## google::protobuf::Api::methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 981 · function

```
const::google::protobuf::Method & google::protobuf::Api::methods(int index) const
```

Границы Ctags · строки 981–985

```
984 Возвращает _internal_methods().Get(index)
```

<a id="sym-1880217"></a>

## google::protobuf::Api::add_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 986 · function

```
::google::protobuf::Method * PROTOBUF_NONNULL google::protobuf::Api::add_methods()
```

AST · строки 986–992

```
988 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
989 Объявляет — ::google::protobuf::Method* _add = _internal_mutable_methods()->Add();
991 Возвращает _add
```

<a id="sym-1880218"></a>

## google::protobuf::Api::methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 993 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Method> & google::protobuf::Api::methods() const
```

Возвращает результат _internal_methods без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 993–997

```
996 Возвращает _internal_methods()
```

<a id="sym-1880219"></a>

## google::protobuf::Api::_internal_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 999 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Method> & google::protobuf::Api::_internal_methods() const
```

AST · строки 999–1002

```
1000 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1001 Возвращает _impl_.methods_
```

<a id="sym-1880220"></a>

## google::protobuf::Api::_internal_mutable_methods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1004 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Method> * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_methods()
```

AST · строки 1004–1007

```
1005 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1006 Возвращает &_impl_.methods_
```

<a id="sym-1880221"></a>

## google::protobuf::Api::_internal_options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1010 · function

```
int google::protobuf::Api::_internal_options_size() const
```

AST · строки 1010–1012

```
1011 Возвращает _internal_options().size()
```

<a id="sym-1880222"></a>

## google::protobuf::Api::options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1013 · function

```
int google::protobuf::Api::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1015

```
1014 Возвращает _internal_options_size()
```

<a id="sym-1880223"></a>

## google::protobuf::Api::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1016 · function

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Api::mutable_options(int index)
```

AST · строки 1016–1020

```
1019 Возвращает _internal_mutable_options()->Mutable(index)
```

<a id="sym-1880224"></a>

## google::protobuf::Api::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1021 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Api::mutable_options()
```

AST · строки 1021–1026

```
1024 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1025 Возвращает _internal_mutable_options()
```

<a id="sym-1880225"></a>

## google::protobuf::Api::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1027 · function

```
const::google::protobuf::Option & google::protobuf::Api::options(int index) const
```

Границы Ctags · строки 1027–1031

```
1030 Возвращает _internal_options().Get(index)
```

<a id="sym-1880226"></a>

## google::protobuf::Api::add_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1032 · function

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Api::add_options()
```

AST · строки 1032–1038

```
1034 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1035 Объявляет — ::google::protobuf::Option* _add = _internal_mutable_options()->Add();
1037 Возвращает _add
```

<a id="sym-1880227"></a>

## google::protobuf::Api::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1039 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Api::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1039–1043

```
1042 Возвращает _internal_options()
```

<a id="sym-1880228"></a>

## google::protobuf::Api::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1045 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Api::_internal_options() const
```

AST · строки 1045–1048

```
1046 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1047 Возвращает _impl_.options_
```

<a id="sym-1880229"></a>

## google::protobuf::Api::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1050 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_options()
```

AST · строки 1050–1053

```
1051 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1052 Возвращает &_impl_.options_
```

<a id="sym-1880230"></a>

## google::protobuf::Api::clear_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1056 · function

```
void google::protobuf::Api::clear_version()
```

AST · строки 1056–1060

```
1057 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1058 Вызывает _impl_.version_.ClearToEmpty()
1059 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1880231"></a>

## google::protobuf::Api::version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1061 · function

```
const std::string & google::protobuf::Api::version() const
```

Возвращает результат _internal_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1061–1065

```
1064 Возвращает _internal_version()
```

<a id="sym-1880232"></a>

## google::protobuf::Api::set_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1067 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Api::set_version(Arg_ && arg,Args_...args)
```

AST · строки 1067–1072

```
1068 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1069 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1070 Вызывает _impl_.version_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880233"></a>

## google::protobuf::Api::mutable_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1073 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::mutable_version()
```

AST · строки 1073–1078

```
1075 Объявляет — std::string* _s = _internal_mutable_version();
1077 Возвращает _s
```

<a id="sym-1880234"></a>

## google::protobuf::Api::_internal_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1079 · function

```
const std::string & google::protobuf::Api::_internal_version() const
```

Границы Ctags · строки 1079–1082

```
1080 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1081 Возвращает _impl_.version_.Get()
```

<a id="sym-1880235"></a>

## google::protobuf::Api::_internal_set_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1083 · function

```
void google::protobuf::Api::_internal_set_version(const std::string & value)
```

AST · строки 1083–1087

```
1084 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1085 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1086 Вызывает _impl_.version_.Set(value, GetArena())
```

<a id="sym-1880236"></a>

## google::protobuf::Api::_internal_mutable_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1088 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_version()
```

AST · строки 1088–1092

```
1089 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1090 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1091 Возвращает _impl_.version_.Mutable( GetArena())
```

<a id="sym-1880237"></a>

## google::protobuf::Api::release_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1093 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Api::release_version()
```

AST · строки 1093–1105

```
1094 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1096 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
1097   Возвращает nullptr
1099 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1100 Объявляет — auto* released = _impl_.version_.Release();
1101 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1102   Вызывает _impl_.version_.Set("", GetArena())
1104 Возвращает released
```

<a id="sym-1880238"></a>

## google::protobuf::Api::set_allocated_version

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1106 · function

```
void google::protobuf::Api::set_allocated_version(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1106–1118

```
1107 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1108 Если (value != nullptr)
1109   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1110 Иначе
1111   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1113 Вызывает _impl_.version_.SetAllocated(value, GetArena())
1114 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.version_.IsDefault())
1115   Вызывает _impl_.version_.Set("", GetArena())
```

<a id="sym-1880239"></a>

## google::protobuf::Api::has_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1121 · function

```
bool google::protobuf::Api::has_source_context() const
```

AST · строки 1121–1125

```
1122 Объявляет — bool value = (_impl_._has_bits_[0] & 0x00000004u) != 0;
1123 Вызывает PROTOBUF_ASSUME(!value || _impl_.source_context_ != nullptr)
1124 Возвращает value
```

<a id="sym-1880240"></a>

## google::protobuf::Api::_internal_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1126 · function

```
const::google::protobuf::SourceContext & google::protobuf::Api::_internal_source_context() const
```

Границы Ctags · строки 1126–1130

```
1127 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1128 Объявляет — const ::google::protobuf::SourceContext* p = _impl_.source_context_;
1129 Возвращает p != nullptr ? *p : reinterpret_cast<const ::google::protobuf::SourceContext&>(::google::protobuf::_SourceContext_default_instance_)
```

<a id="sym-1880241"></a>

## google::protobuf::Api::source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1131 · function

```
const::google::protobuf::SourceContext & google::protobuf::Api::source_context() const
```

Возвращает результат _internal_source_context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1131–1134

```
1133 Возвращает _internal_source_context()
```

<a id="sym-1880242"></a>

## google::protobuf::Api::unsafe_arena_set_allocated_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1135 · function

```
void google::protobuf::Api::unsafe_arena_set_allocated_source_context(::google::protobuf::SourceContext * PROTOBUF_NULLABLE value)
```

AST · строки 1135–1148

```
1137 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1138 Если (GetArena() == nullptr)
1139   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.source_context_)
1141 Записывает в _impl_.source_context_ значение reinterpret_cast<::google::protobuf::SourceContext*>(value)
1142 Если (value != nullptr)
1143   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1144 Иначе
1145   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1880243"></a>

## google::protobuf::Api::release_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1149 · function

```
::google::protobuf::SourceContext * PROTOBUF_NULLABLE google::protobuf::Api::release_source_context()
```

AST · строки 1149–1167

```
1150 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1152 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1153 Объявляет — ::google::protobuf::SourceContext* released = _impl_.source_context_;
1154 Записывает в _impl_.source_context_ значение nullptr
1155 Если (::google::protobuf::internal::DebugHardenForceCopyInRelease())
1156   Объявляет — auto* old = reinterpret_cast<::google::protobuf::MessageLite*>(released);
1157   Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
1158   Если (GetArena() == nullptr)
1159     Операция — delete old
1161 Иначе
1162   Если (GetArena() != nullptr)
1163     Записывает в released значение ::google::protobuf::internal::DuplicateIfNonNull(released)
1166 Возвращает released
```

<a id="sym-1880244"></a>

## google::protobuf::Api::unsafe_arena_release_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1168 · function

```
::google::protobuf::SourceContext * PROTOBUF_NULLABLE google::protobuf::Api::unsafe_arena_release_source_context()
```

AST · строки 1168–1176

```
1169 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1172 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1173 Объявляет — ::google::protobuf::SourceContext* temp = _impl_.source_context_;
1174 Записывает в _impl_.source_context_ значение nullptr
1175 Возвращает temp
```

<a id="sym-1880245"></a>

## google::protobuf::Api::_internal_mutable_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1177 · function

```
::google::protobuf::SourceContext * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_source_context()
```

AST · строки 1177–1184

```
1178 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1179 Если (_impl_.source_context_ == nullptr)
1180   Объявляет — auto* p = ::google::protobuf::Message::DefaultConstruct<::google::protobuf::SourceContext>(GetArena());
1181   Записывает в _impl_.source_context_ значение reinterpret_cast<::google::protobuf::SourceContext*>(p)
1183 Возвращает _impl_.source_context_
```

<a id="sym-1880246"></a>

## google::protobuf::Api::mutable_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1185 · function

```
::google::protobuf::SourceContext * PROTOBUF_NONNULL google::protobuf::Api::mutable_source_context()
```

AST · строки 1185–1191

```
1187 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1188 Объявляет — ::google::protobuf::SourceContext* _msg = _internal_mutable_source_context();
1190 Возвращает _msg
```

<a id="sym-1880247"></a>

## google::protobuf::Api::set_allocated_source_context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1192 · function

```
void google::protobuf::Api::set_allocated_source_context(::google::protobuf::SourceContext * PROTOBUF_NULLABLE value)
```

AST · строки 1192–1211

```
1193 Объявляет — ::google::protobuf::Arena* message_arena = GetArena();
1194 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1195 Если (message_arena == nullptr)
1196   Операция — delete reinterpret_cast<::google::protobuf::MessageLite*>(_impl_.source_context_)
1199 Если (value != nullptr)
1200   Объявляет — ::google::protobuf::Arena* submessage_arena = reinterpret_cast<::google::protobuf::Message*>(value)->GetArena();
1201   Если (message_arena != submessage_arena)
1202     Записывает в value значение ::google::protobuf::internal::GetOwnedMessage(message_arena, value, submessage_arena)
1204   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1205 Иначе
1206   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1209 Записывает в _impl_.source_context_ значение reinterpret_cast<::google::protobuf::SourceContext*>(value)
```

<a id="sym-1880248"></a>

## google::protobuf::Api::_internal_mixins_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1214 · function

```
int google::protobuf::Api::_internal_mixins_size() const
```

AST · строки 1214–1216

```
1215 Возвращает _internal_mixins().size()
```

<a id="sym-1880249"></a>

## google::protobuf::Api::mixins_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1217 · function

```
int google::protobuf::Api::mixins_size() const
```

Возвращает результат _internal_mixins_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1217–1219

```
1218 Возвращает _internal_mixins_size()
```

<a id="sym-1880250"></a>

## google::protobuf::Api::clear_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1220 · function

```
void google::protobuf::Api::clear_mixins()
```

AST · строки 1220–1223

```
1221 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1222 Вызывает _impl_.mixins_.Clear()
```

<a id="sym-1880251"></a>

## google::protobuf::Api::mutable_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1224 · function

```
::google::protobuf::Mixin * PROTOBUF_NONNULL google::protobuf::Api::mutable_mixins(int index)
```

AST · строки 1224–1228

```
1227 Возвращает _internal_mutable_mixins()->Mutable(index)
```

<a id="sym-1880252"></a>

## google::protobuf::Api::mutable_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1229 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> * PROTOBUF_NONNULL google::protobuf::Api::mutable_mixins()
```

AST · строки 1229–1234

```
1232 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1233 Возвращает _internal_mutable_mixins()
```

<a id="sym-1880253"></a>

## google::protobuf::Api::mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1235 · function

```
const::google::protobuf::Mixin & google::protobuf::Api::mixins(int index) const
```

Границы Ctags · строки 1235–1239

```
1238 Возвращает _internal_mixins().Get(index)
```

<a id="sym-1880254"></a>

## google::protobuf::Api::add_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1240 · function

```
::google::protobuf::Mixin * PROTOBUF_NONNULL google::protobuf::Api::add_mixins()
```

AST · строки 1240–1246

```
1242 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1243 Объявляет — ::google::protobuf::Mixin* _add = _internal_mutable_mixins()->Add();
1245 Возвращает _add
```

<a id="sym-1880255"></a>

## google::protobuf::Api::mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1247 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> & google::protobuf::Api::mixins() const
```

Возвращает результат _internal_mixins без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1247–1251

```
1250 Возвращает _internal_mixins()
```

<a id="sym-1880256"></a>

## google::protobuf::Api::_internal_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1253 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> & google::protobuf::Api::_internal_mixins() const
```

AST · строки 1253–1256

```
1254 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1255 Возвращает _impl_.mixins_
```

<a id="sym-1880257"></a>

## google::protobuf::Api::_internal_mutable_mixins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1258 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Mixin> * PROTOBUF_NONNULL google::protobuf::Api::_internal_mutable_mixins()
```

AST · строки 1258–1261

```
1259 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1260 Возвращает &_impl_.mixins_
```

<a id="sym-1880258"></a>

## google::protobuf::Api::clear_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1264 · function

```
void google::protobuf::Api::clear_syntax()
```

AST · строки 1264–1268

```
1265 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1266 Записывает в _impl_.syntax_ значение 0
1267 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1880259"></a>

## google::protobuf::Api::syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1269 · function

```
::google::protobuf::Syntax google::protobuf::Api::syntax() const
```

Возвращает результат _internal_syntax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1269–1272

```
1271 Возвращает _internal_syntax()
```

<a id="sym-1880260"></a>

## google::protobuf::Api::set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1273 · function

```
void google::protobuf::Api::set_syntax(::google::protobuf::Syntax value)
```

AST · строки 1273–1277

```
1274 Вызывает _internal_set_syntax(value)
1275 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1880261"></a>

## google::protobuf::Api::_internal_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1278 · function

```
::google::protobuf::Syntax google::protobuf::Api::_internal_syntax() const
```

AST · строки 1278–1281

```
1279 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1280 Возвращает static_cast<::google::protobuf::Syntax>(_impl_.syntax_)
```

<a id="sym-1880262"></a>

## google::protobuf::Api::_internal_set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1282 · function

```
void google::protobuf::Api::_internal_set_syntax(::google::protobuf::Syntax value)
```

AST · строки 1282–1285

```
1283 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1284 Записывает в _impl_.syntax_ значение value
```

<a id="sym-1880263"></a>

## google::protobuf::Method::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1292 · function

```
void google::protobuf::Method::clear_name()
```

AST · строки 1292–1296

```
1293 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1294 Вызывает _impl_.name_.ClearToEmpty()
1295 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1880264"></a>

## google::protobuf::Method::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1297 · function

```
const std::string & google::protobuf::Method::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1297–1301

```
1300 Возвращает _internal_name()
```

<a id="sym-1880265"></a>

## google::protobuf::Method::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1303 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Method::set_name(Arg_ && arg,Args_...args)
```

AST · строки 1303–1308

```
1304 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1305 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1306 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880266"></a>

## google::protobuf::Method::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1309 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::mutable_name()
```

AST · строки 1309–1314

```
1311 Объявляет — std::string* _s = _internal_mutable_name();
1313 Возвращает _s
```

<a id="sym-1880267"></a>

## google::protobuf::Method::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1315 · function

```
const std::string & google::protobuf::Method::_internal_name() const
```

Границы Ctags · строки 1315–1318

```
1316 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1317 Возвращает _impl_.name_.Get()
```

<a id="sym-1880268"></a>

## google::protobuf::Method::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1319 · function

```
void google::protobuf::Method::_internal_set_name(const std::string & value)
```

AST · строки 1319–1323

```
1320 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1321 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1322 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1880269"></a>

## google::protobuf::Method::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1324 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_name()
```

AST · строки 1324–1328

```
1325 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1326 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1327 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1880270"></a>

## google::protobuf::Method::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1329 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Method::release_name()
```

AST · строки 1329–1341

```
1330 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1332 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
1333   Возвращает nullptr
1335 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1336 Объявляет — auto* released = _impl_.name_.Release();
1337 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1338   Вызывает _impl_.name_.Set("", GetArena())
1340 Возвращает released
```

<a id="sym-1880271"></a>

## google::protobuf::Method::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1342 · function

```
void google::protobuf::Method::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1342–1354

```
1343 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1344 Если (value != nullptr)
1345   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1346 Иначе
1347   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1349 Вызывает _impl_.name_.SetAllocated(value, GetArena())
1350 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
1351   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1880272"></a>

## google::protobuf::Method::clear_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1357 · function

```
void google::protobuf::Method::clear_request_type_url()
```

AST · строки 1357–1361

```
1358 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1359 Вызывает _impl_.request_type_url_.ClearToEmpty()
1360 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1880273"></a>

## google::protobuf::Method::request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1362 · function

```
const std::string & google::protobuf::Method::request_type_url() const
```

Возвращает результат _internal_request_type_url без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1362–1366

```
1365 Возвращает _internal_request_type_url()
```

<a id="sym-1880274"></a>

## google::protobuf::Method::set_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1368 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Method::set_request_type_url(Arg_ && arg,Args_...args)
```

AST · строки 1368–1373

```
1369 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1370 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1371 Вызывает _impl_.request_type_url_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880275"></a>

## google::protobuf::Method::mutable_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1374 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::mutable_request_type_url()
```

AST · строки 1374–1379

```
1376 Объявляет — std::string* _s = _internal_mutable_request_type_url();
1378 Возвращает _s
```

<a id="sym-1880276"></a>

## google::protobuf::Method::_internal_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1380 · function

```
const std::string & google::protobuf::Method::_internal_request_type_url() const
```

Границы Ctags · строки 1380–1383

```
1381 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1382 Возвращает _impl_.request_type_url_.Get()
```

<a id="sym-1880277"></a>

## google::protobuf::Method::_internal_set_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1384 · function

```
void google::protobuf::Method::_internal_set_request_type_url(const std::string & value)
```

AST · строки 1384–1388

```
1385 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1386 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1387 Вызывает _impl_.request_type_url_.Set(value, GetArena())
```

<a id="sym-1880278"></a>

## google::protobuf::Method::_internal_mutable_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1389 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_request_type_url()
```

AST · строки 1389–1393

```
1390 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1391 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1392 Возвращает _impl_.request_type_url_.Mutable( GetArena())
```

<a id="sym-1880279"></a>

## google::protobuf::Method::release_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1394 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Method::release_request_type_url()
```

AST · строки 1394–1406

```
1395 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1397 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
1398   Возвращает nullptr
1400 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1401 Объявляет — auto* released = _impl_.request_type_url_.Release();
1402 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1403   Вызывает _impl_.request_type_url_.Set("", GetArena())
1405 Возвращает released
```

<a id="sym-1880280"></a>

## google::protobuf::Method::set_allocated_request_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1407 · function

```
void google::protobuf::Method::set_allocated_request_type_url(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1407–1419

```
1408 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1409 Если (value != nullptr)
1410   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1411 Иначе
1412   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1414 Вызывает _impl_.request_type_url_.SetAllocated(value, GetArena())
1415 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.request_type_url_.IsDefault())
1416   Вызывает _impl_.request_type_url_.Set("", GetArena())
```

<a id="sym-1880281"></a>

## google::protobuf::Method::clear_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1422 · function

```
void google::protobuf::Method::clear_request_streaming()
```

AST · строки 1422–1426

```
1423 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1424 Записывает в _impl_.request_streaming_ значение false
1425 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000008u
```

<a id="sym-1880282"></a>

## google::protobuf::Method::request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1427 · function

```
bool google::protobuf::Method::request_streaming() const
```

Возвращает результат _internal_request_streaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1427–1430

```
1429 Возвращает _internal_request_streaming()
```

<a id="sym-1880283"></a>

## google::protobuf::Method::set_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1431 · function

```
void google::protobuf::Method::set_request_streaming(bool value)
```

AST · строки 1431–1435

```
1432 Вызывает _internal_set_request_streaming(value)
1433 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000008u
```

<a id="sym-1880284"></a>

## google::protobuf::Method::_internal_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1436 · function

```
bool google::protobuf::Method::_internal_request_streaming() const
```

AST · строки 1436–1439

```
1437 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1438 Возвращает _impl_.request_streaming_
```

<a id="sym-1880285"></a>

## google::protobuf::Method::_internal_set_request_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1440 · function

```
void google::protobuf::Method::_internal_set_request_streaming(bool value)
```

AST · строки 1440–1443

```
1441 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1442 Записывает в _impl_.request_streaming_ значение value
```

<a id="sym-1880286"></a>

## google::protobuf::Method::clear_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1446 · function

```
void google::protobuf::Method::clear_response_type_url()
```

AST · строки 1446–1450

```
1447 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1448 Вызывает _impl_.response_type_url_.ClearToEmpty()
1449 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
```

<a id="sym-1880287"></a>

## google::protobuf::Method::response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1451 · function

```
const std::string & google::protobuf::Method::response_type_url() const
```

Возвращает результат _internal_response_type_url без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1451–1455

```
1454 Возвращает _internal_response_type_url()
```

<a id="sym-1880288"></a>

## google::protobuf::Method::set_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1457 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Method::set_response_type_url(Arg_ && arg,Args_...args)
```

AST · строки 1457–1462

```
1458 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1459 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1460 Вызывает _impl_.response_type_url_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880289"></a>

## google::protobuf::Method::mutable_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1463 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::mutable_response_type_url()
```

AST · строки 1463–1468

```
1465 Объявляет — std::string* _s = _internal_mutable_response_type_url();
1467 Возвращает _s
```

<a id="sym-1880290"></a>

## google::protobuf::Method::_internal_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1469 · function

```
const std::string & google::protobuf::Method::_internal_response_type_url() const
```

Границы Ctags · строки 1469–1472

```
1470 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1471 Возвращает _impl_.response_type_url_.Get()
```

<a id="sym-1880291"></a>

## google::protobuf::Method::_internal_set_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1473 · function

```
void google::protobuf::Method::_internal_set_response_type_url(const std::string & value)
```

AST · строки 1473–1477

```
1474 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1475 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1476 Вызывает _impl_.response_type_url_.Set(value, GetArena())
```

<a id="sym-1880292"></a>

## google::protobuf::Method::_internal_mutable_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1478 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_response_type_url()
```

AST · строки 1478–1482

```
1479 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1480 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1481 Возвращает _impl_.response_type_url_.Mutable( GetArena())
```

<a id="sym-1880293"></a>

## google::protobuf::Method::release_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1483 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Method::release_response_type_url()
```

AST · строки 1483–1495

```
1484 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1486 Если ((_impl_._has_bits_[0] & 0x00000004u) == 0)
1487   Возвращает nullptr
1489 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1490 Объявляет — auto* released = _impl_.response_type_url_.Release();
1491 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1492   Вызывает _impl_.response_type_url_.Set("", GetArena())
1494 Возвращает released
```

<a id="sym-1880294"></a>

## google::protobuf::Method::set_allocated_response_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1496 · function

```
void google::protobuf::Method::set_allocated_response_type_url(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1496–1508

```
1497 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1498 Если (value != nullptr)
1499   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000004u
1500 Иначе
1501   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000004u
1503 Вызывает _impl_.response_type_url_.SetAllocated(value, GetArena())
1504 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.response_type_url_.IsDefault())
1505   Вызывает _impl_.response_type_url_.Set("", GetArena())
```

<a id="sym-1880295"></a>

## google::protobuf::Method::clear_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1511 · function

```
void google::protobuf::Method::clear_response_streaming()
```

AST · строки 1511–1515

```
1512 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1513 Записывает в _impl_.response_streaming_ значение false
1514 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000010u
```

<a id="sym-1880296"></a>

## google::protobuf::Method::response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1516 · function

```
bool google::protobuf::Method::response_streaming() const
```

Возвращает результат _internal_response_streaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1516–1519

```
1518 Возвращает _internal_response_streaming()
```

<a id="sym-1880297"></a>

## google::protobuf::Method::set_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1520 · function

```
void google::protobuf::Method::set_response_streaming(bool value)
```

AST · строки 1520–1524

```
1521 Вызывает _internal_set_response_streaming(value)
1522 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000010u
```

<a id="sym-1880298"></a>

## google::protobuf::Method::_internal_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1525 · function

```
bool google::protobuf::Method::_internal_response_streaming() const
```

AST · строки 1525–1528

```
1526 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1527 Возвращает _impl_.response_streaming_
```

<a id="sym-1880299"></a>

## google::protobuf::Method::_internal_set_response_streaming

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1529 · function

```
void google::protobuf::Method::_internal_set_response_streaming(bool value)
```

AST · строки 1529–1532

```
1530 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1531 Записывает в _impl_.response_streaming_ значение value
```

<a id="sym-1880300"></a>

## google::protobuf::Method::_internal_options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1535 · function

```
int google::protobuf::Method::_internal_options_size() const
```

AST · строки 1535–1537

```
1536 Возвращает _internal_options().size()
```

<a id="sym-1880301"></a>

## google::protobuf::Method::options_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1538 · function

```
int google::protobuf::Method::options_size() const
```

Возвращает результат _internal_options_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1538–1540

```
1539 Возвращает _internal_options_size()
```

<a id="sym-1880302"></a>

## google::protobuf::Method::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1541 · function

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Method::mutable_options(int index)
```

AST · строки 1541–1545

```
1544 Возвращает _internal_mutable_options()->Mutable(index)
```

<a id="sym-1880303"></a>

## google::protobuf::Method::mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1546 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Method::mutable_options()
```

AST · строки 1546–1551

```
1549 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1550 Возвращает _internal_mutable_options()
```

<a id="sym-1880304"></a>

## google::protobuf::Method::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1552 · function

```
const::google::protobuf::Option & google::protobuf::Method::options(int index) const
```

Границы Ctags · строки 1552–1556

```
1555 Возвращает _internal_options().Get(index)
```

<a id="sym-1880305"></a>

## google::protobuf::Method::add_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1557 · function

```
::google::protobuf::Option * PROTOBUF_NONNULL google::protobuf::Method::add_options()
```

AST · строки 1557–1563

```
1559 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1560 Объявляет — ::google::protobuf::Option* _add = _internal_mutable_options()->Add();
1562 Возвращает _add
```

<a id="sym-1880306"></a>

## google::protobuf::Method::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1564 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Method::options() const
```

Возвращает результат _internal_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1564–1568

```
1567 Возвращает _internal_options()
```

<a id="sym-1880307"></a>

## google::protobuf::Method::_internal_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1570 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Option> & google::protobuf::Method::_internal_options() const
```

AST · строки 1570–1573

```
1571 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1572 Возвращает _impl_.options_
```

<a id="sym-1880308"></a>

## google::protobuf::Method::_internal_mutable_options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1575 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Option> * PROTOBUF_NONNULL google::protobuf::Method::_internal_mutable_options()
```

AST · строки 1575–1578

```
1576 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1577 Возвращает &_impl_.options_
```

<a id="sym-1880309"></a>

## google::protobuf::Method::clear_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1581 · function

```
void google::protobuf::Method::clear_syntax()
```

AST · строки 1581–1585

```
1582 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1583 Записывает в _impl_.syntax_ значение 0
1584 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000020u
```

<a id="sym-1880310"></a>

## google::protobuf::Method::syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1586 · function

```
::google::protobuf::Syntax google::protobuf::Method::syntax() const
```

Возвращает результат _internal_syntax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1586–1589

```
1588 Возвращает _internal_syntax()
```

<a id="sym-1880311"></a>

## google::protobuf::Method::set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1590 · function

```
void google::protobuf::Method::set_syntax(::google::protobuf::Syntax value)
```

AST · строки 1590–1594

```
1591 Вызывает _internal_set_syntax(value)
1592 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000020u
```

<a id="sym-1880312"></a>

## google::protobuf::Method::_internal_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1595 · function

```
::google::protobuf::Syntax google::protobuf::Method::_internal_syntax() const
```

AST · строки 1595–1598

```
1596 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1597 Возвращает static_cast<::google::protobuf::Syntax>(_impl_.syntax_)
```

<a id="sym-1880313"></a>

## google::protobuf::Method::_internal_set_syntax

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1599 · function

```
void google::protobuf::Method::_internal_set_syntax(::google::protobuf::Syntax value)
```

AST · строки 1599–1602

```
1600 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1601 Записывает в _impl_.syntax_ значение value
```

<a id="sym-1880314"></a>

## google::protobuf::Mixin::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1609 · function

```
void google::protobuf::Mixin::clear_name()
```

AST · строки 1609–1613

```
1610 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1611 Вызывает _impl_.name_.ClearToEmpty()
1612 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1880315"></a>

## google::protobuf::Mixin::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1614 · function

```
const std::string & google::protobuf::Mixin::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1614–1618

```
1617 Возвращает _internal_name()
```

<a id="sym-1880316"></a>

## google::protobuf::Mixin::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1620 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Mixin::set_name(Arg_ && arg,Args_...args)
```

AST · строки 1620–1625

```
1621 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1622 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1623 Вызывает _impl_.name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880317"></a>

## google::protobuf::Mixin::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1626 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::mutable_name()
```

AST · строки 1626–1631

```
1628 Объявляет — std::string* _s = _internal_mutable_name();
1630 Возвращает _s
```

<a id="sym-1880318"></a>

## google::protobuf::Mixin::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1632 · function

```
const std::string & google::protobuf::Mixin::_internal_name() const
```

Границы Ctags · строки 1632–1635

```
1633 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1634 Возвращает _impl_.name_.Get()
```

<a id="sym-1880319"></a>

## google::protobuf::Mixin::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1636 · function

```
void google::protobuf::Mixin::_internal_set_name(const std::string & value)
```

AST · строки 1636–1640

```
1637 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1638 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1639 Вызывает _impl_.name_.Set(value, GetArena())
```

<a id="sym-1880320"></a>

## google::protobuf::Mixin::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1641 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::_internal_mutable_name()
```

AST · строки 1641–1645

```
1642 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1643 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1644 Возвращает _impl_.name_.Mutable( GetArena())
```

<a id="sym-1880321"></a>

## google::protobuf::Mixin::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1646 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Mixin::release_name()
```

AST · строки 1646–1658

```
1647 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1649 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
1650   Возвращает nullptr
1652 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1653 Объявляет — auto* released = _impl_.name_.Release();
1654 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1655   Вызывает _impl_.name_.Set("", GetArena())
1657 Возвращает released
```

<a id="sym-1880322"></a>

## google::protobuf::Mixin::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1659 · function

```
void google::protobuf::Mixin::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1659–1671

```
1660 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1661 Если (value != nullptr)
1662   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
1663 Иначе
1664   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
1666 Вызывает _impl_.name_.SetAllocated(value, GetArena())
1667 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.name_.IsDefault())
1668   Вызывает _impl_.name_.Set("", GetArena())
```

<a id="sym-1880323"></a>

## google::protobuf::Mixin::clear_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1674 · function

```
void google::protobuf::Mixin::clear_root()
```

AST · строки 1674–1678

```
1675 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1676 Вызывает _impl_.root_.ClearToEmpty()
1677 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1880324"></a>

## google::protobuf::Mixin::root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1679 · function

```
const std::string & google::protobuf::Mixin::root() const
```

Возвращает результат _internal_root без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1679–1683

```
1682 Возвращает _internal_root()
```

<a id="sym-1880325"></a>

## google::protobuf::Mixin::set_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1685 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Mixin::set_root(Arg_ && arg,Args_...args)
```

AST · строки 1685–1690

```
1686 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1687 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1688 Вызывает _impl_.root_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1880326"></a>

## google::protobuf::Mixin::mutable_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1691 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::mutable_root()
```

AST · строки 1691–1696

```
1693 Объявляет — std::string* _s = _internal_mutable_root();
1695 Возвращает _s
```

<a id="sym-1880327"></a>

## google::protobuf::Mixin::_internal_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1697 · function

```
const std::string & google::protobuf::Mixin::_internal_root() const
```

Границы Ctags · строки 1697–1700

```
1698 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1699 Возвращает _impl_.root_.Get()
```

<a id="sym-1880328"></a>

## google::protobuf::Mixin::_internal_set_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1701 · function

```
void google::protobuf::Mixin::_internal_set_root(const std::string & value)
```

AST · строки 1701–1705

```
1702 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1703 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1704 Вызывает _impl_.root_.Set(value, GetArena())
```

<a id="sym-1880329"></a>

## google::protobuf::Mixin::_internal_mutable_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1706 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::_internal_mutable_root()
```

AST · строки 1706–1710

```
1707 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1708 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1709 Возвращает _impl_.root_.Mutable( GetArena())
```

<a id="sym-1880330"></a>

## google::protobuf::Mixin::release_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1711 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Mixin::release_root()
```

AST · строки 1711–1723

```
1712 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1714 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
1715   Возвращает nullptr
1717 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1718 Объявляет — auto* released = _impl_.root_.Release();
1719 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
1720   Вызывает _impl_.root_.Set("", GetArena())
1722 Возвращает released
```

<a id="sym-1880331"></a>

## google::protobuf::Mixin::set_allocated_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 1724 · function

```
void google::protobuf::Mixin::set_allocated_root(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1724–1736

```
1725 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1726 Если (value != nullptr)
1727   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
1728 Иначе
1729   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
1731 Вызывает _impl_.root_.SetAllocated(value, GetArena())
1732 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.root_.IsDefault())
1733   Вызывает _impl_.root_.Set("", GetArena())
```

<a id="sym-1880332"></a>

## google::protobuf::internal::arena_delete_object

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 80 · function

```
void google::protobuf::internal::arena_delete_object(void * object)
```

AST · строки 80–82

```
81 Операция — delete reinterpret_cast<T*>(object)
```

<a id="sym-1880333"></a>

## google::protobuf::internal::CanUseInternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 84 · function

```
bool google::protobuf::internal::CanUseInternalSwap(Arena * lhs,Arena * rhs)
```

AST · строки 84–92

```
85 Если (DebugHardenForceCopyInSwap())
88   Возвращает lhs != nullptr && lhs == rhs
89 Иначе
90   Возвращает lhs == rhs
```

<a id="sym-1880334"></a>

## google::protobuf::internal::CanMoveWithInternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 94 · function

```
bool google::protobuf::internal::CanMoveWithInternalSwap(Arena * lhs,Arena * rhs)
```

AST · строки 94–102

```
95 Если (DebugHardenForceCopyInMove())
98   Возвращает lhs != nullptr && lhs == rhs
99 Иначе
100   Возвращает lhs == rhs
```

<a id="sym-1880335"></a>

## google::protobuf::ArenaOptions::AllocationPolicy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 140 · function

```
internal::AllocationPolicy google::protobuf::ArenaOptions::AllocationPolicy() const
```

AST · строки 140–147

```
141 Объявляет — internal::AllocationPolicy res;
142 Записывает в res.start_block_size значение start_block_size
143 Записывает в res.max_block_size значение max_block_size
144 Записывает в res.block_alloc значение block_alloc
145 Записывает в res.block_dealloc значение block_dealloc
146 Возвращает res
```

<a id="sym-1880336"></a>

## google::protobuf::Arena::Arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 166 · function

```
google::protobuf::Arena::Arena()
```

AST · строки 166–166

```
166 Инициализирует — : impl_()
166 Пустое тело функции.
```

<a id="sym-1880337"></a>

## google::protobuf::Arena::Arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 172 · function

```
google::protobuf::Arena::Arena(char * initial_block,size_t initial_block_size)
```

AST · строки 172–173

```
173 Инициализирует — : impl_(initial_block, initial_block_size)
173 Пустое тело функции.
```

<a id="sym-1880338"></a>

## google::protobuf::Arena::Arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 177 · function

```
google::protobuf::Arena::Arena(const ArenaOptions & options)
```

AST · строки 177–179

```
178 Инициализирует — : impl_(options.initial_block, options.initial_block_size, options.AllocationPolicy())
179 Пустое тело функции.
```

<a id="sym-1880339"></a>

## google::protobuf::Arena::~Arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 191 · prototype

```
google::protobuf::Arena::~Arena()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1880340"></a>

## google::protobuf::Arena::Create

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 196 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::Create(Arena * arena,Args &&...args)
```

AST · строки 196–222

```
197 Если (is_arena_constructable<T>::value)
198   Операция — using Type = std::remove_const_t<T>;
203   Если (is_destructor_skippable<T>::value)
204     Объявляет — constexpr auto construct_type = GetConstructType<T, Args&&...>();
209     Если (construct_type == ConstructType::kDefault)
210       Возвращает static_cast<Type*>(DefaultConstruct<Type>(arena))
211     Иначе
211       Если (construct_type == ConstructType::kCopy)
212         Возвращает static_cast<Type*>(CopyConstruct<Type>(arena, &args...))
215   Возвращает CreateArenaCompatible<Type>(arena, std::forward<Args>(args)...)
216 Иначе
217   Если (ABSL_PREDICT_FALSE(arena == nullptr))
218     Возвращает new T(std::forward<Args>(args)...)
220   Возвращает new (arena->AllocateInternal<T>()) T(std::forward<Args>(args)...)
```

<a id="sym-1880341"></a>

## google::protobuf::Arena::Destroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 229 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::Destroy(T * obj)
```

AST · строки 229–231

```
230 Если (InternalGetArena(obj) == nullptr)
230   Операция — delete obj
```

<a id="sym-1880342"></a>

## google::protobuf::Arena::AllocateAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 234 · function

```
void * google::protobuf::Arena::AllocateAligned(size_t size,size_t align=8)
```

AST · строки 234–246

```
235 Если (align <= internal::ArenaAlignDefault::align)
236   Возвращает Allocate(internal::ArenaAlignDefault::Ceil(size))
237 Иначе
243   Объявляет — auto align_as = internal::ArenaAlignAs(align);
244   Возвращает align_as.Ceil(Allocate(align_as.Padded(size)))
```

<a id="sym-1880343"></a>

## google::protobuf::Arena::CreateArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 255 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateArray(Arena * arena,size_t num_elements)
```

AST · строки 255–271

```
257 Операция — static_assert(std::is_trivial<T>::value, "CreateArray requires a trivially constructible type");
259 Операция — static_assert(std::is_trivially_destructible<T>::value, "CreateArray requires a trivially destructible type");
261 Операция — ABSL_CHECK_LE(num_elements, std::numeric_limits<size_t>::max() / sizeof(T)) << "Requested size is too large to fit into size_t."
263 Если (ABSL_PREDICT_FALSE(arena == nullptr))
264   Возвращает new T[num_elements]
265 Иначе
268   Возвращает static_cast<T*>( arena->AllocateAlignedForArray(sizeof(T) * num_elements, alignof(T)))
```

<a id="sym-1880344"></a>

## google::protobuf::Arena::SpaceAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 278 · function

```
uint64_t google::protobuf::Arena::SpaceAllocated() const
```

Возвращает результат impl_.SpaceAllocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает impl_.SpaceAllocated()
```

<a id="sym-1880345"></a>

## google::protobuf::Arena::SpaceUsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 286 · function

```
uint64_t google::protobuf::Arena::SpaceUsed() const
```

Возвращает результат impl_.SpaceUsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает impl_.SpaceUsed()
```

<a id="sym-1880346"></a>

## google::protobuf::Arena::Reset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 293 · function

```
uint64_t google::protobuf::Arena::Reset()
```

Возвращает результат impl_.Reset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает impl_.Reset()
```

<a id="sym-1880347"></a>

## google::protobuf::Arena::Own

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 298 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::Own(T * object)
```

AST · строки 298–308

```
301 Операция — using TypeToUse = std::conditional_t<std::is_convertible<T*, MessageLite*>::value, MessageLite, T>;
304 Если (object != nullptr)
305   Вызывает impl_.AddCleanup(static_cast<TypeToUse*>(object), &internal::arena_delete_object<TypeToUse>)
```

<a id="sym-1880348"></a>

## google::protobuf::Arena::OwnDestructor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 316 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::OwnDestructor(T * object)
```

AST · строки 316–320

```
317 Если (object != nullptr)
318   Вызывает impl_.AddCleanup(object, &internal::cleanup::arena_destruct_object<T>)
```

<a id="sym-1880349"></a>

## google::protobuf::Arena::OwnCustomDestructor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 326 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Arena::OwnCustomDestructor(void * object,void (* destruct)(void *))
```

Передаёт управление impl_.AddCleanup с аргументами object, destruct. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает impl_.AddCleanup(object, destruct)
```

<a id="sym-1880350"></a>

## google::protobuf::Arena::InternalHelper::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 345 · function

```
void google::protobuf::Arena::InternalHelper::InternalSwap(T * a,T * b)
```

Передаёт управление a->InternalSwap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 345–345

```
345 Вызывает a->InternalSwap(b)
```

<a id="sym-1880351"></a>

## google::protobuf::Arena::InternalHelper::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 347 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArena(T * p)
```

Возвращает результат GetArena с аргументами Rank1{}, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает GetArena(Rank1{}, p)
```

<a id="sym-1880352"></a>

## google::protobuf::Arena::InternalHelper::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 350 · function

```
EnableIfArena<decltype(p->GetArena ()) > google::protobuf::Arena::InternalHelper::GetArena(Rank1,U * p)
```

Возвращает результат p->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает p->GetArena()
```

<a id="sym-1880353"></a>

## google::protobuf::Arena::InternalHelper::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 356 · function

```
Arena * google::protobuf::Arena::InternalHelper::GetArena(Rank0,U *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 356–358

```
357 Возвращает nullptr
```

<a id="sym-1880354"></a>

## google::protobuf::Arena::InternalHelper::DestructorSkippable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 392 · prototype

```
char google::protobuf::Arena::InternalHelper::DestructorSkippable(const typename U::DestructorSkippable_ *)
```

Комментарий исходника

```
If an object type T satisfies the appropriate protocol, it is deemed
"arena compatible" and handled more efficiently because this interface
(i) passes the arena pointer to the created object so that its
sub-objects and internal allocations can use the arena too, and (ii)
elides the object's destructor call when possible; e.g. protobuf
messages, RepeatedField, etc. Otherwise, the arena will invoke the
object's destructor when the arena is destroyed.

To be "arena-compatible", a type T must satisfy the following:

- The type T must have (at least) two constructors: a constructor
callable with `args` (without `arena`), called when a T is allocated on
the heap; and a constructor callable with `Arena* arena, Args&&...
args`, called when a T is allocated on an arena. If the second
constructor is called with a null arena pointer, it must be equivalent
to invoking the first
(`args`-only) constructor.

- The type T must have a particular type trait: a nested type
|InternalArenaConstructable_|. This is usually a typedef to |void|.

- The type T *may* have the type trait |DestructorSkippable_|. If this
type trait is present in the type, then its destructor will not be
called if and only if it was passed a non-null arena pointer. If this
type trait is not present on the type, then its destructor is always
called when the containing arena is destroyed.

The protocol is implemented by all protobuf message classes as well as
protobuf container types like RepeatedPtrField and Map. It is internal to
protobuf and is not guaranteed to be stable. Non-proto types should not
rely on this protocol.
```

<a id="sym-1880355"></a>

## google::protobuf::Arena::InternalHelper::DestructorSkippable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 394 · prototype

```
double google::protobuf::Arena::InternalHelper::DestructorSkippable(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880356"></a>

## google::protobuf::Arena::InternalHelper::ArenaConstructable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 403 · prototype

```
char google::protobuf::Arena::InternalHelper::ArenaConstructable(const typename U::InternalArenaConstructable_ *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880357"></a>

## google::protobuf::Arena::InternalHelper::ArenaConstructable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 406 · prototype

```
double google::protobuf::Arena::InternalHelper::ArenaConstructable(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880358"></a>

## google::protobuf::Arena::InternalHelper::Construct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 415 · function

```
T * google::protobuf::Arena::InternalHelper::Construct(void * ptr,Args &&...args)
```

AST · строки 415–417

```
416 Возвращает new (ptr) T(static_cast<Args&&>(args)...)
```

<a id="sym-1880359"></a>

## google::protobuf::Arena::InternalHelper::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 419 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::Arena::InternalHelper::New()
```

AST · строки 419–419

```
419 Возвращает new T(nullptr)
```

<a id="sym-1880360"></a>

## google::protobuf::Arena::InternalGetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 428 · function

```
Arena * google::protobuf::Arena::InternalGetArena(T * p)
```

AST · строки 428–430

```
429 Возвращает InternalHelper<T>::GetArena(p)
```

<a id="sym-1880361"></a>

## google::protobuf::Arena::ProbeConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 458 · prototype

```
std::integral_constant<ConstructType,ConstructType::kDefault> google::protobuf::Arena::ProbeConstructType()
```

Комментарий исходника

```
Overload set to detect which kind of construction is going to happen for a
specific set of input arguments. This is used to dispatch to different
helper functions.
```

<a id="sym-1880362"></a>

## google::protobuf::Arena::ProbeConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 461 · prototype

```
std::integral_constant<ConstructType,ConstructType::kCopy> google::protobuf::Arena::ProbeConstructType(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880363"></a>

## google::protobuf::Arena::ProbeConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 464 · prototype

```
std::integral_constant<ConstructType,ConstructType::kCopy> google::protobuf::Arena::ProbeConstructType(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880364"></a>

## google::protobuf::Arena::ProbeConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 467 · prototype

```
std::integral_constant<ConstructType,ConstructType::kCopy> google::protobuf::Arena::ProbeConstructType(const T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880365"></a>

## google::protobuf::Arena::ProbeConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 470 · prototype

```
std::integral_constant<ConstructType,ConstructType::kMove> google::protobuf::Arena::ProbeConstructType(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880366"></a>

## google::protobuf::Arena::ProbeConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 473 · prototype

```
std::integral_constant<ConstructType,ConstructType::kUnknown> google::protobuf::Arena::ProbeConstructType(U &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880367"></a>

## google::protobuf::Arena::GetConstructType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 477 · function

```
auto google::protobuf::Arena::GetConstructType()
```

AST · строки 477–481

```
478 Возвращает std::is_base_of<MessageLite, T>::value ? decltype(ProbeConstructType<T>(std::declval<Args>()...))::value : ConstructType::kUnknown
```

<a id="sym-1880368"></a>

## google::protobuf::Arena::ReturnArrayMemory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 483 · function

```
void google::protobuf::Arena::ReturnArrayMemory(void * p,size_t size)
```

Передаёт управление impl_.ReturnArrayMemory с аргументами p, size. Сам вызов записан как отдельная инструкция.

AST · строки 483–485

```
484 Вызывает impl_.ReturnArrayMemory(p, size)
```

<a id="sym-1880369"></a>

## google::protobuf::Arena::CreateArenaCompatible

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 488 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateArenaCompatible(Arena * arena,Args &&...args)
```

AST · строки 488–497

```
490 Операция — static_assert(is_arena_constructable<T>::value, "Can only construct types that are ArenaConstructable");
492 Если (ABSL_PREDICT_FALSE(arena == nullptr))
493   Возвращает new T(nullptr, static_cast<Args&&>(args)...)
494 Иначе
495   Возвращает arena->DoCreateMessage<T>(static_cast<Args&&>(args)...)
```

<a id="sym-1880370"></a>

## google::protobuf::Arena::CreateArenaCompatible

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 503 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::CreateArenaCompatible(Arena * arena)
```

AST · строки 503–513

```
504 Операция — static_assert(is_arena_constructable<T>::value, "Can only construct types that are ArenaConstructable");
506 Если (ABSL_PREDICT_FALSE(arena == nullptr))
509   Возвращает InternalHelper<T>::New()
510 Иначе
511   Возвращает arena->DoCreateMessage<T>()
```

<a id="sym-1880371"></a>

## google::protobuf::Arena::AllocateInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 516 · function

```
PROTOBUF_NDEBUG_INLINE void * google::protobuf::Arena::AllocateInternal()
```

AST · строки 516–525

```
517 Если (trivial)
518   Возвращает AllocateAligned(sizeof(T), alignof(T))
519 Иначе
521   Объявляет — constexpr auto dtor = &internal::cleanup::arena_destruct_object< std::conditional_t<trivial, std::string, T>>;
523   Возвращает AllocateAlignedWithCleanup(sizeof(T), alignof(T), dtor)
```

<a id="sym-1880372"></a>

## google::protobuf::Arena::DefaultConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 539 · prototype

```
void * google::protobuf::Arena::DefaultConstruct(Arena * arena)
```

Комментарий исходника

```
DefaultConstruct/CopyConstruct:

Functions with a generic signature to support taking the address in generic
contexts, like RepeatedPtrField, etc.
These are also used as a hook for `extern template` instantiations where
codegen can offload the instantiations to the respective .pb.cc files. This
has two benefits:
- It reduces the library bloat as callers don't have to instantiate the
function.
- It allows the optimizer to see the constructors called to
further optimize the instantiation.
```

<a id="sym-1880373"></a>

## google::protobuf::Arena::CopyConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 541 · prototype

```
void * google::protobuf::Arena::CopyConstruct(Arena * arena,const void * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880374"></a>

## google::protobuf::Arena::DoCreateMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 544 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::Arena::DoCreateMessage(Args &&...args)
```

AST · строки 544–548

```
545 Возвращает InternalHelper<T>::Construct( AllocateInternal<T, is_destructor_skippable<T>::value>(), this, std::forward<Args>(args)...)
```

<a id="sym-1880375"></a>

## google::protobuf::Arena::CreateInArenaStorage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 554 · function

```
void google::protobuf::Arena::CreateInArenaStorage(T * ptr,Arena * arena,Args &&...args)
```

AST · строки 554–566

```
555 Если (is_arena_constructable<T>::value)
556   Вызывает InternalHelper<T>::Construct(ptr, arena, std::forward<Args>(args)...)
557 Иначе
558   Операция — new (ptr) T(std::forward<Args>(args)...)
561 Если (!is_destructor_skippable<T>::value)
562   Если (ABSL_PREDICT_TRUE(arena != nullptr))
563     Вызывает arena->OwnDestructor(ptr)
```

<a id="sym-1880376"></a>

## google::protobuf::Arena::GetArenaInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 572 · function

```
PROTOBUF_ALWAYS_INLINE Arena * google::protobuf::Arena::GetArenaInternal(T * value)
```

AST · строки 572–574

```
573 Возвращает InternalHelper<T>::GetArena(value)
```

<a id="sym-1880377"></a>

## google::protobuf::Arena::AllocateAlignedForArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 576 · function

```
void * google::protobuf::Arena::AllocateAlignedForArray(size_t n,size_t align)
```

AST · строки 576–588

```
577 Если (align <= internal::ArenaAlignDefault::align)
578   Возвращает AllocateForArray(internal::ArenaAlignDefault::Ceil(n))
579 Иначе
585   Объявляет — auto align_as = internal::ArenaAlignAs(align);
586   Возвращает align_as.Ceil(AllocateForArray(align_as.Padded(n)))
```

<a id="sym-1880378"></a>

## google::protobuf::Arena::Allocate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 590 · prototype

```
void * google::protobuf::Arena::Allocate(size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 236](symbols-1881.md#sym-1880342)

<a id="sym-1880379"></a>

## google::protobuf::Arena::AllocateForArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 591 · prototype

```
void * google::protobuf::Arena::AllocateForArray(size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 578](symbols-1881.md#sym-1880377)

<a id="sym-1880380"></a>

## google::protobuf::Arena::AllocateAlignedWithCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 592 · prototype

```
void * google::protobuf::Arena::AllocateAlignedWithCleanup(size_t n,size_t align,void (* destructor)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1881.md#sym-1880371)

<a id="sym-1880381"></a>

## google::protobuf::Arena::PeekCleanupListForTesting

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 601 · prototype

```
std::vector<void * > google::protobuf::Arena::PeekCleanupListForTesting()
```

Комментарий исходника

```
Test only API.
It returns the objects that are in the cleanup list for the current
SerialArena. This API is meant for tests that want to see if something was
added or not to the cleanup list. Sometimes adding something to the cleanup
list has no visible side effect so peeking into the list is the only way to
test.
```

<a id="sym-1880382"></a>

## google::protobuf::Arena::DefaultConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 626 · function

```
PROTOBUF_NOINLINE void * google::protobuf::Arena::DefaultConstruct(Arena * arena)
```

AST · строки 626–631

```
627 Операция — static_assert(is_destructor_skippable<T>::value, "");
628 Объявляет — void* mem = arena != nullptr ? arena->AllocateAligned(sizeof(T)) : ::operator new(sizeof(T));
630 Возвращает new (mem) T(arena)
```

<a id="sym-1880383"></a>

## google::protobuf::Arena::CopyConstruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 634 · function

```
PROTOBUF_NOINLINE void * google::protobuf::Arena::CopyConstruct(Arena * arena,const void * from)
```

AST · строки 634–645

```
638 Если (sizeof(T) > ABSL_CACHELINE_SIZE / 2)
639   Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(from, 64)
641 Операция — static_assert(is_destructor_skippable<T>::value, "");
642 Объявляет — void* mem = arena != nullptr ? arena->AllocateAligned(sizeof(T)) : ::operator new(sizeof(T));
644 Возвращает new (mem) T(arena, *static_cast<const T*>(from))
```

<a id="sym-1880384"></a>

## google::protobuf::Arena::AllocateInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena.h, строка 648 · function

```
void * google::protobuf::Arena::AllocateInternal()
```

Возвращает результат impl_.AllocateFromStringBlock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 648–650

```
649 Возвращает impl_.AllocateFromStringBlock()
```

<a id="sym-1880385"></a>

## google::protobuf::internal::ArenaAlignDefault::IsAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 72 · function

```
bool google::protobuf::internal::ArenaAlignDefault::IsAligned(size_t n)
```

AST · строки 72–72

```
72 Возвращает (n & (align - 1)) == 0U
```

<a id="sym-1880386"></a>

## google::protobuf::internal::ArenaAlignDefault::IsAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 75 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::ArenaAlignDefault::IsAligned(T * ptr)
```

AST · строки 75–77

```
76 Возвращает (reinterpret_cast<uintptr_t>(ptr) & (align - 1)) == 0U
```

<a id="sym-1880387"></a>

## google::protobuf::internal::ArenaAlignDefault::Ceil

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 79 · function

```
PROTOBUF_ALWAYS_INLINE size_t google::protobuf::internal::ArenaAlignDefault::Ceil(size_t n)
```

AST · строки 79–81

```
80 Возвращает (n + align - 1) & ~(align - 1)
```

<a id="sym-1880388"></a>

## google::protobuf::internal::ArenaAlignDefault::Floor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 82 · function

```
PROTOBUF_ALWAYS_INLINE size_t google::protobuf::internal::ArenaAlignDefault::Floor(size_t n)
```

AST · строки 82–84

```
83 Возвращает (n & ~(align - 1))
```

<a id="sym-1880389"></a>

## google::protobuf::internal::ArenaAlignDefault::Padded

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 86 · function

```
PROTOBUF_ALWAYS_INLINE size_t google::protobuf::internal::ArenaAlignDefault::Padded(size_t n)
```

AST · строки 86–89

```
87 Вызывает ABSL_ASSERT(IsAligned(n))
88 Возвращает n
```

<a id="sym-1880390"></a>

## google::protobuf::internal::ArenaAlignDefault::Ceil

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 92 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::internal::ArenaAlignDefault::Ceil(T * ptr)
```

AST · строки 92–95

```
93 Объявляет — uintptr_t intptr = reinterpret_cast<uintptr_t>(ptr);
94 Возвращает reinterpret_cast<T*>((intptr + align - 1) & ~(align - 1))
```

<a id="sym-1880391"></a>

## google::protobuf::internal::ArenaAlignDefault::CeilDefaultAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 98 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::internal::ArenaAlignDefault::CeilDefaultAligned(T * ptr)
```

AST · строки 98–101

```
99 Вызывает ABSL_ASSERT(IsAligned(ptr))
100 Возвращает ptr
```

<a id="sym-1880392"></a>

## google::protobuf::internal::ArenaAlignDefault::CheckAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 105 · function

```
PROTOBUF_ALWAYS_INLINE T * google::protobuf::internal::ArenaAlignDefault::CheckAligned(T * ptr)
```

AST · строки 105–108

```
106 Вызывает ABSL_ASSERT(IsAligned(ptr))
107 Возвращает ptr
```

<a id="sym-1880393"></a>

## google::protobuf::internal::ArenaAlign::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 112 · function

```
bool google::protobuf::internal::ArenaAlign::IsDefault()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-1880394"></a>

## google::protobuf::internal::ArenaAlign::IsAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 116 · function

```
bool google::protobuf::internal::ArenaAlign::IsAligned(size_t n) const
```

AST · строки 116–116

```
116 Возвращает (n & (align - 1)) == 0U
```

<a id="sym-1880395"></a>

## google::protobuf::internal::ArenaAlign::IsAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 119 · function

```
bool google::protobuf::internal::ArenaAlign::IsAligned(T * ptr) const
```

AST · строки 119–121

```
120 Возвращает (reinterpret_cast<uintptr_t>(ptr) & (align - 1)) == 0U
```

<a id="sym-1880396"></a>

## google::protobuf::internal::ArenaAlign::Ceil

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 123 · function

```
size_t google::protobuf::internal::ArenaAlign::Ceil(size_t n) const
```

AST · строки 123–125

```
124 Возвращает (n + align - 1) & ~(align - 1)
```

<a id="sym-1880397"></a>

## google::protobuf::internal::ArenaAlign::Floor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 126 · function

```
size_t google::protobuf::internal::ArenaAlign::Floor(size_t n) const
```

AST · строки 126–126

```
126 Возвращает (n & ~(align - 1))
```

<a id="sym-1880398"></a>

## google::protobuf::internal::ArenaAlign::Padded

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 128 · function

```
size_t google::protobuf::internal::ArenaAlign::Padded(size_t n) const
```

AST · строки 128–134

```
132 Вызывает ABSL_ASSERT(ArenaAlignDefault::IsAligned(align))
133 Возвращает n + align - ArenaAlignDefault::align
```

<a id="sym-1880399"></a>

## google::protobuf::internal::ArenaAlign::Ceil

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 137 · function

```
T * google::protobuf::internal::ArenaAlign::Ceil(T * ptr) const
```

AST · строки 137–140

```
138 Объявляет — uintptr_t intptr = reinterpret_cast<uintptr_t>(ptr);
139 Возвращает reinterpret_cast<T*>((intptr + align - 1) & ~(align - 1))
```

<a id="sym-1880400"></a>

## google::protobuf::internal::ArenaAlign::CeilDefaultAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 143 · function

```
T * google::protobuf::internal::ArenaAlign::CeilDefaultAligned(T * ptr) const
```

AST · строки 143–146

```
144 Вызывает ABSL_ASSERT(ArenaAlignDefault::IsAligned(ptr))
145 Возвращает Ceil(ptr)
```

<a id="sym-1880401"></a>

## google::protobuf::internal::ArenaAlign::CheckAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 150 · function

```
T * google::protobuf::internal::ArenaAlign::CheckAligned(T * ptr) const
```

AST · строки 150–153

```
151 Вызывает ABSL_ASSERT(IsAligned(ptr))
152 Возвращает ptr
```

<a id="sym-1880402"></a>

## google::protobuf::internal::ArenaAlignAs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 156 · function

```
ArenaAlign google::protobuf::internal::ArenaAlignAs(size_t align)
```

AST · строки 156–161

```
158 Вызывает ABSL_DCHECK_NE(align, 0U)
159 Операция — ABSL_DCHECK(absl::has_single_bit(align)) << "Invalid alignment " << align
160 Возвращает ArenaAlign{align}
```

<a id="sym-1880403"></a>

## google::protobuf::internal::AlignFactory::Create

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 167 · function

```
ArenaAlign google::protobuf::internal::AlignFactory::Create()
```

AST · строки 167–167

```
167 Возвращает ArenaAlign{align}
```

<a id="sym-1880404"></a>

## google::protobuf::internal::AlignFactory::Create

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 174 · function

```
ArenaAlignDefault google::protobuf::internal::AlignFactory::Create()
```

AST · строки 174–174

```
174 Возвращает ArenaAlignDefault{}
```

<a id="sym-1880405"></a>

## google::protobuf::internal::ArenaAlignAs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 183 · function

```
auto google::protobuf::internal::ArenaAlignAs()
```

AST · строки 183–185

```
184 Возвращает AlignFactory<align <= ArenaAlignDefault::align, align>::Create()
```

<a id="sym-1880406"></a>

## google::protobuf::internal::ArenaAlignOf

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_align.h, строка 189 · function

```
auto google::protobuf::internal::ArenaAlignOf()
```

AST · строки 189–191

```
190 Возвращает ArenaAlignAs<alignof(T)>()
```

<a id="sym-1880407"></a>

## google::protobuf::internal::AllocationPolicy::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 33 · function

```
bool google::protobuf::internal::AllocationPolicy::IsDefault() const
```

AST · строки 33–37

```
34 Возвращает start_block_size == kDefaultStartBlockSize && max_block_size == kDefaultMaxBlockSize && block_alloc == nullptr && block_dealloc == nullptr
```

<a id="sym-1880408"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 43 · function

```
google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr()
```

AST · строки 43–43

```
43 Инициализирует — : policy_(0)
43 Пустое тело функции.
```

<a id="sym-1880409"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 45 · function

```
google::protobuf::internal::TaggedAllocationPolicyPtr::TaggedAllocationPolicyPtr(AllocationPolicy * policy)
```

AST · строки 45–46

```
46 Инициализирует — : policy_(reinterpret_cast<uintptr_t>(policy))
46 Пустое тело функции.
```

<a id="sym-1880410"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_policy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 48 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_policy(AllocationPolicy * policy)
```

AST · строки 48–51

```
49 Объявляет — auto bits = policy_ & kTagsMask;
50 Записывает в policy_ значение reinterpret_cast<uintptr_t>(policy) | bits
```

<a id="sym-1880411"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 53 · function

```
AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::get()
```

AST · строки 53–55

```
54 Возвращает reinterpret_cast<AllocationPolicy*>(policy_ & kPtrMask)
```

<a id="sym-1880412"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 56 · function

```
const AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::get() const
```

AST · строки 56–58

```
57 Возвращает reinterpret_cast<const AllocationPolicy*>(policy_ & kPtrMask)
```

<a id="sym-1880413"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 60 · function

```
AllocationPolicy & google::protobuf::internal::TaggedAllocationPolicyPtr::operator *()
```

Границы Ctags · строки 60–60

```
60 Возвращает *get()
```

<a id="sym-1880414"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 61 · function

```
const AllocationPolicy & google::protobuf::internal::TaggedAllocationPolicyPtr::operator *() const
```

Границы Ctags · строки 61–61

```
61 Возвращает *get()
```

<a id="sym-1880415"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 63 · function

```
AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает get()
```

<a id="sym-1880416"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 64 · function

```
const AllocationPolicy * google::protobuf::internal::TaggedAllocationPolicyPtr::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает get()
```

<a id="sym-1880417"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::is_user_owned_initial_block

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 66 · function

```
bool google::protobuf::internal::TaggedAllocationPolicyPtr::is_user_owned_initial_block() const
```

AST · строки 66–68

```
67 Возвращает static_cast<bool>(get_mask<kUserOwnedInitialBlock>())
```

<a id="sym-1880418"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_is_user_owned_initial_block

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 69 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_is_user_owned_initial_block(bool v)
```

AST · строки 69–71

```
70 Вызывает set_mask<kUserOwnedInitialBlock>(v)
```

<a id="sym-1880419"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get_raw

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 73 · function

```
uintptr_t google::protobuf::internal::TaggedAllocationPolicyPtr::get_raw() const
```

AST · строки 73–73

```
73 Возвращает policy_
```

<a id="sym-1880420"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::get_mask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 84 · function

```
uintptr_t google::protobuf::internal::TaggedAllocationPolicyPtr::get_mask() const
```

AST · строки 84–86

```
85 Возвращает policy_ & kMask
```

<a id="sym-1880421"></a>

## google::protobuf::internal::TaggedAllocationPolicyPtr::set_mask

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_allocation_policy.h, строка 88 · function

```
void google::protobuf::internal::TaggedAllocationPolicyPtr::set_mask(bool v)
```

AST · строки 88–94

```
89 Если (v)
90   Обновляет policy_ операцией |= с kMask
91 Иначе
92   Обновляет policy_ операцией &= с ~kMask
```

<a id="sym-1880422"></a>

## google::protobuf::internal::cleanup::arena_destruct_object

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 32 · function

```
void google::protobuf::internal::cleanup::arena_destruct_object(void * object)
```

AST · строки 32–34

```
33 Вызывает reinterpret_cast<T*>(object)->~T()
```

<a id="sym-1880423"></a>

## google::protobuf::internal::cleanup::CleanupNode::Prefetch

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 44 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void google::protobuf::internal::cleanup::CleanupNode::Prefetch()
```

Передаёт управление absl::PrefetchToLocalCacheNta с аргументами elem. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает absl::PrefetchToLocalCacheNta(elem)
```

<a id="sym-1880424"></a>

## google::protobuf::internal::cleanup::CleanupNode::Destroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 51 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void google::protobuf::internal::cleanup::CleanupNode::Destroy()
```

Передаёт управление destructor с аргументами elem. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает destructor(elem)
```

<a id="sym-1880425"></a>

## google::protobuf::internal::cleanup::ChunkList::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 62 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::cleanup::ChunkList::Add(void * elem,void (* destructor)(void *),SerialArena & arena)
```

AST · строки 62–69

```
64 Если (ABSL_PREDICT_TRUE(next_ < limit_))
65   Вызывает AddFromExisting(elem, destructor)
66   Завершает вызов без значения
68 Вызывает AddFallback(elem, destructor, arena)
```

<a id="sym-1880426"></a>

## google::protobuf::internal::cleanup::ChunkList::Cleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 73 · prototype

```
void google::protobuf::internal::cleanup::ChunkList::Cleanup(const SerialArena & arena)
```

Комментарий исходника

```
Runs all inserted cleanups and frees allocated chunks. Must be called
before destruction.
```

<a id="sym-1880427"></a>

## google::protobuf::internal::cleanup::ChunkList::AddFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 79 · prototype

```
void google::protobuf::internal::cleanup::ChunkList::AddFallback(void * elem,void (* destructor)(void *),SerialArena & arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 68](symbols-1881.md#sym-1880425)

<a id="sym-1880428"></a>

## google::protobuf::internal::cleanup::ChunkList::AddFromExisting

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 80 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void google::protobuf::internal::cleanup::ChunkList::AddFromExisting(void * elem,void (* destructor)(void *))
```

AST · строки 80–83

```
82 Записывает в *next_++ значение CleanupNode{elem, destructor}
```

<a id="sym-1880429"></a>

## google::protobuf::internal::cleanup::ChunkList::PeekForTesting

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arena_cleanup.h, строка 86 · prototype

```
std::vector<void * > google::protobuf::internal::cleanup::ChunkList::PeekForTesting()
```

Комментарий исходника

```
Returns the pointers to the to-be-cleaned objects.
```

<a id="sym-1880430"></a>

## google::protobuf::internal::LazyString::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 58 · function

```
const std::string & google::protobuf::internal::LazyString::get() const
```

Границы Ctags · строки 58–63

```
60 Объявляет — auto* res = inited_.load(std::memory_order_acquire);
61 Если (ABSL_PREDICT_FALSE(res == nullptr))
61   Возвращает Init()
62 Возвращает *res
```

<a id="sym-1880431"></a>

## google::protobuf::internal::LazyString::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 68 · prototype

```
const std::string & google::protobuf::internal::LazyString::Init() const
```

Комментарий исходника

```
Initialize the string in `string_buf_`, update `inited_` and return it.
We return it here to avoid having to read it again in the inlined code.
```

<a id="sym-1880432"></a>

## google::protobuf::internal::TaggedStringPtr::TaggedStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 105 · prototype

```
google::protobuf::internal::TaggedStringPtr::TaggedStringPtr()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1880433"></a>

## google::protobuf::internal::TaggedStringPtr::TaggedStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 106 · function

```
google::protobuf::internal::TaggedStringPtr::TaggedStringPtr(const GlobalEmptyString * ptr)
```

AST · строки 106–107

```
107 Инициализирует — : ptr_(const_cast<void*>(static_cast<const void*>(ptr)))
107 Пустое тело функции.
```

<a id="sym-1880434"></a>

## google::protobuf::internal::TaggedStringPtr::SetDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 111 · function

```
const std::string * google::protobuf::internal::TaggedStringPtr::SetDefault(const std::string * p)
```

AST · строки 111–113

```
112 Возвращает TagAs(kDefault, const_cast<std::string*>(p))
```

<a id="sym-1880435"></a>

## google::protobuf::internal::TaggedStringPtr::SetAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 118 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::SetAllocated(std::string * p)
```

Возвращает результат TagAs с аргументами kAllocated, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает TagAs(kAllocated, p)
```

<a id="sym-1880436"></a>

## google::protobuf::internal::TaggedStringPtr::SetFixedSizeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 125 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::SetFixedSizeArena(std::string * p)
```

Возвращает результат TagAs с аргументами kFixedSizeArena, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает TagAs(kFixedSizeArena, p)
```

<a id="sym-1880437"></a>

## google::protobuf::internal::TaggedStringPtr::SetMutableArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 132 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::SetMutableArena(std::string * p)
```

Возвращает результат TagAs с аргументами kMutableArena, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–134

```
133 Возвращает TagAs(kMutableArena, p)
```

<a id="sym-1880438"></a>

## google::protobuf::internal::TaggedStringPtr::IsMutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 137 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsMutable() const
```

AST · строки 137–137

```
137 Возвращает as_int() & kMutableBit
```

<a id="sym-1880439"></a>

## google::protobuf::internal::TaggedStringPtr::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 140 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsDefault() const
```

AST · строки 140–140

```
140 Возвращает (as_int() & kMask) == kDefault
```

<a id="sym-1880440"></a>

## google::protobuf::internal::TaggedStringPtr::GetIfAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 144 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::GetIfAllocated() const
```

AST · строки 144–151

```
145 Объявляет — auto allocated = as_int() ^ kAllocated;
146 Если (allocated & kMask)
146   Возвращает nullptr
148 Объявляет — auto ptr = reinterpret_cast<std::string*>(allocated);
149 Вызывает PROTOBUF_ASSUME(ptr != nullptr)
150 Возвращает ptr
```

<a id="sym-1880441"></a>

## google::protobuf::internal::TaggedStringPtr::IsArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 155 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsArena() const
```

AST · строки 155–155

```
155 Возвращает as_int() & kArenaBit
```

<a id="sym-1880442"></a>

## google::protobuf::internal::TaggedStringPtr::IsFixedSizeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 158 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsFixedSizeArena() const
```

AST · строки 158–160

```
159 Возвращает (as_int() & kMask) == kFixedSizeArena
```

<a id="sym-1880443"></a>

## google::protobuf::internal::TaggedStringPtr::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 163 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::Get() const
```

AST · строки 163–165

```
164 Возвращает reinterpret_cast<std::string*>(as_int() & ~kMask)
```

<a id="sym-1880444"></a>

## google::protobuf::internal::TaggedStringPtr::IsNull

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 170 · function

```
bool google::protobuf::internal::TaggedStringPtr::IsNull() const
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда nullptr.

AST · строки 170–170

```
170 Возвращает ptr_ == nullptr
```

<a id="sym-1880445"></a>

## google::protobuf::internal::TaggedStringPtr::Copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 174 · prototype

```
TaggedStringPtr google::protobuf::internal::TaggedStringPtr::Copy(Arena * arena) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880490)

Комментарий исходника

```
Returns a copy of this instance. In debug builds, the returned value may be
a forced copy regardless if the current instance is a compile time default.
```

<a id="sym-1880446"></a>

## google::protobuf::internal::TaggedStringPtr::Copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 179 · prototype

```
TaggedStringPtr google::protobuf::internal::TaggedStringPtr::Copy(Arena * arena,const LazyString & default_value) const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880491)

Комментарий исходника

```
Identical to the above `Copy` function except that in debug builds,
`default_value` can be used to substitute an empty default with a
hardened copy of the default value.
```

<a id="sym-1880447"></a>

## google::protobuf::internal::TaggedStringPtr::assert_aligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 182 · function

```
void google::protobuf::internal::TaggedStringPtr::assert_aligned(const void * p)
```

AST · строки 182–187

```
183 Операция — static_assert(kMask <= alignof(void*), "Pointer underaligned for bit mask");
184 Операция — static_assert(kMask <= alignof(std::string), "std::string underaligned for bit mask");
186 Вызывает ABSL_DCHECK_EQ(reinterpret_cast<uintptr_t>(p) & kMask, 0UL)
```

<a id="sym-1880448"></a>

## google::protobuf::internal::TaggedStringPtr::ForceCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 190 · prototype

```
TaggedStringPtr google::protobuf::internal::TaggedStringPtr::ForceCopy(Arena * arena) const
```

Комментарий исходника

```
Creates a heap or arena allocated copy of this instance.
```

<a id="sym-1880449"></a>

## google::protobuf::internal::TaggedStringPtr::TagAs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 192 · function

```
std::string * google::protobuf::internal::TaggedStringPtr::TagAs(Type type,std::string * p)
```

AST · строки 192–197

```
193 Вызывает ABSL_DCHECK(p != nullptr)
194 Вызывает assert_aligned(p)
195 Записывает в ptr_ значение reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(p) | type)
196 Возвращает p
```

<a id="sym-1880450"></a>

## google::protobuf::internal::TaggedStringPtr::as_int

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 199 · function

```
uintptr_t google::protobuf::internal::TaggedStringPtr::as_int() const
```

AST · строки 199–199

```
199 Возвращает reinterpret_cast<uintptr_t>(ptr_)
```

<a id="sym-1880451"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 227 · prototype

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1880452"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 230 · function

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr(const GlobalEmptyString * default_value,ConstantInitialized)
```

AST · строки 230–232

```
232 Инициализирует — : tagged_ptr_(default_value)
232 Пустое тело функции.
```

<a id="sym-1880453"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 237 · function

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr(Arena * arena)
```

AST · строки 237–242

```
238 Инициализирует — : tagged_ptr_(&fixed_address_empty_string)
239 Если (DebugHardenForceCopyDefaultString())
240   Вызывает Set(absl::string_view(""), arena)
```

<a id="sym-1880454"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 248 · function

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr(Arena * arena,const LazyString & default_value)
```

AST · строки 248–253

```
249 Инициализирует — : tagged_ptr_(&fixed_address_empty_string)
250 Если (DebugHardenForceCopyDefaultString())
251   Вызывает Set(absl::string_view(default_value.get()), arena)
```

<a id="sym-1880455"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 261 · function

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr(Arena * arena,const ArenaStringPtr & rhs)
```

AST · строки 261–262

```
262 Инициализирует — : tagged_ptr_(rhs.tagged_ptr_.Copy(arena))
262 Пустое тело функции.
```

<a id="sym-1880456"></a>

## google::protobuf::internal::ArenaStringPtr::ArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 270 · function

```
google::protobuf::internal::ArenaStringPtr::ArenaStringPtr(Arena * arena,const ArenaStringPtr & rhs,const LazyString & default_value)
```

AST · строки 270–272

```
272 Инициализирует — : tagged_ptr_(rhs.tagged_ptr_.Copy(arena, default_value))
272 Пустое тело функции.
```

<a id="sym-1880457"></a>

## google::protobuf::internal::ArenaStringPtr::InitDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 279 · prototype

```
void google::protobuf::internal::ArenaStringPtr::InitDefault()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880492)

Комментарий исходника

```
Called from generated code / reflection runtime only. Resets value to point
to a default string pointer, with the semantics that this ArenaStringPtr
does not own the pointed-to memory. Disregards initial value of ptr_ (so
this is the *ONLY* safe method to call after construction or when
reinitializing after becoming the active field in a oneof union).
```

<a id="sym-1880458"></a>

## google::protobuf::internal::ArenaStringPtr::InitExternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 284 · prototype

```
void google::protobuf::internal::ArenaStringPtr::InitExternal(const std::string * str)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880493)

Комментарий исходника

```
Similar to `InitDefault` except that it allows the default value to be
initialized to an externally owned string. This method is called from
parsing code. `str` must not be null and outlive this instance.
```

<a id="sym-1880459"></a>

## google::protobuf::internal::ArenaStringPtr::InitAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 292 · prototype

```
void google::protobuf::internal::ArenaStringPtr::InitAllocated(std::string * str,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880494)

Комментарий исходника

```
Called from generated code / reflection runtime only. Resets the value of
this instances to the heap allocated value in `str`. `str` must not be
null. Invokes `arena->Own(str)` to transfer ownership into the arena if
`arena` is not null, else, `str` will be owned by ArenaStringPtr. This
function should only be used to initialize a ArenaStringPtr or on an
instance known to not carry any heap allocated value.
```

<a id="sym-1880460"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 294 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(absl::string_view value,Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 240](symbols-1881.md#sym-1880453) · [строка 251](symbols-1881.md#sym-1880454) · [строка 473](symbols-1881.md#sym-1880497) · [строка 482](symbols-1881.md#sym-1880499)

<a id="sym-1880461"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 295 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(std::string && value,Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 240](symbols-1881.md#sym-1880453) · [строка 251](symbols-1881.md#sym-1880454) · [строка 473](symbols-1881.md#sym-1880497) · [строка 482](symbols-1881.md#sym-1880499)

<a id="sym-1880462"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 297 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(const std::string & value,Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 240](symbols-1881.md#sym-1880453) · [строка 251](symbols-1881.md#sym-1880454) · [строка 473](symbols-1881.md#sym-1880497) · [строка 482](symbols-1881.md#sym-1880499)

<a id="sym-1880463"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 298 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880495)

<a id="sym-1880464"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 299 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,size_t n,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880496)

<a id="sym-1880465"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 301 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(absl::string_view value,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880497)

<a id="sym-1880466"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 302 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(std::string && value,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880500)

<a id="sym-1880467"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 304 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const std::string & value,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880499)

<a id="sym-1880468"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 305 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const char * s,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880501)

<a id="sym-1880469"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 306 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const void * p,size_t n,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880502)

<a id="sym-1880470"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 309 · function

```
void google::protobuf::internal::ArenaStringPtr::Set(std::reference_wrapper<RefWrappedType> const_string_ref,::google::protobuf::Arena * arena)
```

AST · строки 309–312

```
311 Вызывает Set(const_string_ref.get(), arena)
```

<a id="sym-1880471"></a>

## google::protobuf::internal::ArenaStringPtr::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 318 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::Mutable(Arena * arena)
```

Комментарий исходника

```
Returns a mutable std::string reference.
The version accepting a `LazyString` value is used in the generated code to
initialize mutable copies for fields with a non-empty default where the
default value is lazily initialized.
```

<a id="sym-1880472"></a>

## google::protobuf::internal::ArenaStringPtr::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 319 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::Mutable(const LazyString & default_value,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880473"></a>

## google::protobuf::internal::ArenaStringPtr::MutableNoCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 328 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::MutableNoCopy(Arena * arena)
```

Комментарий исходника

```
Gets a mutable pointer with unspecified contents.
This function is identical to Mutable(), except it is optimized for the
case where the caller is not interested in the current contents. For
example, if the current field is not mutable, it will re-initialize the
value with an empty string rather than a (non-empty) default value.
Likewise, if the current value is a fixed size arena string with contents,
it will be initialized into an empty mutable arena string.
```

<a id="sym-1880474"></a>

## google::protobuf::internal::ArenaStringPtr::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 331 · function

```
PROTOBUF_NDEBUG_INLINE const std::string & google::protobuf::internal::ArenaStringPtr::Get() const
```

Границы Ctags · строки 331–334

```
333 Возвращает *tagged_ptr_.Get()
```

<a id="sym-1880475"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeGetPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 338 · function

```
PROTOBUF_NDEBUG_INLINE const std::string * google::protobuf::internal::ArenaStringPtr::UnsafeGetPointer() const
```

Возвращает результат tagged_ptr_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 338–341

```
340 Возвращает tagged_ptr_.Get()
```

<a id="sym-1880476"></a>

## google::protobuf::internal::ArenaStringPtr::Release

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 347 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::Release()
```

Комментарий исходника

```
Release returns a std::string* instance that is heap-allocated and is not
Own()'d by any arena. If the field is not set, this returns nullptr. The
caller retains ownership. Clears this field back to the default state.
Used to implement release_<field>() methods on generated classes.
```

<a id="sym-1880477"></a>

## google::protobuf::internal::ArenaStringPtr::SetAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 352 · prototype

```
void google::protobuf::internal::ArenaStringPtr::SetAllocated(std::string * value,Arena * arena)
```

Комментарий исходника

```
Takes a std::string that is heap-allocated, and takes ownership. The
std::string's destructor is registered with the arena. Used to implement
set_allocated_<field> in generated classes.
```

<a id="sym-1880478"></a>

## google::protobuf::internal::ArenaStringPtr::Destroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 355 · prototype

```
void google::protobuf::internal::ArenaStringPtr::Destroy()
```

Комментарий исходника

```
Frees storage (if not on an arena).
```

<a id="sym-1880479"></a>

## google::protobuf::internal::ArenaStringPtr::ClearToEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 361 · prototype

```
void google::protobuf::internal::ArenaStringPtr::ClearToEmpty()
```

Комментарий исходника

```
Clears content, but keeps allocated std::string, to avoid the overhead of
heap operations. After this returns, the content (as seen by the user) will
always be the empty std::string. Assumes that |default_value| is an empty
std::string.
```

<a id="sym-1880480"></a>

## google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 365 · prototype

```
void google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880504)

Комментарий исходника

```
Clears content, assuming that the current value is not the empty
string default.
```

<a id="sym-1880481"></a>

## google::protobuf::internal::ArenaStringPtr::ClearToDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 370 · prototype

```
void google::protobuf::internal::ArenaStringPtr::ClearToDefault(const LazyString & default_value,::google::protobuf::Arena * arena)
```

Комментарий исходника

```
Clears content, but keeps allocated std::string if arena != nullptr, to
avoid the overhead of heap operations. After this returns, the content
(as seen by the user) will always be equal to |default_value|.
```

<a id="sym-1880482"></a>

## google::protobuf::internal::ArenaStringPtr::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 375 · prototype

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::ArenaStringPtr::InternalSwap(ArenaStringPtr * rhs,ArenaStringPtr * lhs,Arena * arena)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880503)

Комментарий исходника

```
Swaps internal pointers. Arena-safety semantics: this is guarded by the
logic in Swap()/UnsafeArenaSwap() at the message level, so this method is
'unsafe' if called directly.
```

<a id="sym-1880483"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeSetTaggedPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 381 · function

```
void google::protobuf::internal::ArenaStringPtr::UnsafeSetTaggedPointer(TaggedStringPtr value)
```

Выполняет присваивание tagged_ptr_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в tagged_ptr_ значение value
```

<a id="sym-1880484"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 385 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880505)

Комментарий исходника

```
Generated code only! An optimization, in certain cases the generated
code is certain we can obtain a std::string with no default checks and
tag tests.
```

<a id="sym-1880485"></a>

## google::protobuf::internal::ArenaStringPtr::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 388 · function

```
bool google::protobuf::internal::ArenaStringPtr::IsDefault() const
```

Возвращает результат tagged_ptr_.IsDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает tagged_ptr_.IsDefault()
```

<a id="sym-1880486"></a>

## google::protobuf::internal::ArenaStringPtr::NewString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 392 · function

```
std::string * google::protobuf::internal::ArenaStringPtr::NewString(Arena * arena,Args &&...args)
```

AST · строки 392–400

```
393 Если (arena == nullptr)
394   Объявляет — auto* s = new std::string(std::forward<Args>(args)...);
395   Возвращает tagged_ptr_.SetAllocated(s)
396 Иначе
397   Объявляет — auto* s = Arena::Create<std::string>(arena, std::forward<Args>(args)...);
398   Возвращает tagged_ptr_.SetMutableArena(s)
```

<a id="sym-1880487"></a>

## google::protobuf::internal::ArenaStringPtr::IsFixedSizeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 404 · function

```
bool google::protobuf::internal::ArenaStringPtr::IsFixedSizeArena() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 404–404

```
404 Возвращает false
```

<a id="sym-1880488"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeShallowSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 408 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::ArenaStringPtr::UnsafeShallowSwap(ArenaStringPtr * rhs,ArenaStringPtr * lhs)
```

Передаёт управление std::swap с аргументами lhs->tagged_ptr_, rhs->tagged_ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает std::swap(lhs->tagged_ptr_, rhs->tagged_ptr_)
```

<a id="sym-1880489"></a>

## google::protobuf::internal::ArenaStringPtr::MutableSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 421 · prototype

```
std::string * google::protobuf::internal::ArenaStringPtr::MutableSlow(::google::protobuf::Arena * arena,const Lazy &...lazy_default)
```

Комментарий исходника

```
MutableSlow requires that !IsString() || IsDefault
Variadic to support 0 args for empty default and 1 arg for LazyString.
```

<a id="sym-1880490"></a>

## google::protobuf::internal::TaggedStringPtr::Copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 426 · function

```
TaggedStringPtr google::protobuf::internal::TaggedStringPtr::Copy(Arena * arena) const
```

AST · строки 426–432

```
427 Если (DebugHardenForceCopyDefaultString())
429   Возвращает IsNull() ? *this : ForceCopy(arena)
431 Возвращает IsDefault() ? *this : ForceCopy(arena)
```

<a id="sym-1880491"></a>

## google::protobuf::internal::TaggedStringPtr::Copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 434 · function

```
TaggedStringPtr google::protobuf::internal::TaggedStringPtr::Copy(Arena * arena,const LazyString & default_value) const
```

AST · строки 434–445

```
436 Если (DebugHardenForceCopyDefaultString())
438   Объявляет — TaggedStringPtr hardened(*this);
439   Если (IsDefault())
440     Вызывает hardened.SetDefault(&default_value.get())
442   Возвращает hardened.ForceCopy(arena)
444 Возвращает IsDefault() ? *this : ForceCopy(arena)
```

<a id="sym-1880492"></a>

## google::protobuf::internal::ArenaStringPtr::InitDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 447 · function

```
void google::protobuf::internal::ArenaStringPtr::InitDefault()
```

AST · строки 447–449

```
448 Записывает в tagged_ptr_ значение TaggedStringPtr(&fixed_address_empty_string)
```

<a id="sym-1880493"></a>

## google::protobuf::internal::ArenaStringPtr::InitExternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 451 · function

```
void google::protobuf::internal::ArenaStringPtr::InitExternal(const std::string * str)
```

Передаёт управление tagged_ptr_.SetDefault с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 451–453

```
452 Вызывает tagged_ptr_.SetDefault(str)
```

<a id="sym-1880494"></a>

## google::protobuf::internal::ArenaStringPtr::InitAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 455 · function

```
void google::protobuf::internal::ArenaStringPtr::InitAllocated(std::string * str,Arena * arena)
```

AST · строки 455–462

```
456 Если (arena != nullptr)
457   Вызывает tagged_ptr_.SetMutableArena(str)
458   Вызывает arena->Own(str)
459 Иначе
460   Вызывает tagged_ptr_.SetAllocated(str)
```

<a id="sym-1880495"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 464 · function

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,Arena * arena)
```

Передаёт управление Set с аргументами absl::string_view{s}, arena. Сам вызов записан как отдельная инструкция.

AST · строки 464–466

```
465 Вызывает Set(absl::string_view{s}, arena)
```

<a id="sym-1880496"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 468 · function

```
void google::protobuf::internal::ArenaStringPtr::Set(const char * s,size_t n,Arena * arena)
```

Передаёт управление Set с аргументами absl::string_view{s, n}, arena. Сам вызов записан как отдельная инструкция.

AST · строки 468–470

```
469 Вызывает Set(absl::string_view{s, n}, arena)
```

<a id="sym-1880497"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 472 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(absl::string_view value,Arena * arena)
```

Передаёт управление Set с аргументами value, arena. Сам вызов записан как отдельная инструкция.

AST · строки 472–474

```
473 Вызывает Set(value, arena)
```

<a id="sym-1880498"></a>

## google::protobuf::internal::ArenaStringPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 477 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::ArenaStringPtr::Set(const std::string & value,Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 240](symbols-1881.md#sym-1880453) · [строка 251](symbols-1881.md#sym-1880454) · [строка 473](symbols-1881.md#sym-1880497) · [строка 482](symbols-1881.md#sym-1880499)

<a id="sym-1880499"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 481 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const std::string & value,Arena * arena)
```

Передаёт управление Set с аргументами value, arena. Сам вызов записан как отдельная инструкция.

AST · строки 481–483

```
482 Вызывает Set(value, arena)
```

<a id="sym-1880500"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 485 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(std::string && value,Arena * arena)
```

AST · строки 485–487

```
486 Вызывает Set(std::move(value), arena)
```

<a id="sym-1880501"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 489 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const char * s,Arena * arena)
```

Передаёт управление Set с аргументами s, arena. Сам вызов записан как отдельная инструкция.

AST · строки 489–491

```
490 Вызывает Set(s, arena)
```

<a id="sym-1880502"></a>

## google::protobuf::internal::ArenaStringPtr::SetBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 493 · function

```
void google::protobuf::internal::ArenaStringPtr::SetBytes(const void * p,size_t n,Arena * arena)
```

AST · строки 493–495

```
494 Вызывает Set(absl::string_view{static_cast<const char*>(p), n}, arena)
```

<a id="sym-1880503"></a>

## google::protobuf::internal::ArenaStringPtr::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 497 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::ArenaStringPtr::InternalSwap(ArenaStringPtr * rhs,ArenaStringPtr * lhs,Arena * arena)
```

AST · строки 497–519

```
501 Операция — (void)arena
502 Вызывает std::swap(lhs->tagged_ptr_, rhs->tagged_ptr_)
503 Если (internal::DebugHardenForceCopyInSwap())
504   Перебор — for (auto* p : {lhs, rhs})
505     Если (p->IsDefault())
505       Переходит к следующей итерации — continue;
506     Объявляет — std::string* old_value = p->tagged_ptr_.Get();
507     Объявляет — std::string* new_value = p->IsFixedSizeArena() ? Arena::Create<std::string>(arena, *old_value) : Arena::Create<std::string>(arena, std::move(*old_value));
511     Если (arena == nullptr)
512       Операция — delete old_value
513       Вызывает p->tagged_ptr_.SetAllocated(new_value)
514     Иначе
515       Вызывает p->tagged_ptr_.SetMutableArena(new_value)
```

<a id="sym-1880504"></a>

## google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 521 · function

```
void google::protobuf::internal::ArenaStringPtr::ClearNonDefaultToEmpty()
```

AST · строки 521–525

```
523 Вызывает ABSL_DCHECK(!tagged_ptr_.IsDefault())
524 Вызывает tagged_ptr_.Get()->clear()
```

<a id="sym-1880505"></a>

## google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenastring.h, строка 527 · function

```
std::string * google::protobuf::internal::ArenaStringPtr::UnsafeMutablePointer()
```

AST · строки 527–531

```
528 Вызывает ABSL_DCHECK(tagged_ptr_.IsMutable())
529 Вызывает ABSL_DCHECK(tagged_ptr_.Get() != nullptr)
530 Возвращает tagged_ptr_.Get()
```

<a id="sym-1880506"></a>

## google::protobuf::internal::RecordAllocateSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 27 · prototype

```
void google::protobuf::internal::RecordAllocateSlow(ThreadSafeArenaStats * info,size_t used,size_t allocated,size_t wasted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880507"></a>

## google::protobuf::internal::ThreadSafeArenaStats::ThreadSafeArenaStats

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 35 · prototype

```
google::protobuf::internal::ThreadSafeArenaStats::ThreadSafeArenaStats()
```

Комментарий исходника

```
Constructs the object but does not fill in any fields.
```

<a id="sym-1880508"></a>

## google::protobuf::internal::ThreadSafeArenaStats::~ThreadSafeArenaStats

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 36 · prototype

```
google::protobuf::internal::ThreadSafeArenaStats::~ThreadSafeArenaStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880509"></a>

## google::protobuf::internal::ThreadSafeArenaStats::PrepareForSampling

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 42 · prototype

```
void google::protobuf::internal::ThreadSafeArenaStats::PrepareForSampling(int64_t stride)
```

Комментарий исходника

```
Puts the object into a clean state, fills in the logically `const` members,
blocking for any readers that are currently sampling the object.  The
'stride' parameter is the number of ThreadSafeArenas that were instantiated
between this sample and the previous one.
```

<a id="sym-1880510"></a>

## google::protobuf::internal::ThreadSafeArenaStats::BlockStats::PrepareForSampling

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 53 · prototype

```
void google::protobuf::internal::ThreadSafeArenaStats::BlockStats::PrepareForSampling()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880511"></a>

## google::protobuf::internal::ThreadSafeArenaStats::RecordAllocateStats

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 85 · function

```
void google::protobuf::internal::ThreadSafeArenaStats::RecordAllocateStats(ThreadSafeArenaStats * info,size_t used,size_t allocated,size_t wasted)
```

AST · строки 85–89

```
87 Если (ABSL_PREDICT_TRUE(info == nullptr))
87   Завершает вызов без значения
88 Вызывает RecordAllocateSlow(info, used, allocated, wasted)
```

<a id="sym-1880512"></a>

## google::protobuf::internal::ThreadSafeArenaStats::FindBin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 92 · prototype

```
size_t google::protobuf::internal::ThreadSafeArenaStats::FindBin(size_t bytes)
```

Комментарий исходника

```
Returns the bin for the provided size.
```

<a id="sym-1880513"></a>

## google::protobuf::internal::ThreadSafeArenaStats::MinMaxBlockSizeForBin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 96 · prototype

```
std::pair<size_t,size_t> google::protobuf::internal::ThreadSafeArenaStats::MinMaxBlockSizeForBin(size_t bin)
```

Комментарий исходника

```
Returns the min and max bytes that can be stored in the histogram for
blocks in the provided bin.
```

<a id="sym-1880514"></a>

## google::protobuf::internal::SampleSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 110 · prototype

```
ThreadSafeArenaStats * google::protobuf::internal::SampleSlow(SamplingState & sampling_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880515"></a>

## google::protobuf::internal::UnsampleSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 111 · prototype

```
void google::protobuf::internal::UnsampleSlow(ThreadSafeArenaStats * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880516"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 115 · prototype

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1880517"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 116 · function

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle(ThreadSafeArenaStats * info)
```

AST · строки 116–117

```
117 Инициализирует — : info_(info)
117 Пустое тело функции.
```

<a id="sym-1880518"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::~ThreadSafeArenaStatsHandle

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 119 · function

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::~ThreadSafeArenaStatsHandle()
```

AST · строки 119–122

```
120 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
120   Завершает вызов без значения
121 Вызывает UnsampleSlow(info_)
```

<a id="sym-1880519"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 124 · function

```
google::protobuf::internal::ThreadSafeArenaStatsHandle::ThreadSafeArenaStatsHandle(ThreadSafeArenaStatsHandle && other)
```

AST · строки 124–125

```
125 Инициализирует — : info_(std::exchange(other.info_, nullptr))
125 Пустое тело функции.
```

<a id="sym-1880520"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 127 · function

```
ThreadSafeArenaStatsHandle & google::protobuf::internal::ThreadSafeArenaStatsHandle::operator =(ThreadSafeArenaStatsHandle && other)
```

Границы Ctags · строки 127–134

```
129 Если (ABSL_PREDICT_FALSE(info_ != nullptr))
130   Вызывает UnsampleSlow(info_)
132 Записывает в info_ значение std::exchange(other.info_, nullptr)
133 Возвращает *this
```

<a id="sym-1880521"></a>

## google::protobuf::internal::ThreadSafeArenaStatsHandle::MutableStats

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 136 · function

```
ThreadSafeArenaStats * google::protobuf::internal::ThreadSafeArenaStatsHandle::MutableStats()
```

AST · строки 136–136

```
136 Возвращает info_
```

<a id="sym-1880522"></a>

## google::protobuf::internal::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 138 · function

```
void google::protobuf::internal::swap(ThreadSafeArenaStatsHandle & lhs,ThreadSafeArenaStatsHandle & rhs)
```

Передаёт управление std::swap с аргументами lhs.info_, rhs.info_. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает std::swap(lhs.info_, rhs.info_)
```

<a id="sym-1880523"></a>

## google::protobuf::internal::Sample

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 156 · function

```
ThreadSafeArenaStatsHandle google::protobuf::internal::Sample()
```

AST · строки 156–161

```
157 Если (ABSL_PREDICT_TRUE(--global_sampling_state.next_sample > 0))
158   Возвращает ThreadSafeArenaStatsHandle(nullptr)
160 Возвращает ThreadSafeArenaStatsHandle(SampleSlow(global_sampling_state))
```

<a id="sym-1880524"></a>

## google::protobuf::internal::GlobalThreadSafeArenazSampler

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 204 · prototype

```
ThreadSafeArenazSampler & google::protobuf::internal::GlobalThreadSafeArenazSampler()
```

Комментарий исходника

```
Returns a global Sampler.
```

<a id="sym-1880525"></a>

## google::protobuf::internal::SetThreadSafeArenazConfigListener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 207 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazConfigListener(ThreadSafeArenazConfigListener l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880526"></a>

## google::protobuf::internal::SetThreadSafeArenazEnabled

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 210 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazEnabled(bool enabled)
```

Комментарий исходника

```
Enables or disables sampling for thread safe arenas.
```

<a id="sym-1880527"></a>

## google::protobuf::internal::SetThreadSafeArenazEnabledInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 211 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazEnabledInternal(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880528"></a>

## google::protobuf::internal::IsThreadSafeArenazEnabled

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 214 · prototype

```
bool google::protobuf::internal::IsThreadSafeArenazEnabled()
```

Комментарий исходника

```
Returns true if sampling is on, false otherwise.
```

<a id="sym-1880529"></a>

## google::protobuf::internal::SetThreadSafeArenazSampleParameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 217 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazSampleParameter(int32_t rate)
```

Комментарий исходника

```
Sets the rate at which thread safe arena will be sampled.
```

<a id="sym-1880530"></a>

## google::protobuf::internal::SetThreadSafeArenazSampleParameterInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 218 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazSampleParameterInternal(int32_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880531"></a>

## google::protobuf::internal::ThreadSafeArenazSampleParameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 221 · prototype

```
int32_t google::protobuf::internal::ThreadSafeArenazSampleParameter()
```

Комментарий исходника

```
Returns the rate at which thread safe arena will be sampled.
```

<a id="sym-1880532"></a>

## google::protobuf::internal::SetThreadSafeArenazMaxSamples

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 224 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazMaxSamples(int32_t max)
```

Комментарий исходника

```
Sets a soft max for the number of samples that will be kept.
```

<a id="sym-1880533"></a>

## google::protobuf::internal::SetThreadSafeArenazMaxSamplesInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 225 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazMaxSamplesInternal(int32_t max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880534"></a>

## google::protobuf::internal::ThreadSafeArenazMaxSamples

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 228 · prototype

```
size_t google::protobuf::internal::ThreadSafeArenazMaxSamples()
```

Комментарий исходника

```
Returns the max number of samples that will be kept.
```

<a id="sym-1880535"></a>

## google::protobuf::internal::SetThreadSafeArenazGlobalNextSample

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/arenaz_sampler.h, строка 231 · prototype

```
void google::protobuf::internal::SetThreadSafeArenazGlobalNextSample(int64_t next_sample)
```

Комментарий исходника

```
Sets the current value for when arenas should be next sampled.
```

<a id="sym-1880536"></a>

## google::protobuf::compiler::CodeGenerator::CodeGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 55 · prototype

```
google::protobuf::compiler::CodeGenerator::CodeGenerator()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1880537"></a>

## google::protobuf::compiler::CodeGenerator::CodeGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 56 · prototype

```
google::protobuf::compiler::CodeGenerator::CodeGenerator(const CodeGenerator &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880538"></a>

## google::protobuf::compiler::CodeGenerator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 57 · prototype

```
CodeGenerator & google::protobuf::compiler::CodeGenerator::operator =(const CodeGenerator &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880539"></a>

## google::protobuf::compiler::CodeGenerator::~CodeGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 58 · prototype

```
google::protobuf::compiler::CodeGenerator::~CodeGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880540"></a>

## google::protobuf::compiler::CodeGenerator::Generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 71 · prototype

```
bool google::protobuf::compiler::CodeGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1880541"></a>

## google::protobuf::compiler::CodeGenerator::GenerateAll

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 87 · prototype

```
bool google::protobuf::compiler::CodeGenerator::GenerateAll(const std::vector<const FileDescriptor * > & files,const std::string & parameter,GeneratorContext * generator_context,std::string * error) const
```

Комментарий исходника

```
Generates code for all given proto files.

WARNING: The canonical code generator design produces one or two output
files per input .proto file, and we do not wish to encourage alternate
designs.

A parameter is given as passed on the command line, as in |Generate()|
above.

Returns true if successful.  Otherwise, sets *error to a description of
the problem (e.g. "invalid parameter") and returns false.
```

<a id="sym-1880542"></a>

## google::protobuf::compiler::CodeGenerator::GetSupportedFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 103 · function

```
uint64_t google::protobuf::compiler::CodeGenerator::GetSupportedFeatures() const
```

AST · строки 103–103

```
103 Возвращает 0
```

<a id="sym-1880543"></a>

## google::protobuf::compiler::CodeGenerator::HasGenerateAll

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 109 · function

```
bool google::protobuf::compiler::CodeGenerator::HasGenerateAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1880544"></a>

## google::protobuf::compiler::CodeGenerator::GetFeatureExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 115 · function

```
std::vector<const FieldDescriptor * > google::protobuf::compiler::CodeGenerator::GetFeatureExtensions() const
```

AST · строки 115–117

```
116 Возвращает {}
```

<a id="sym-1880545"></a>

## google::protobuf::compiler::CodeGenerator::GetMinimumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 121 · function

```
Edition google::protobuf::compiler::CodeGenerator::GetMinimumEdition() const
```

AST · строки 121–121

```
121 Возвращает Edition::EDITION_UNKNOWN
```

<a id="sym-1880546"></a>

## google::protobuf::compiler::CodeGenerator::GetMaximumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 125 · function

```
Edition google::protobuf::compiler::CodeGenerator::GetMaximumEdition() const
```

AST · строки 125–125

```
125 Возвращает Edition::EDITION_UNKNOWN
```

<a id="sym-1880547"></a>

## google::protobuf::compiler::CodeGenerator::BuildFeatureSetDefaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 133 · prototype

```
absl::StatusOr<FeatureSetDefaults> google::protobuf::compiler::CodeGenerator::BuildFeatureSetDefaults() const
```

Комментарий исходника

```
Builds a default feature set mapping for this generator.

This will use the extensions specified by GetFeatureExtensions(), with the
supported edition range [GetMinimumEdition(), GetMaximumEdition].  It has
no side-effects, and code generators only need to call this if they want to
embed the defaults into the generated code.
```

<a id="sym-1880548"></a>

## google::protobuf::compiler::CodeGenerator::GetResolvedSourceFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 141 · function

```
const FeatureSet & google::protobuf::compiler::CodeGenerator::GetResolvedSourceFeatures(const DescriptorT & desc)
```

Границы Ctags · строки 141–143

```
142 Возвращает ::google::protobuf::internal::InternalFeatureHelper::GetFeatures(desc)
```

<a id="sym-1880549"></a>

## google::protobuf::compiler::CodeGenerator::GetUnresolvedSourceFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 151 · function

```
TypeTraitsT::ConstType google::protobuf::compiler::CodeGenerator::GetUnresolvedSourceFeatures(const DescriptorT & descriptor,const google::protobuf::internal::ExtensionIdentifier<FeatureSet,TypeTraitsT,field_type,is_packed> & extension)
```

AST · строки 151–157

```
155 Возвращает ::google::protobuf::internal::InternalFeatureHelper::GetUnresolvedFeatures( descriptor, extension)
```

<a id="sym-1880550"></a>

## google::protobuf::compiler::CodeGenerator::GetEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 160 · function

```
Edition google::protobuf::compiler::CodeGenerator::GetEdition(const FileDescriptor & file)
```

AST · строки 160–162

```
161 Возвращает ::google::protobuf::internal::InternalFeatureHelper::GetEdition(file)
```

<a id="sym-1880551"></a>

## google::protobuf::compiler::ProtocMinimumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 166 · function

```
auto google::protobuf::compiler::ProtocMinimumEdition()
```

AST · строки 166–166

```
166 Возвращает Edition::EDITION_PROTO2
```

<a id="sym-1880552"></a>

## google::protobuf::compiler::ProtocMaximumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 168 · function

```
auto google::protobuf::compiler::ProtocMaximumEdition()
```

AST · строки 168–168

```
168 Возвращает Edition::EDITION_2023
```

<a id="sym-1880553"></a>

## google::protobuf::compiler::MaximumKnownEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 173 · function

```
auto google::protobuf::compiler::MaximumKnownEdition()
```

AST · строки 173–173

```
173 Возвращает Edition::EDITION_2024
```

<a id="sym-1880554"></a>

## google::protobuf::compiler::GeneratorContext::GeneratorContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 181 · function

```
google::protobuf::compiler::GeneratorContext::GeneratorContext()
```

AST · строки 181–182

```
181 Пустое тело функции.
```

<a id="sym-1880555"></a>

## google::protobuf::compiler::GeneratorContext::GeneratorContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 183 · prototype

```
google::protobuf::compiler::GeneratorContext::GeneratorContext(const GeneratorContext &)
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880556"></a>

## google::protobuf::compiler::GeneratorContext::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 184 · prototype

```
GeneratorContext & google::protobuf::compiler::GeneratorContext::operator =(const GeneratorContext &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880557"></a>

## google::protobuf::compiler::GeneratorContext::~GeneratorContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 185 · prototype

```
google::protobuf::compiler::GeneratorContext::~GeneratorContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880558"></a>

## google::protobuf::compiler::GeneratorContext::Open

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 197 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::Open(const std::string & filename)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1880559"></a>

## google::protobuf::compiler::GeneratorContext::OpenForAppend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 200 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::OpenForAppend(const std::string & filename)
```

Комментарий исходника

```
Similar to Open() but the output will be appended to the file if exists
```

<a id="sym-1880560"></a>

## google::protobuf::compiler::GeneratorContext::OpenForInsert

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 208 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::OpenForInsert(const std::string & filename,const std::string & insertion_point)
```

Комментарий исходника

```
Creates a ZeroCopyOutputStream which will insert code into the given file
at the given insertion point.  See plugin.proto (plugin.pb.h) for more
information on insertion points.  The default implementation
assert-fails -- it exists only for backwards-compatibility.

WARNING:  This feature is currently EXPERIMENTAL and is subject to change.
```

<a id="sym-1880561"></a>

## google::protobuf::compiler::GeneratorContext::OpenForInsertWithGeneratedCodeInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 216 · prototype

```
io::ZeroCopyOutputStream * google::protobuf::compiler::GeneratorContext::OpenForInsertWithGeneratedCodeInfo(const std::string & filename,const std::string & insertion_point,const google::protobuf::GeneratedCodeInfo & info)
```

Комментарий исходника

```
Similar to OpenForInsert, but if `info` is non-empty, will open (or create)
filename.pb.meta and insert info at the appropriate place with the
necessary shifts. The default implementation ignores `info`.

WARNING:  This feature will be REMOVED in the near future.
```

<a id="sym-1880562"></a>

## google::protobuf::compiler::GeneratorContext::ListParsedFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 223 · prototype

```
void google::protobuf::compiler::GeneratorContext::ListParsedFiles(std::vector<const FileDescriptor * > * output)
```

Комментарий исходника

```
Returns a vector of FileDescriptors for all the files being compiled
in this run.  Useful for languages, such as Go, that treat files
differently when compiled as a set rather than individually.
```

<a id="sym-1880563"></a>

## google::protobuf::compiler::GeneratorContext::GetCompilerVersion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 227 · prototype

```
void google::protobuf::compiler::GeneratorContext::GetCompilerVersion(Version * version) const
```

Комментарий исходника

```
Retrieves the version number of the protocol compiler associated with
this GeneratorContext.
```

<a id="sym-1880564"></a>

## google::protobuf::compiler::CanSkipEditionCheck

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator.h, строка 236 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::CanSkipEditionCheck(absl::string_view filename)
```

Комментарий исходника

```
Returns true if the proto path can skip edition check.
```

<a id="sym-1880565"></a>

## google::protobuf::compiler::ParseGeneratorParameter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator_lite.h, строка 30 · prototype

```
PROTOC_EXPORT void google::protobuf::compiler::ParseGeneratorParameter(absl::string_view,std::vector<std::pair<std::string,std::string>> *)
```

Комментарий исходника

```
Several code generators treat the parameter argument as holding a
list of options separated by commas.  This helper function parses
a set of comma-delimited name/value pairs: e.g.,
"foo=bar,baz,moo=corge"
parses to the pairs:
("foo", "bar"), ("baz", ""), ("moo", "corge")
```

<a id="sym-1880566"></a>

## google::protobuf::compiler::StripProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator_lite.h, строка 34 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::StripProto(absl::string_view filename)
```

Комментарий исходника

```
Strips ".proto" or ".protodevel" from the end of a filename.
```

<a id="sym-1880567"></a>

## google::protobuf::compiler::IsKnownFeatureProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/code_generator_lite.h, строка 37 · prototype

```
PROTOC_EXPORT bool google::protobuf::compiler::IsKnownFeatureProto(absl::string_view filename)
```

Комментарий исходника

```
Returns true if the proto path corresponds to a known feature file.
```

<a id="sym-1880568"></a>

## google::protobuf::compiler::CommandLineInterface::CommandLineInterface

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 103 · prototype

```
google::protobuf::compiler::CommandLineInterface::CommandLineInterface()
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается CommandLineInterface(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1880569"></a>

## google::protobuf::compiler::CommandLineInterface::CommandLineInterface

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 104 · prototype

```
google::protobuf::compiler::CommandLineInterface::CommandLineInterface(const CommandLineInterface &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880570"></a>

## google::protobuf::compiler::CommandLineInterface::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 105 · prototype

```
CommandLineInterface & google::protobuf::compiler::CommandLineInterface::operator =(const CommandLineInterface &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880571"></a>

## google::protobuf::compiler::CommandLineInterface::~CommandLineInterface

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 106 · prototype

```
google::protobuf::compiler::CommandLineInterface::~CommandLineInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880572"></a>

## google::protobuf::compiler::CommandLineInterface::RegisterGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 124 · prototype

```
void google::protobuf::compiler::CommandLineInterface::RegisterGenerator(const std::string & flag_name,CodeGenerator * generator,const std::string & help_text)
```

Комментарий исходника

```
Register a code generator for a language.

Parameters:
* flag_name: The command-line flag used to specify an output file of
this type.  The name must start with a '-'.  If the name is longer
than one letter, it must start with two '-'s.
* generator: The CodeGenerator which will be called to generate files
of this type.
* help_text: Text describing this flag in the --help output.

Some generators accept extra parameters.  You can specify this parameter
on the command-line by placing it before the output directory, separated
by a colon:
protoc --foo_out=enable_bar:outdir
The text before the colon is passed to CodeGenerator::Generate() as the
"parameter".
```

<a id="sym-1880573"></a>

## google::protobuf::compiler::CommandLineInterface::RegisterGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 135 · prototype

```
void google::protobuf::compiler::CommandLineInterface::RegisterGenerator(const std::string & flag_name,const std::string & option_flag_name,CodeGenerator * generator,const std::string & help_text)
```

Комментарий исходника

```
Register a code generator for a language.
Besides flag_name you can specify another option_flag_name that could be
used to pass extra parameters to the registered code generator.
Suppose you have registered a generator by calling:
command_line_interface.RegisterGenerator("--foo_out", "--foo_opt", ...)
Then you could invoke the compiler with a command like:
protoc --foo_out=enable_bar:outdir --foo_opt=enable_baz
This will pass "enable_bar,enable_baz" as the parameter to the generator.
```

<a id="sym-1880574"></a>

## google::protobuf::compiler::CommandLineInterface::AllowPlugins

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 176 · prototype

```
void google::protobuf::compiler::CommandLineInterface::AllowPlugins(const std::string & exe_name_prefix)
```

Комментарий исходника

```
Enables "plugins".  In this mode, if a command-line flag ends with "_out"
but does not match any registered generator, the compiler will attempt to
find a "plugin" to implement the generator.  Plugins are just executables.
They should live somewhere in the PATH.

The compiler determines the executable name to search for by concatenating
exe_name_prefix with the unrecognized flag name, removing "_out".  So, for
example, if exe_name_prefix is "protoc-" and you pass the flag --foo_out,
the compiler will try to run the program "protoc-gen-foo".

The plugin program should implement the following usage:
plugin [--out=OUTDIR] [--parameter=PARAMETER] PROTO_FILES < DESCRIPTORS
--out indicates the output directory (as passed to the --foo_out
parameter); if omitted, the current directory should be used.  --parameter
gives the generator parameter, if any was provided (see below).  The
PROTO_FILES list the .proto files which were given on the compiler
command-line; these are the files for which the plugin is expected to
generate output code.  Finally, DESCRIPTORS is an encoded FileDescriptorSet
(as defined in descriptor.proto).  This is piped to the plugin's stdin.
The set will include descriptors for all the files listed in PROTO_FILES as
well as all files that they import.  The plugin MUST NOT attempt to read
the PROTO_FILES directly -- it must use the FileDescriptorSet.

The plugin should generate whatever files are necessary, as code generators
normally do.  It should write the names of all files it generates to
stdout.  The names should be relative to the output directory, NOT absolute
names or relative to the current directory.  If any errors occur, error
messages should be written to stderr.  If an error is fatal, the plugin
should exit with a non-zero exit code.

Plugins can have generator parameters similar to normal built-in
generators. Extra generator parameters can be passed in via a matching
"_opt" parameter. For example:
protoc --plug_out=enable_bar:outdir --plug_opt=enable_baz
This will pass "enable_bar,enable_baz" as the parameter to the plugin.
```

<a id="sym-1880575"></a>

## google::protobuf::compiler::CommandLineInterface::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 183 · prototype

```
int google::protobuf::compiler::CommandLineInterface::Run(int argc,const char * const argv[])
```

Комментарий исходника

```
Run the Protocol Compiler with the given command-line parameters.
Returns the error code which should be returned by main().

It may not be safe to call Run() in a multi-threaded environment because
it calls strerror().  I'm not sure why you'd want to do this anyway.
```

<a id="sym-1880576"></a>

## google::protobuf::compiler::CommandLineInterface::SetInputsAreProtoPathRelative

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 189 · function

```
void google::protobuf::compiler::CommandLineInterface::SetInputsAreProtoPathRelative(bool)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1880577"></a>

## google::protobuf::compiler::CommandLineInterface::SetVersionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 194 · function

```
void google::protobuf::compiler::CommandLineInterface::SetVersionInfo(const std::string & text)
```

Выполняет присваивание version_info_ из text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в version_info_ значение text
```

<a id="sym-1880578"></a>

## google::protobuf::compiler::CommandLineInterface::set_opensource_runtime

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 198 · function

```
void google::protobuf::compiler::CommandLineInterface::set_opensource_runtime(bool opensource)
```

Выполняет присваивание opensource_runtime_ из opensource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–200

```
199 Записывает в opensource_runtime_ значение opensource
```

<a id="sym-1880579"></a>

## google::protobuf::compiler::CommandLineInterface::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 212 · prototype

```
void google::protobuf::compiler::CommandLineInterface::Clear()
```

Комментарий исходника

```
Clear state from previous Run().
```

<a id="sym-1880580"></a>

## google::protobuf::compiler::CommandLineInterface::MakeProtoProtoPathRelative

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 216 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::MakeProtoProtoPathRelative(DiskSourceTree * source_tree,std::string * proto,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Remaps the proto file so that it is relative to one of the directories
in proto_path_.  Returns false if an error occurred.
```

<a id="sym-1880581"></a>

## google::protobuf::compiler::CommandLineInterface::MakeInputsBeProtoPathRelative

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 222 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::MakeInputsBeProtoPathRelative(DiskSourceTree * source_tree,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Remaps each file in input_files_ so that it is relative to one of the
directories in proto_path_.  Returns false if an error occurred.
```

<a id="sym-1880582"></a>

## google::protobuf::compiler::CommandLineInterface::EnforceProto3OptionalSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 227 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::EnforceProto3OptionalSupport(const std::string & codegen_name,uint64_t supported_features,const std::vector<const FileDescriptor * > & parsed_files) const
```

Комментарий исходника

```
Fails if these files use proto3 optional and the code generator doesn't
support it. This is a permanent check.
```

<a id="sym-1880583"></a>

## google::protobuf::compiler::CommandLineInterface::EnforceEditionsSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 231 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::EnforceEditionsSupport(const std::string & codegen_name,uint64_t supported_features,Edition minimum_edition,Edition maximum_edition,const std::vector<const FileDescriptor * > & parsed_files) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880584"></a>

## google::protobuf::compiler::CommandLineInterface::EnforceProtocEditionsSupport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 236 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::EnforceProtocEditionsSupport(const std::vector<const FileDescriptor * > & parsed_files) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880585"></a>

## google::protobuf::compiler::CommandLineInterface::ParseArguments

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 248 · prototype

```
ParseArgumentStatus google::protobuf::compiler::CommandLineInterface::ParseArguments(int argc,const char * const argv[])
```

Комментарий исходника

```
Parse all command-line arguments.
```

<a id="sym-1880586"></a>

## google::protobuf::compiler::CommandLineInterface::ExpandArgumentFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 252 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::ExpandArgumentFile(const char * file,std::vector<std::string> * arguments)
```

Комментарий исходника

```
Read an argument file and append the file's content to the list of
arguments. Return false if the file cannot be read.
```

<a id="sym-1880587"></a>

## google::protobuf::compiler::CommandLineInterface::ParseArgument

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 266 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::ParseArgument(const char * arg,std::string * name,std::string * value)
```

Комментарий исходника

```
Parses a command-line argument into a name/value pair.  Returns
true if the next argument in the argv should be used as the value,
false otherwise.

Examples:
"-Isrc/protos" ->
name = "-I", value = "src/protos"
"--cpp_out=src/foo.pb2.cc" ->
name = "--cpp_out", value = "src/foo.pb2.cc"
"foo.proto" ->
name = "", value = "foo.proto"
```

<a id="sym-1880588"></a>

## google::protobuf::compiler::CommandLineInterface::InterpretArgument

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 269 · prototype

```
ParseArgumentStatus google::protobuf::compiler::CommandLineInterface::InterpretArgument(const std::string & name,const std::string & value)
```

Комментарий исходника

```
Interprets arguments parsed with ParseArgument.
```

<a id="sym-1880589"></a>

## google::protobuf::compiler::CommandLineInterface::PrintHelpText

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 273 · prototype

```
void google::protobuf::compiler::CommandLineInterface::PrintHelpText()
```

Комментарий исходника

```
Print the --help text to stderr.
```

<a id="sym-1880590"></a>

## google::protobuf::compiler::CommandLineInterface::InitializeDiskSourceTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 276 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::InitializeDiskSourceTree(DiskSourceTree * source_tree,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Loads proto_path_ into the provided source_tree.
```

<a id="sym-1880591"></a>

## google::protobuf::compiler::CommandLineInterface::VerifyInputFilesInDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 280 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::VerifyInputFilesInDescriptors(DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
Verify that all the input files exist in the given database.
```

<a id="sym-1880592"></a>

## google::protobuf::compiler::CommandLineInterface::ParseInputFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 283 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::ParseInputFiles(DescriptorPool * descriptor_pool,DiskSourceTree * source_tree,std::vector<const FileDescriptor * > * parsed_files)
```

Комментарий исходника

```
Parses input_files_ into parsed_files
```

<a id="sym-1880593"></a>

## google::protobuf::compiler::CommandLineInterface::SetupFeatureResolution

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 287 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::SetupFeatureResolution(DescriptorPool & pool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880594"></a>

## google::protobuf::compiler::CommandLineInterface::GenerateOutput

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 291 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::GenerateOutput(const std::vector<const FileDescriptor * > & parsed_files,const OutputDirective & output_directive,GeneratorContext * generator_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880595"></a>

## google::protobuf::compiler::CommandLineInterface::GeneratePluginOutput

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 294 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::GeneratePluginOutput(const std::vector<const FileDescriptor * > & parsed_files,const std::string & plugin_name,const std::string & parameter,GeneratorContext * generator_context,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880596"></a>

## google::protobuf::compiler::CommandLineInterface::EncodeOrDecode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 300 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::EncodeOrDecode(const DescriptorPool * pool)
```

Комментарий исходника

```
Implements --encode and --decode.
```

<a id="sym-1880597"></a>

## google::protobuf::compiler::CommandLineInterface::WriteDescriptorSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 303 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::WriteDescriptorSet(const std::vector<const FileDescriptor * > & parsed_files)
```

Комментарий исходника

```
Implements the --descriptor_set_out option.
```

<a id="sym-1880598"></a>

## google::protobuf::compiler::CommandLineInterface::WriteEditionDefaults

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 307 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::WriteEditionDefaults(const DescriptorPool & pool)
```

Комментарий исходника

```
Implements the --edition_defaults_out option.
```

<a id="sym-1880599"></a>

## google::protobuf::compiler::CommandLineInterface::GenerateDependencyManifestFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 310 · prototype

```
bool google::protobuf::compiler::CommandLineInterface::GenerateDependencyManifestFile(const std::vector<const FileDescriptor * > & parsed_files,const GeneratorContextMap & output_directories,DiskSourceTree * source_tree)
```

Комментарий исходника

```
Implements the --dependency_out option
```

<a id="sym-1880600"></a>

## google::protobuf::compiler::CommandLineInterface::PrintFreeFieldNumbers

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 329 · prototype

```
void google::protobuf::compiler::CommandLineInterface::PrintFreeFieldNumbers(const Descriptor * descriptor)
```

Комментарий исходника

```
Implements the --print_free_field_numbers. This function prints free field
numbers into stdout for the message and it's nested message types in
post-order, i.e. nested types first. Printed range are left-right
inclusive, i.e. [a, b].

Groups:
For historical reasons, groups are considered to share the same
field number space with the parent message, thus it will not print free
field numbers for groups. The field numbers used in the groups are
excluded in the free field numbers of the parent message.

Extension Ranges:
Extension ranges are considered ocuppied field numbers and they will not be
listed as free numbers in the output.
```

<a id="sym-1880601"></a>

## google::protobuf::compiler::CommandLineInterface::GetTransitiveDependencies

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 340 · prototype

```
void google::protobuf::compiler::CommandLineInterface::GetTransitiveDependencies(const FileDescriptor * file,absl::flat_hash_set<const FileDescriptor * > * already_seen,RepeatedPtrField<FileDescriptorProto> * output,const TransitiveDependencyOptions & options=TransitiveDependencyOptions ())
```

Комментарий исходника

```
Get all transitive dependencies of the given file (including the file
itself), adding them to the given list of FileDescriptorProtos.  The
protos will be ordered such that every file is listed before any file that
depends on it, so that you can call DescriptorPool::BuildFile() on them
in order.  Any files in *already_seen will not be added, and each file
added will be inserted into *already_seen.  If include_source_code_info
(from TransitiveDependencyOptions) is true then include the source code
information in the FileDescriptorProtos. If include_json_name is true,
populate the json_name field of FieldDescriptorProto for all fields.
```

<a id="sym-1880602"></a>

## google::protobuf::compiler::CommandLineInterface::FindGeneratorByFlag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 364 · prototype

```
const GeneratorInfo * google::protobuf::compiler::CommandLineInterface::FindGeneratorByFlag(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880603"></a>

## google::protobuf::compiler::CommandLineInterface::FindGeneratorByOption

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/command_line_interface.h, строка 365 · prototype

```
const GeneratorInfo * google::protobuf::compiler::CommandLineInterface::FindGeneratorByOption(const std::string & option) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880604"></a>

## google::protobuf::compiler::cpp::ProtobufNamespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 47 · function

```
absl::string_view google::protobuf::compiler::cpp::ProtobufNamespace(const Options & opts)
```

AST · строки 47–53

```
49 Объявляет — constexpr absl::string_view kGoogle3Ns = "proto2";
50 Объявляет — constexpr absl::string_view kOssNs = "google::protobuf";
52 Возвращает opts.opensource_runtime ? kOssNs : kGoogle3Ns
```

<a id="sym-1880605"></a>

## google::protobuf::compiler::cpp::DeprecatedAttribute

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 55 · function

```
std::string google::protobuf::compiler::cpp::DeprecatedAttribute(const Options &,const FieldDescriptor * d)
```

AST · строки 55–58

```
57 Возвращает d->options().deprecated() ? "[[deprecated]] " : ""
```

<a id="sym-1880606"></a>

## google::protobuf::compiler::cpp::DeprecatedAttribute

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 60 · function

```
std::string google::protobuf::compiler::cpp::DeprecatedAttribute(const Options &,const EnumValueDescriptor * d)
```

AST · строки 60–63

```
62 Возвращает d->options().deprecated() ? "[[deprecated]] " : ""
```

<a id="sym-1880607"></a>

## google::protobuf::compiler::cpp::MessageVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 70 · prototype

```
absl::flat_hash_map<absl::string_view,std::string> google::protobuf::compiler::cpp::MessageVars(const Descriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880608"></a>

## google::protobuf::compiler::cpp::SetCommonMessageDataVariables

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 74 · prototype

```
void google::protobuf::compiler::cpp::SetCommonMessageDataVariables(const Descriptor * descriptor,absl::flat_hash_map<absl::string_view,std::string> * variables)
```

Комментарий исходника

```
Variables to access message data from the message scope.
```

<a id="sym-1880609"></a>

## google::protobuf::compiler::cpp::UnknownFieldsVars

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 78 · prototype

```
absl::flat_hash_map<absl::string_view,std::string> google::protobuf::compiler::cpp::UnknownFieldsVars(const Descriptor * desc,const Options & opts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880610"></a>

## google::protobuf::compiler::cpp::SetUnknownFieldsVariable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 81 · prototype

```
void google::protobuf::compiler::cpp::SetUnknownFieldsVariable(const Descriptor * descriptor,const Options & options,absl::flat_hash_map<absl::string_view,std::string> * variables)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880611"></a>

## google::protobuf::compiler::cpp::GetBootstrapBasename

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 85 · prototype

```
bool google::protobuf::compiler::cpp::GetBootstrapBasename(const Options & options,absl::string_view basename,std::string * bootstrap_basename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880612"></a>

## google::protobuf::compiler::cpp::MaybeBootstrap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 87 · prototype

```
bool google::protobuf::compiler::cpp::MaybeBootstrap(const Options & options,GeneratorContext * generator_context,bool bootstrap_flag,std::string * basename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880613"></a>

## google::protobuf::compiler::cpp::IsBootstrapProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 89 · prototype

```
bool google::protobuf::compiler::cpp::IsBootstrapProto(const Options & options,const FileDescriptor * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880614"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 95 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const FileDescriptor * d,const Options & options)
```

Комментарий исходника

```
Name space of the proto file. This namespace is such that the string
"<namespace>::some_name" is the correct fully qualified namespace.
This means if the package is empty the namespace is "", and otherwise
the namespace is "::foo::bar::...::baz" without trailing semi-colons.
```

<a id="sym-1880615"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 96 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const Descriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880616"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 97 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const FieldDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880617"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 98 · prototype

```
std::string google::protobuf::compiler::cpp::Namespace(const EnumDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880618"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 99 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const FileDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880619"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 100 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const Descriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880620"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 101 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const FieldDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880621"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 102 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const EnumDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880622"></a>

## google::protobuf::compiler::cpp::CanInitializeByZeroing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 107 · prototype

```
bool google::protobuf::compiler::cpp::CanInitializeByZeroing(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Returns true if it's safe to init "field" to zero.
```

<a id="sym-1880623"></a>

## google::protobuf::compiler::cpp::CanClearByZeroing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 111 · prototype

```
bool google::protobuf::compiler::cpp::CanClearByZeroing(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if it's safe to reset "field" to zero.
```

<a id="sym-1880624"></a>

## google::protobuf::compiler::cpp::HasTrivialSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 113 · prototype

```
bool google::protobuf::compiler::cpp::HasTrivialSwap(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Determines if swap can be implemented via memcpy.
```

<a id="sym-1880625"></a>

## google::protobuf::compiler::cpp::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 116 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::ClassName(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880626"></a>

## google::protobuf::compiler::cpp::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 117 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::ClassName(const EnumDescriptor * enum_descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880627"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 119 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const Descriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880628"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 120 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedClassName(const EnumDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880629"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 122 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::QualifiedClassName(const Descriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880630"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 123 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::QualifiedClassName(const EnumDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880631"></a>

## google::protobuf::compiler::cpp::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 135 · function

```
std::string google::protobuf::compiler::cpp::ClassName(const Descriptor * descriptor,bool qualified)
```

AST · строки 135–138

```
136 Возвращает qualified ? QualifiedClassName(descriptor, Options()) : ClassName(descriptor)
```

<a id="sym-1880632"></a>

## google::protobuf::compiler::cpp::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 140 · function

```
std::string google::protobuf::compiler::cpp::ClassName(const EnumDescriptor * descriptor,bool qualified)
```

AST · строки 140–143

```
141 Возвращает qualified ? QualifiedClassName(descriptor, Options()) : ClassName(descriptor)
```

<a id="sym-1880633"></a>

## google::protobuf::compiler::cpp::ExtensionName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 147 · prototype

```
std::string google::protobuf::compiler::cpp::ExtensionName(const FieldDescriptor * d)
```

Комментарий исходника

```
Returns the extension name prefixed with the class name if nested but without
the package name.
```

<a id="sym-1880634"></a>

## google::protobuf::compiler::cpp::QualifiedExtensionName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 149 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedExtensionName(const FieldDescriptor * d,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880635"></a>

## google::protobuf::compiler::cpp::QualifiedExtensionName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 151 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedExtensionName(const FieldDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880636"></a>

## google::protobuf::compiler::cpp::DefaultInstanceType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 154 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultInstanceType(const Descriptor * descriptor,const Options & options,bool split=false)
```

Комментарий исходника

```
Type name of default instance.
```

<a id="sym-1880637"></a>

## google::protobuf::compiler::cpp::DefaultInstanceName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 158 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultInstanceName(const Descriptor * descriptor,const Options & options,bool split=false)
```

Комментарий исходника

```
Non-qualified name of the default_instance of this message.
```

<a id="sym-1880638"></a>

## google::protobuf::compiler::cpp::DefaultInstancePtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 163 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultInstancePtr(const Descriptor * descriptor,const Options & options,bool split=false)
```

Комментарий исходника

```
Non-qualified name of the default instance pointer. This is used only for
implicit weak fields, where we need an extra indirection.
```

<a id="sym-1880639"></a>

## google::protobuf::compiler::cpp::QualifiedDefaultInstanceName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 167 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedDefaultInstanceName(const Descriptor * descriptor,const Options & options,bool split=false)
```

Комментарий исходника

```
Fully qualified name of the default_instance of this message.
```

<a id="sym-1880640"></a>

## google::protobuf::compiler::cpp::QualifiedDefaultInstancePtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 172 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedDefaultInstancePtr(const Descriptor * descriptor,const Options & options,bool split=false)
```

Комментарий исходника

```
Fully qualified name of the default instance pointer.
```

<a id="sym-1880641"></a>

## google::protobuf::compiler::cpp::ClassDataType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 177 · prototype

```
std::string google::protobuf::compiler::cpp::ClassDataType(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Name of the ClassData subclass used for a message.
```

<a id="sym-1880642"></a>

## google::protobuf::compiler::cpp::DescriptorTableName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 180 · prototype

```
std::string google::protobuf::compiler::cpp::DescriptorTableName(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
DescriptorTable variable name.
```

<a id="sym-1880643"></a>

## google::protobuf::compiler::cpp::FileDllExport

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 185 · prototype

```
std::string google::protobuf::compiler::cpp::FileDllExport(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
When declaring symbol externs from another file, this macro will supply the
dllexport needed for the target file, if any.
```

<a id="sym-1880644"></a>

## google::protobuf::compiler::cpp::SuperClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 188 · prototype

```
std::string google::protobuf::compiler::cpp::SuperClassName(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Name of the base class: google::protobuf::Message or google::protobuf::MessageLite.
```

<a id="sym-1880645"></a>

## google::protobuf::compiler::cpp::ResolveKnownNameCollisions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 206 · prototype

```
std::string google::protobuf::compiler::cpp::ResolveKnownNameCollisions(absl::string_view name,NameContext name_context,NameKind name_kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880646"></a>

## google::protobuf::compiler::cpp::ResolveKeyword

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 210 · prototype

```
std::string google::protobuf::compiler::cpp::ResolveKeyword(absl::string_view name)
```

Комментарий исходника

```
Adds an underscore if necessary to prevent conflicting with a keyword.
```

<a id="sym-1880647"></a>

## google::protobuf::compiler::cpp::FieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 216 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::FieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the (unqualified) name that should be used for this field in C++ code.
The name is coerced to lower-case to emulate proto1 behavior.  People
should be using lowercase-with-underscores style for proto field names
anyway, so normally this just returns field->name().
```

<a id="sym-1880648"></a>

## google::protobuf::compiler::cpp::FieldMemberName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 219 · prototype

```
std::string google::protobuf::compiler::cpp::FieldMemberName(const FieldDescriptor * field,bool split)
```

Комментарий исходника

```
Returns the (unqualified) private member name for this field in C++ code.
```

<a id="sym-1880649"></a>

## google::protobuf::compiler::cpp::EstimateAlignmentSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 225 · prototype

```
int google::protobuf::compiler::cpp::EstimateAlignmentSize(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns an estimate of the compiler's alignment for the field.  This
can't guarantee to be correct because the generated code could be compiled on
different systems with different alignment rules.  The estimates below assume
64-bit pointers.
```

<a id="sym-1880650"></a>

## google::protobuf::compiler::cpp::EstimateSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 231 · prototype

```
int google::protobuf::compiler::cpp::EstimateSize(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns an estimate of the size of the field.  This
can't guarantee to be correct because the generated code could be compiled on
different systems with different alignment rules.  The estimates below assume
64-bit pointers.
```

<a id="sym-1880651"></a>

## google::protobuf::compiler::cpp::FieldConstantName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 235 · prototype

```
std::string google::protobuf::compiler::cpp::FieldConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the unqualified name that should be used for a field's field
number constant.
```

<a id="sym-1880652"></a>

## google::protobuf::compiler::cpp::FieldScope

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 239 · function

```
const Descriptor * google::protobuf::compiler::cpp::FieldScope(const FieldDescriptor * field)
```

AST · строки 239–242

```
240 Возвращает field->is_extension() ? field->extension_scope() : field->containing_type()
```

<a id="sym-1880653"></a>

## google::protobuf::compiler::cpp::FieldMessageTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 246 · prototype

```
std::string google::protobuf::compiler::cpp::FieldMessageTypeName(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
Returns the fully-qualified type name field->message_type().  Usually this
is just ClassName(field->message_type(), true);
```

<a id="sym-1880654"></a>

## google::protobuf::compiler::cpp::PrimitiveTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 250 · prototype

```
const char * google::protobuf::compiler::cpp::PrimitiveTypeName(FieldDescriptor::CppType type)
```

Комментарий исходника

```
Get the C++ type name for a primitive type (e.g. "double", "::int32", etc.).
```

<a id="sym-1880655"></a>

## google::protobuf::compiler::cpp::PrimitiveTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 251 · prototype

```
std::string google::protobuf::compiler::cpp::PrimitiveTypeName(const Options & options,FieldDescriptor::CppType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880656"></a>

## google::protobuf::compiler::cpp::DeclaredTypeMethodName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 256 · prototype

```
const char * google::protobuf::compiler::cpp::DeclaredTypeMethodName(FieldDescriptor::Type type)
```

Комментарий исходника

```
Get the declared type name in CamelCase format, as is used e.g. for the
methods of WireFormat.  For example, TYPE_INT32 becomes "Int32".
```

<a id="sym-1880657"></a>

## google::protobuf::compiler::cpp::Int32ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 259 · prototype

```
std::string google::protobuf::compiler::cpp::Int32ToString(int number)
```

Комментарий исходника

```
Return the code that evaluates to the number when compiled.
```

<a id="sym-1880658"></a>

## google::protobuf::compiler::cpp::DefaultValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 262 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultValue(const Options & options,const FieldDescriptor * field)
```

Комментарий исходника

```
Get code that evaluates to the field's default value.
```

<a id="sym-1880659"></a>

## google::protobuf::compiler::cpp::DefaultValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 265 · prototype

```
std::string google::protobuf::compiler::cpp::DefaultValue(const FieldDescriptor * field)
```

Комментарий исходника

```
Compatibility function for callers outside proto2.
```

<a id="sym-1880660"></a>

## google::protobuf::compiler::cpp::FilenameIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 268 · prototype

```
std::string google::protobuf::compiler::cpp::FilenameIdentifier(absl::string_view filename)
```

Комментарий исходника

```
Convert a file name into a valid identifier.
```

<a id="sym-1880661"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 272 · prototype

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,absl::string_view filename,const Options & options)
```

Комментарий исходника

```
For each .proto file generates a unique name. To prevent collisions of
symbols in the global namespace
```

<a id="sym-1880662"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 274 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const FileDescriptor * d,const Options & options)
```

AST · строки 274–277

```
276 Возвращает UniqueName(name, d->name(), options)
```

<a id="sym-1880663"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 278 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const Descriptor * d,const Options & options)
```

AST · строки 278–281

```
280 Возвращает UniqueName(name, d->file(), options)
```

<a id="sym-1880664"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 282 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const EnumDescriptor * d,const Options & options)
```

AST · строки 282–285

```
284 Возвращает UniqueName(name, d->file(), options)
```

<a id="sym-1880665"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 286 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const ServiceDescriptor * d,const Options & options)
```

AST · строки 286–290

```
289 Возвращает UniqueName(name, d->file(), options)
```

<a id="sym-1880666"></a>

## google::protobuf::compiler::cpp::InternalRuntimeOptions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 294 · function

```
Options google::protobuf::compiler::cpp::InternalRuntimeOptions()
```

AST · строки 294–298

```
295 Объявляет — Options options;
296 Записывает в options.opensource_runtime значение false
297 Возвращает options
```

<a id="sym-1880667"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 299 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,absl::string_view filename)
```

AST · строки 299–302

```
301 Возвращает UniqueName(name, filename, InternalRuntimeOptions())
```

<a id="sym-1880668"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 303 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const FileDescriptor * d)
```

AST · строки 303–305

```
304 Возвращает UniqueName(name, d->name(), InternalRuntimeOptions())
```

<a id="sym-1880669"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 306 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const Descriptor * d)
```

AST · строки 306–308

```
307 Возвращает UniqueName(name, d->file(), InternalRuntimeOptions())
```

<a id="sym-1880670"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 309 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const EnumDescriptor * d)
```

AST · строки 309–311

```
310 Возвращает UniqueName(name, d->file(), InternalRuntimeOptions())
```

<a id="sym-1880671"></a>

## google::protobuf::compiler::cpp::UniqueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 312 · function

```
std::string google::protobuf::compiler::cpp::UniqueName(absl::string_view name,const ServiceDescriptor * d)
```

AST · строки 312–315

```
314 Возвращает UniqueName(name, d->file(), InternalRuntimeOptions())
```

<a id="sym-1880672"></a>

## google::protobuf::compiler::cpp::QualifiedFileLevelSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 318 · prototype

```
std::string google::protobuf::compiler::cpp::QualifiedFileLevelSymbol(const FileDescriptor * file,absl::string_view name,const Options & options)
```

Комментарий исходника

```
Return the qualified C++ name for a file level symbol.
```

<a id="sym-1880673"></a>

## google::protobuf::compiler::cpp::EscapeTrigraphs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 323 · prototype

```
std::string google::protobuf::compiler::cpp::EscapeTrigraphs(absl::string_view to_escape)
```

Комментарий исходника

```
Escape C++ trigraphs by escaping question marks to \?
```

<a id="sym-1880674"></a>

## google::protobuf::compiler::cpp::SafeFunctionName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 326 · prototype

```
std::string google::protobuf::compiler::cpp::SafeFunctionName(const Descriptor * descriptor,const FieldDescriptor * field,absl::string_view prefix)
```

Комментарий исходника

```
Escaped function name to eliminate naming conflict.
```

<a id="sym-1880675"></a>

## google::protobuf::compiler::cpp::GetOptimizeFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 331 · prototype

```
FileOptions_OptimizeMode google::protobuf::compiler::cpp::GetOptimizeFor(const FileDescriptor * file,const Options & options)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880732)

Комментарий исходника

```
Returns the optimize mode for <file>, respecting <options.enforce_lite>.
```

<a id="sym-1880676"></a>

## google::protobuf::compiler::cpp::UseUnknownFieldSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 336 · function

```
bool google::protobuf::compiler::cpp::UseUnknownFieldSet(const FileDescriptor * file,const Options & options)
```

AST · строки 336–339

```
338 Возвращает GetOptimizeFor(file, options) != FileOptions::LITE_RUNTIME
```

<a id="sym-1880677"></a>

## google::protobuf::compiler::cpp::IsWeak

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 341 · function

```
bool google::protobuf::compiler::cpp::IsWeak(const FieldDescriptor * field,const Options & options)
```

AST · строки 341–347

```
342 Если (field->options().weak())
343   Вызывает ABSL_CHECK(!options.opensource_runtime)
344   Возвращает true
346 Возвращает false
```

<a id="sym-1880678"></a>

## google::protobuf::compiler::cpp::IsCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 349 · function

```
bool google::protobuf::compiler::cpp::IsCord(const FieldDescriptor * field)
```

AST · строки 349–352

```
350 Возвращает field->cpp_type() == FieldDescriptor::CPPTYPE_STRING && field->cpp_string_type() == FieldDescriptor::CppStringType::kCord
```

<a id="sym-1880679"></a>

## google::protobuf::compiler::cpp::IsString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 354 · function

```
bool google::protobuf::compiler::cpp::IsString(const FieldDescriptor * field)
```

AST · строки 354–358

```
355 Возвращает field->cpp_type() == FieldDescriptor::CPPTYPE_STRING && (field->cpp_string_type() == FieldDescriptor::CppStringType::kString || field->cpp_string_type() == FieldDescriptor::CppStringType::kView)
```

<a id="sym-1880680"></a>

## google::protobuf::compiler::cpp::IsArenaStringPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 361 · function

```
bool google::protobuf::compiler::cpp::IsArenaStringPtr(const FieldDescriptor * field)
```

AST · строки 361–364

```
362 Возвращает field->cpp_string_type() == FieldDescriptor::CppStringType::kString || field->cpp_string_type() == FieldDescriptor::CppStringType::kView
```

<a id="sym-1880681"></a>

## google::protobuf::compiler::cpp::IsProfileDriven

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 366 · prototype

```
bool google::protobuf::compiler::cpp::IsProfileDriven(const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880682"></a>

## google::protobuf::compiler::cpp::IsRarelyPresent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 369 · prototype

```
bool google::protobuf::compiler::cpp::IsRarelyPresent(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
Returns true if `field` is unlikely to be present based on PDProto profile.
```

<a id="sym-1880683"></a>

## google::protobuf::compiler::cpp::IsLikelyPresent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 372 · prototype

```
bool google::protobuf::compiler::cpp::IsLikelyPresent(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
Returns true if `field` is likely to be present based on PDProto profile.
```

<a id="sym-1880684"></a>

## google::protobuf::compiler::cpp::GetPresenceProbability

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 374 · prototype

```
absl::optional<float> google::protobuf::compiler::cpp::GetPresenceProbability(const FieldDescriptor * field,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880685"></a>

## google::protobuf::compiler::cpp::GetFieldGroupPresenceProbability

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 381 · prototype

```
absl::optional<float> google::protobuf::compiler::cpp::GetFieldGroupPresenceProbability(const std::vector<const FieldDescriptor * > & fields,const Options & options)
```

Комментарий исходника

```
GetFieldGroupPresenceProbability computes presence probability for a group of
fields. It uses the absence probability (easier to compute)
(1 - p1) * (1 - p2) * ... * (1 - pn), and in the end the aggregate presence
probability can be expressed as (1 - all_absent_probability).
```

<a id="sym-1880686"></a>

## google::protobuf::compiler::cpp::IsStringInliningEnabled

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 384 · prototype

```
bool google::protobuf::compiler::cpp::IsStringInliningEnabled(const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880687"></a>

## google::protobuf::compiler::cpp::CanStringBeInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 387 · prototype

```
bool google::protobuf::compiler::cpp::CanStringBeInlined(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if the provided field is a singular string and can be inlined.
```

<a id="sym-1880688"></a>

## google::protobuf::compiler::cpp::IsStringInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 391 · prototype

```
bool google::protobuf::compiler::cpp::IsStringInlined(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
Returns true if `field` is a string field that can and should be inlined
based on PDProto profile.
```

<a id="sym-1880689"></a>

## google::protobuf::compiler::cpp::IsFieldInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 396 · function

```
bool google::protobuf::compiler::cpp::IsFieldInlined(const FieldDescriptor * field,const Options & options)
```

Возвращает результат IsStringInlined с аргументами field, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает IsStringInlined(field, options)
```

<a id="sym-1880690"></a>

## google::protobuf::compiler::cpp::HasLazyFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 402 · prototype

```
bool google::protobuf::compiler::cpp::HasLazyFields(const FileDescriptor * file,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Does the given FileDescriptor use lazy fields?
```

<a id="sym-1880691"></a>

## google::protobuf::compiler::cpp::IsLazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 406 · prototype

```
bool google::protobuf::compiler::cpp::IsLazy(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Is the given field a supported lazy field?
```

<a id="sym-1880692"></a>

## google::protobuf::compiler::cpp::IsExplicitLazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 411 · function

```
bool google::protobuf::compiler::cpp::IsExplicitLazy(const FieldDescriptor * field)
```

AST · строки 411–421

```
412 Если (field->is_map() || field->is_repeated())
413   Возвращает false
416 Если (field->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE)
417   Возвращает false
420 Возвращает field->options().lazy() || field->options().unverified_lazy()
```

<a id="sym-1880693"></a>

## google::protobuf::compiler::cpp::GetLazyStyle

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 423 · prototype

```
internal::field_layout::TransformValidation google::protobuf::compiler::cpp::GetLazyStyle(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880694"></a>

## google::protobuf::compiler::cpp::IsEagerlyVerifiedLazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 427 · prototype

```
bool google::protobuf::compiler::cpp::IsEagerlyVerifiedLazy(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880695"></a>

## google::protobuf::compiler::cpp::IsLazilyVerifiedLazy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 430 · prototype

```
bool google::protobuf::compiler::cpp::IsLazilyVerifiedLazy(const FieldDescriptor * field,const Options & options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 674](symbols-1881.md#sym-1880739)

<a id="sym-1880696"></a>

## google::protobuf::compiler::cpp::ShouldVerify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 432 · prototype

```
bool google::protobuf::compiler::cpp::ShouldVerify(const Descriptor * descriptor,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880697"></a>

## google::protobuf::compiler::cpp::ShouldVerify

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 434 · prototype

```
bool google::protobuf::compiler::cpp::ShouldVerify(const FileDescriptor * file,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880698"></a>

## google::protobuf::compiler::cpp::ShouldVerifyRecursively

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 436 · prototype

```
bool google::protobuf::compiler::cpp::ShouldVerifyRecursively(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880699"></a>

## google::protobuf::compiler::cpp::ShouldVerifySimple

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 455 · prototype

```
VerifySimpleType google::protobuf::compiler::cpp::ShouldVerifySimple(const Descriptor * descriptor)
```

Комментарий исходника

```
Returns VerifySimpleType if messages can be verified by predefined methods.
```

<a id="sym-1880700"></a>

## google::protobuf::compiler::cpp::ShouldSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 459 · prototype

```
bool google::protobuf::compiler::cpp::ShouldSplit(const Descriptor * desc,const Options & options)
```

Комментарий исходника

```
Is the given message being split (go/pdsplit)?
```

<a id="sym-1880701"></a>

## google::protobuf::compiler::cpp::ShouldSplit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 462 · prototype

```
bool google::protobuf::compiler::cpp::ShouldSplit(const FieldDescriptor * field,const Options & options)
```

Комментарий исходника

```
Is the given field being split out?
```

<a id="sym-1880702"></a>

## google::protobuf::compiler::cpp::ShouldForceAllocationOnConstruction

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 466 · prototype

```
bool google::protobuf::compiler::cpp::ShouldForceAllocationOnConstruction(const Descriptor * desc,const Options & options)
```

Комментарий исходника

```
Should we generate code that force creating an allocation in the constructor
of the given message?
```

<a id="sym-1880703"></a>

## google::protobuf::compiler::cpp::IsPresentMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 470 · prototype

```
bool google::protobuf::compiler::cpp::IsPresentMessage(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Returns true if the message is present based on PDProto profile.
```

<a id="sym-1880704"></a>

## google::protobuf::compiler::cpp::FindHottestField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 473 · prototype

```
const FieldDescriptor * google::protobuf::compiler::cpp::FindHottestField(const std::vector<const FieldDescriptor * > & fields,const Options & options)
```

Комментарий исходника

```
Returns the most likely present field. Returns nullptr if not profile driven.
```

<a id="sym-1880705"></a>

## google::protobuf::compiler::cpp::HasExtensionsOrExtendableMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 477 · prototype

```
bool google::protobuf::compiler::cpp::HasExtensionsOrExtendableMessage(const FileDescriptor * file)
```

Комментарий исходника

```
Does the file contain any definitions that need extension_set.h?
```

<a id="sym-1880706"></a>

## google::protobuf::compiler::cpp::HasRepeatedFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 482 · prototype

```
bool google::protobuf::compiler::cpp::HasRepeatedFields(const FileDescriptor * file)
```

Комментарий исходника

```
Does the file have any repeated fields, necessitating the file to include
repeated_field.h? This does not include repeated extensions, since those are
all stored internally in an ExtensionSet, not a separate RepeatedField*.
```

<a id="sym-1880707"></a>

## google::protobuf::compiler::cpp::HasStringPieceFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 486 · prototype

```
bool google::protobuf::compiler::cpp::HasStringPieceFields(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Does the file have any string/bytes fields with ctype=STRING_PIECE? This
does not include extensions, since ctype is ignored for extensions.
```

<a id="sym-1880708"></a>

## google::protobuf::compiler::cpp::HasCordFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 490 · prototype

```
bool google::protobuf::compiler::cpp::HasCordFields(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Does the file have any string/bytes fields with ctype=CORD? This does not
include extensions, since ctype is ignored for extensions.
```

<a id="sym-1880709"></a>

## google::protobuf::compiler::cpp::HasMapFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 494 · prototype

```
bool google::protobuf::compiler::cpp::HasMapFields(const FileDescriptor * file)
```

Комментарий исходника

```
Does the file have any map fields, necessitating the file to include
map_field_inl.h and map.h.
```

<a id="sym-1880710"></a>

## google::protobuf::compiler::cpp::HasEnumDefinitions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 497 · prototype

```
bool google::protobuf::compiler::cpp::HasEnumDefinitions(const FileDescriptor * file)
```

Комментарий исходника

```
Does this file have any enum type definitions?
```

<a id="sym-1880711"></a>

## google::protobuf::compiler::cpp::HasV2MessageTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 500 · prototype

```
bool google::protobuf::compiler::cpp::HasV2MessageTable(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Returns true if any message in the file can have v2 table.
```

<a id="sym-1880712"></a>

## google::protobuf::compiler::cpp::HasV2ParseTable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 501 · prototype

```
bool google::protobuf::compiler::cpp::HasV2ParseTable(const FileDescriptor * file,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880713"></a>

## google::protobuf::compiler::cpp::IsV2ParseEnabledForMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 503 · prototype

```
bool google::protobuf::compiler::cpp::IsV2ParseEnabledForMessage(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880714"></a>

## google::protobuf::compiler::cpp::IsV2EnabledForMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 506 · prototype

```
bool google::protobuf::compiler::cpp::IsV2EnabledForMessage(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Returns true if a message (descriptor) can have v2 table.
```

<a id="sym-1880715"></a>

## google::protobuf::compiler::cpp::HasGeneratedMethods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 511 · function

```
bool google::protobuf::compiler::cpp::HasGeneratedMethods(const FileDescriptor * file,const Options & options)
```

AST · строки 511–514

```
513 Возвращает GetOptimizeFor(file, options) != FileOptions::CODE_SIZE
```

<a id="sym-1880716"></a>

## google::protobuf::compiler::cpp::HasDescriptorMethods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 517 · function

```
bool google::protobuf::compiler::cpp::HasDescriptorMethods(const FileDescriptor * file,const Options & options)
```

AST · строки 517–520

```
519 Возвращает GetOptimizeFor(file, options) != FileOptions::LITE_RUNTIME
```

<a id="sym-1880717"></a>

## google::protobuf::compiler::cpp::HasGenericServices

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 523 · function

```
bool google::protobuf::compiler::cpp::HasGenericServices(const FileDescriptor * file,const Options & options)
```

AST · строки 523–528

```
525 Возвращает file->service_count() > 0 && GetOptimizeFor(file, options) != FileOptions::LITE_RUNTIME && file->options().cc_generic_services()
```

<a id="sym-1880718"></a>

## google::protobuf::compiler::cpp::IsProto2MessageSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 530 · function

```
bool google::protobuf::compiler::cpp::IsProto2MessageSet(const Descriptor * descriptor,const Options & options)
```

AST · строки 530–537

```
532 Возвращает !options.opensource_runtime && options.enforce_mode != EnforceOptimizeMode::kLiteRuntime && !options.lite_implicit_weak_fields && descriptor->options().message_set_wire_format() && descriptor->full_name() == "google.protobuf.bridge.MessageSet"
```

<a id="sym-1880719"></a>

## google::protobuf::compiler::cpp::IsMapEntryMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 539 · function

```
bool google::protobuf::compiler::cpp::IsMapEntryMessage(const Descriptor * descriptor)
```

AST · строки 539–541

```
540 Возвращает descriptor->options().map_entry()
```

<a id="sym-1880720"></a>

## google::protobuf::compiler::cpp::IsStringOrMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 544 · prototype

```
bool google::protobuf::compiler::cpp::IsStringOrMessage(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns true if the field's CPPTYPE is string or message.
```

<a id="sym-1880721"></a>

## google::protobuf::compiler::cpp::UnderscoresToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 546 · prototype

```
std::string google::protobuf::compiler::cpp::UnderscoresToCamelCase(absl::string_view input,bool cap_next_letter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880722"></a>

## google::protobuf::compiler::cpp::IsCrossFileMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 549 · function

```
bool google::protobuf::compiler::cpp::IsCrossFileMessage(const FieldDescriptor * field)
```

AST · строки 549–552

```
550 Возвращает field->cpp_type() == FieldDescriptor::CPPTYPE_MESSAGE && field->message_type()->file() != field->file()
```

<a id="sym-1880723"></a>

## google::protobuf::compiler::cpp::MakeDefaultName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 554 · function

```
std::string google::protobuf::compiler::cpp::MakeDefaultName(const FieldDescriptor * field)
```

AST · строки 554–557

```
555 Возвращает absl::StrCat("_i_give_permission_to_break_this_code_default_", FieldName(field), "_")
```

<a id="sym-1880724"></a>

## google::protobuf::compiler::cpp::MakeDefaultFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 569 · function

```
std::string google::protobuf::compiler::cpp::MakeDefaultFieldName(const FieldDescriptor * field)
```

AST · строки 569–571

```
570 Возвращает absl::StrCat("Impl_::", MakeDefaultName(field))
```

<a id="sym-1880725"></a>

## google::protobuf::compiler::cpp::MakeVarintCachedSizeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 573 · function

```
std::string google::protobuf::compiler::cpp::MakeVarintCachedSizeName(const FieldDescriptor * field)
```

AST · строки 573–575

```
574 Возвращает absl::StrCat("_", FieldName(field), "_cached_byte_size_")
```

<a id="sym-1880726"></a>

## google::protobuf::compiler::cpp::MakeVarintCachedSizeFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 588 · function

```
std::string google::protobuf::compiler::cpp::MakeVarintCachedSizeFieldName(const FieldDescriptor * field,bool split)
```

AST · строки 588–592

```
590 Возвращает absl::StrCat("_impl_.", split ? "_split_->" : "", "_", FieldName(field), "_cached_byte_size_")
```

<a id="sym-1880727"></a>

## google::protobuf::compiler::cpp::IsAnyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 598 · prototype

```
bool google::protobuf::compiler::cpp::IsAnyMessage(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Note: A lot of libraries detect Any protos based on Descriptor::full_name()
while the two functions below use FileDescriptor::name(). In a sane world the
two approaches should be equivalent. But if you are dealing with descriptors
from untrusted sources, you might need to match semantics across libraries.
```

<a id="sym-1880728"></a>

## google::protobuf::compiler::cpp::IsAnyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 599 · prototype

```
bool google::protobuf::compiler::cpp::IsAnyMessage(const Descriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880729"></a>

## google::protobuf::compiler::cpp::IsWellKnownMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 601 · prototype

```
bool google::protobuf::compiler::cpp::IsWellKnownMessage(const FileDescriptor * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880730"></a>

## google::protobuf::compiler::cpp::IncludeGuard

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 605 · function

```
std::string google::protobuf::compiler::cpp::IncludeGuard(const FileDescriptor * file,GeneratedFileType file_type,const Options & options)
```

AST · строки 605–622

```
610 Объявляет — std::string extension;
611 Выбор ветви — switch (file_type)
612   Ветка GeneratedFileType::kPbH
613     Записывает в extension значение ".pb.h"
614     Выходит из ближайшего цикла или switch — break;
615   Ветка GeneratedFileType::kProtoH
616     Записывает в extension значение ".proto.h"
617     Выходит из ближайшего цикла или switch — break;
618   Ветка GeneratedFileType::kProtoStaticReflectionH
619     Записывает в extension значение ".proto.static_reflection.h"
621 Возвращает FilenameIdentifier(absl::StrCat(file->name(), extension))
```

<a id="sym-1880731"></a>

## google::protobuf::compiler::cpp::GetOptimizeFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 628 · prototype

```
FileOptions_OptimizeMode google::protobuf::compiler::cpp::GetOptimizeFor(const FileDescriptor * file,const Options & options,bool * has_opt_codesize_extension)
```

Комментарий исходника

```
Returns the OptimizeMode for this file, furthermore it updates a status
bool if has_opt_codesize_extension is non-null. If this status bool is true
it means this file contains an extension that itself is defined as
optimized_for = CODE_SIZE.
```

<a id="sym-1880732"></a>

## google::protobuf::compiler::cpp::GetOptimizeFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 631 · function

```
FileOptions_OptimizeMode google::protobuf::compiler::cpp::GetOptimizeFor(const FileDescriptor * file,const Options & options)
```

Возвращает результат GetOptimizeFor с аргументами file, options, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает GetOptimizeFor(file, options, nullptr)
```

<a id="sym-1880733"></a>

## google::protobuf::compiler::cpp::NeedsEagerDescriptorAssignment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 635 · function

```
bool google::protobuf::compiler::cpp::NeedsEagerDescriptorAssignment(const FileDescriptor * file,const Options & options)
```

AST · строки 635–651

```
637 Объявляет — bool has_opt_codesize_extension;
638 Если (GetOptimizeFor(file, options, &has_opt_codesize_extension) == FileOptions::CODE_SIZE && has_opt_codesize_extension)
645   Возвращает true
646 Иначе
649   Возвращает false
```

<a id="sym-1880734"></a>

## google::protobuf::compiler::cpp::FlattenMessagesInFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 654 · prototype

```
void google::protobuf::compiler::cpp::FlattenMessagesInFile(const FileDescriptor * file,std::vector<const Descriptor * > * result)
```

Комментарий исходника

```
This orders the messages in a .pb.cc as it's outputted by file.cc
```

<a id="sym-1880735"></a>

## google::protobuf::compiler::cpp::FlattenMessagesInFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 656 · function

```
std::vector<const Descriptor * > google::protobuf::compiler::cpp::FlattenMessagesInFile(const FileDescriptor * file)
```

AST · строки 656–661

```
658 Объявляет — std::vector<const Descriptor*> result;
659 Вызывает FlattenMessagesInFile(file, &result)
660 Возвращает result
```

<a id="sym-1880736"></a>

## google::protobuf::compiler::cpp::TopologicalSortMessagesInFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 663 · prototype

```
std::vector<const Descriptor * > google::protobuf::compiler::cpp::TopologicalSortMessagesInFile(const FileDescriptor * file,MessageSCCAnalyzer & scc_analyzer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880737"></a>

## google::protobuf::compiler::cpp::HasWeakFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 666 · prototype

```
bool google::protobuf::compiler::cpp::HasWeakFields(const Descriptor * desc,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880738"></a>

## google::protobuf::compiler::cpp::HasWeakFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 667 · prototype

```
bool google::protobuf::compiler::cpp::HasWeakFields(const FileDescriptor * file,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880739"></a>

## google::protobuf::compiler::cpp::ShouldIgnoreRequiredFieldCheck

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 671 · function

```
bool google::protobuf::compiler::cpp::ShouldIgnoreRequiredFieldCheck(const FieldDescriptor * field,const Options & options)
```

Возвращает результат IsLazilyVerifiedLazy с аргументами field, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–675

```
674 Возвращает IsLazilyVerifiedLazy(field, options)
```

<a id="sym-1880740"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::MessageSCCAnalyzer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 691 · function

```
google::protobuf::compiler::cpp::MessageSCCAnalyzer::MessageSCCAnalyzer(const Options & options)
```

AST · строки 691–691

```
691 Инициализирует — : options_(options)
691 Пустое тело функции.
```

<a id="sym-1880741"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCCAnalysis

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 693 · prototype

```
MessageAnalysis google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCCAnalysis(const SCC * scc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880742"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasRequiredFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 695 · function

```
bool google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasRequiredFields(const Descriptor * descriptor)
```

AST · строки 695–698

```
696 Объявляет — MessageAnalysis result = GetSCCAnalysis(GetSCC(descriptor));
697 Возвращает result.contains_required || result.contains_extension
```

<a id="sym-1880743"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasWeakField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 699 · function

```
bool google::protobuf::compiler::cpp::MessageSCCAnalyzer::HasWeakField(const Descriptor * descriptor)
```

AST · строки 699–702

```
700 Объявляет — MessageAnalysis result = GetSCCAnalysis(GetSCC(descriptor));
701 Возвращает result.contains_weak
```

<a id="sym-1880744"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCC

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 703 · function

```
const SCC * google::protobuf::compiler::cpp::MessageSCCAnalyzer::GetSCC(const Descriptor * descriptor)
```

Возвращает результат analyzer_.GetSCC с аргументами descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–705

```
704 Возвращает analyzer_.GetSCC(descriptor)
```

<a id="sym-1880745"></a>

## google::protobuf::compiler::cpp::MessageSCCAnalyzer::DepsGenerator::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 709 · function

```
std::vector<const Descriptor * > google::protobuf::compiler::cpp::MessageSCCAnalyzer::DepsGenerator::operator ()(const Descriptor * desc) const
```

AST · строки 709–717

```
710 Объявляет — std::vector<const Descriptor*> deps;
711 Цикл — for (int i = 0; i < desc->field_count(); i++)
712   Если (desc->field(i)->message_type())
713     Вызывает deps.push_back(desc->field(i)->message_type())
716 Возвращает deps
```

<a id="sym-1880746"></a>

## google::protobuf::compiler::cpp::ListAllFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 724 · prototype

```
void google::protobuf::compiler::cpp::ListAllFields(const Descriptor * d,std::vector<const FieldDescriptor * > * fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880747"></a>

## google::protobuf::compiler::cpp::ListAllFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 726 · prototype

```
void google::protobuf::compiler::cpp::ListAllFields(const FileDescriptor * d,std::vector<const FieldDescriptor * > * fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880748"></a>

## google::protobuf::compiler::cpp::ForEachField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 730 · function

```
void google::protobuf::compiler::cpp::ForEachField(const Descriptor * d,T && func)
```

AST · строки 730–742

```
731 Если (do_nested_types)
732   Цикл — for (int i = 0; i < d->nested_type_count(); i++)
733     Вызывает ForEachField<true>(d->nested_type(i), std::forward<T&&>(func))
736 Цикл — for (int i = 0; i < d->extension_count(); i++)
737   Вызывает func(d->extension(i))
739 Цикл — for (int i = 0; i < d->field_count(); i++)
740   Вызывает func(d->field(i))
```

<a id="sym-1880749"></a>

## google::protobuf::compiler::cpp::ForEachField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 745 · function

```
void google::protobuf::compiler::cpp::ForEachField(const FileDescriptor * d,T && func)
```

AST · строки 745–752

```
746 Цикл — for (int i = 0; i < d->message_type_count(); i++)
747   Вызывает ForEachField<true>(d->message_type(i), std::forward<T&&>(func))
749 Цикл — for (int i = 0; i < d->extension_count(); i++)
750   Вызывает func(d->extension(i))
```

<a id="sym-1880750"></a>

## google::protobuf::compiler::cpp::ListAllTypesForServices

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 754 · prototype

```
void google::protobuf::compiler::cpp::ListAllTypesForServices(const FileDescriptor * fd,std::vector<const Descriptor * > * types)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880751"></a>

## google::protobuf::compiler::cpp::UsingImplicitWeakDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 810 · prototype

```
bool google::protobuf::compiler::cpp::UsingImplicitWeakDescriptor(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Whether this type should use the implicit weak feature for descriptor based
objects.

This feature allows tree shaking within a single translation unit by
decoupling the messages from the TU-wide `file_default_instances` array.
This way there are no static initializers in the TU pointing to any part of
the generated classes and they can be GC'd by the linker.
Instead of direct use, we have two ways to weakly refer to the default
instances:
- Each default instance is located on its own section, and we use a
`&__start_section_name` pointer to access it. This is a reference that
allows GC to happen. This step is used with dynamic linking.
- We also allow merging all these sections at link time into the
`pb_defaults` section. All surviving messages will be injected back into
the `file_default_instances` when the runtime is initialized. This is
useful when doing static linking and you want to avoid having an unbounded
number of sections.

Any object that gets GC'd will have a `nullptr` in the respective slot in the
`file_default_instances` array. The runtime will recognize this and will
dynamically generate the object if needed. This logic is in the
`GeneratedMessageFactory::GetPrototype`.  It will fall back to a
`DynamicMessage` for the missing objects.
This allows all of reflection to keep working normally, even for types that
were dropped. Note that dropping the _classes_ will not drop the descriptor
information. The messages are still going to be registered in the generated
`DescriptorPool` and will be available via normal `FindMessageTypeByName` and
friends.

A "pin" is adding dependency edge in the graph for the GC.
The default instance and vtable of a message pin each other. If any one
lives, they both do. This is important. The default instance of the message
pins the vtable trivially by using it. The vtable pins the default instance
by having a StrongPointer into it from any of the virtual functions.

All parent messages pin their children.
SPEED messages do this implicitly via the TcParseTable, which contain
pointers to the submessages.
CODE_SIZE messages explicitly add a pin via `StrongPointer` somewhere in
their codegen.
LITE messages do not participate at all in this feature.

For extensions, the identifiers currently pin the extendee. The extended is
assumed to by pinned elsewhere since we already have an instance of it when
we call `.GetExtension` et al. The extension identifier itself is not
automatically pinned, so it has to be used to participate in the graph.
Registration of the extensions do not pin the extended or the extendee. At
registration time we will eagerly create a prototype object if one is
missing to insert in the extension table in ExtensionSet.

For services, the TU unconditionally pins the request/response objects.
This is the status quo for simplicity to avoid modifying the RPC layer. It
might be improved in the future.
```

<a id="sym-1880752"></a>

## google::protobuf::compiler::cpp::StrongReferenceToType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 814 · prototype

```
std::string google::protobuf::compiler::cpp::StrongReferenceToType(const Descriptor * desc,const Options & options)
```

Комментарий исходника

```
Generates a strong reference to the message in `desc`, as a statement.
```

<a id="sym-1880753"></a>

## google::protobuf::compiler::cpp::WeakDescriptorDataSection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 821 · prototype

```
std::string google::protobuf::compiler::cpp::WeakDescriptorDataSection(absl::string_view prefix,const Descriptor * descriptor,int index_in_file_messages,const Options & options)
```

Комментарий исходника

```
Generates the section name to be used for a data object when using implicit
weak descriptors. The prefix determines the kind of object and the section it
will be merged into afterwards.
See `UsingImplicitWeakDescriptor` above.
```

<a id="sym-1880754"></a>

## google::protobuf::compiler::cpp::WeakDefaultInstanceSection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 828 · function

```
std::string google::protobuf::compiler::cpp::WeakDefaultInstanceSection(const Descriptor * descriptor,int index_in_file_messages,const Options & options)
```

Возвращает результат WeakDescriptorDataSection с аргументами "def", descriptor, index_in_file_messages, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–833

```
831 Возвращает WeakDescriptorDataSection("def", descriptor, index_in_file_messages, options)
```

<a id="sym-1880755"></a>

## google::protobuf::compiler::cpp::UsingImplicitWeakFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 836 · prototype

```
bool google::protobuf::compiler::cpp::UsingImplicitWeakFields(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Indicates whether we should use implicit weak fields for this file.
```

<a id="sym-1880756"></a>

## google::protobuf::compiler::cpp::IsImplicitWeakField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 840 · prototype

```
bool google::protobuf::compiler::cpp::IsImplicitWeakField(const FieldDescriptor * field,const Options & options,MessageSCCAnalyzer * scc_analyzer)
```

Комментарий исходника

```
Indicates whether to treat this field as implicitly weak.
```

<a id="sym-1880757"></a>

## google::protobuf::compiler::cpp::SimpleBaseClass

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 843 · function

```
std::string google::protobuf::compiler::cpp::SimpleBaseClass(const Descriptor * desc,const Options & options)
```

AST · строки 843–859

```
846 Если (!HasDescriptorMethods(desc->file(), options))
846   Возвращает ""
848 Если (UsingImplicitWeakDescriptor(desc->file(), options))
848   Возвращает ""
849 Если (desc->extension_range_count() != 0)
849   Возвращает ""
852 Если (options.field_listener_options.inject_field_listener_events)
852   Возвращает ""
853 Если (desc->field_count() == 0)
854   Возвращает "ZeroFieldsBase"
858 Возвращает ""
```

<a id="sym-1880758"></a>

## google::protobuf::compiler::cpp::HasSimpleBaseClass

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 861 · function

```
bool google::protobuf::compiler::cpp::HasSimpleBaseClass(const Descriptor * desc,const Options & options)
```

AST · строки 861–863

```
862 Возвращает !SimpleBaseClass(desc, options).empty()
```

<a id="sym-1880759"></a>

## google::protobuf::compiler::cpp::HasSimpleBaseClasses

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 865 · function

```
bool google::protobuf::compiler::cpp::HasSimpleBaseClasses(const FileDescriptor * file,const Options & options)
```

AST · строки 865–871

```
867 Возвращает internal::cpp::VisitDescriptorsInFileOrder( file, [&](const Descriptor* desc) { return HasSimpleBaseClass(desc, options); })
```

<a id="sym-1880760"></a>

## google::protobuf::compiler::cpp::HasSimpleBaseClasses::__anondd1ddfd30102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 868 · function

```
google::protobuf::compiler::cpp::HasSimpleBaseClasses::__anondd1ddfd30102(const Descriptor* desc)
```

Лямбда AST · строки 868–870

```
868 Захват лямбды — [&]
869 Возвращает HasSimpleBaseClass(desc, options)
```

<a id="sym-1880761"></a>

## google::protobuf::compiler::cpp::HasTracker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 874 · function

```
bool google::protobuf::compiler::cpp::HasTracker(const Descriptor * desc,const Options & options)
```

AST · строки 874–879

```
875 Возвращает options.field_listener_options.inject_field_listener_events && desc->file()->options().optimize_for() != google::protobuf::FileOptions::LITE_RUNTIME && !IsMapEntryMessage(desc)
```

<a id="sym-1880762"></a>

## google::protobuf::compiler::cpp::HasImplData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 882 · function

```
bool google::protobuf::compiler::cpp::HasImplData(const Descriptor * desc,const Options & options)
```

AST · строки 882–884

```
883 Возвращает !HasSimpleBaseClass(desc, options)
```

<a id="sym-1880763"></a>

## google::protobuf::compiler::cpp::Formatter::Formatter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 928 · function

```
google::protobuf::compiler::cpp::Formatter::Formatter(io::Printer * printer)
```

AST · строки 928–928

```
928 Инициализирует — : printer_(printer)
928 Пустое тело функции.
```

<a id="sym-1880764"></a>

## google::protobuf::compiler::cpp::Formatter::Formatter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 929 · function

```
google::protobuf::compiler::cpp::Formatter::Formatter(io::Printer * printer,const absl::flat_hash_map<absl::string_view,std::string> & vars)
```

AST · строки 929–931

```
931 Инициализирует — : printer_(printer), vars_(vars)
931 Пустое тело функции.
```

<a id="sym-1880765"></a>

## google::protobuf::compiler::cpp::Formatter::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 934 · function

```
void google::protobuf::compiler::cpp::Formatter::Set(absl::string_view key,const T & value)
```

AST · строки 934–936

```
935 Записывает в vars_[key] значение ToString(value)
```

<a id="sym-1880766"></a>

## google::protobuf::compiler::cpp::Formatter::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 939 · function

```
void google::protobuf::compiler::cpp::Formatter::operator ()(const char * format,const Args &...args) const
```

AST · строки 939–941

```
940 Вызывает printer_->FormatInternal({ToString(args)...}, vars_, format)
```

<a id="sym-1880767"></a>

## google::protobuf::compiler::cpp::Formatter::Indent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 943 · function

```
void google::protobuf::compiler::cpp::Formatter::Indent() const
```

Передаёт управление printer_->Indent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 943–943

```
943 Вызывает printer_->Indent()
```

<a id="sym-1880768"></a>

## google::protobuf::compiler::cpp::Formatter::Outdent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 944 · function

```
void google::protobuf::compiler::cpp::Formatter::Outdent() const
```

Передаёт управление printer_->Outdent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 944–944

```
944 Вызывает printer_->Outdent()
```

<a id="sym-1880769"></a>

## google::protobuf::compiler::cpp::Formatter::printer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 945 · function

```
io::Printer * google::protobuf::compiler::cpp::Formatter::printer() const
```

AST · строки 945–945

```
945 Возвращает printer_
```

<a id="sym-1880770"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndenter::ScopedIndenter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 949 · function

```
google::protobuf::compiler::cpp::Formatter::ScopedIndenter::ScopedIndenter(Formatter * format)
```

AST · строки 949–951

```
949 Инициализирует — : format_(format)
950 Вызывает format_->Indent()
```

<a id="sym-1880771"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndenter::~ScopedIndenter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 952 · function

```
google::protobuf::compiler::cpp::Formatter::ScopedIndenter::~ScopedIndenter()
```

Передаёт управление format_->Outdent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 952–952

```
952 Вызывает format_->Outdent()
```

<a id="sym-1880772"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 958 · function

```
ScopedIndenter google::protobuf::compiler::cpp::Formatter::ScopedIndent()
```

Возвращает результат ScopedIndenter с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–958

```
958 Возвращает ScopedIndenter(this)
```

<a id="sym-1880773"></a>

## google::protobuf::compiler::cpp::Formatter::ScopedIndent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 960 · function

```
ScopedIndenter google::protobuf::compiler::cpp::Formatter::ScopedIndent(const char * format,const Args &&...args)
```

AST · строки 960–964

```
962 Вызывает (*this)(format, static_cast<Args&&>(args)...)
963 Возвращает ScopedIndenter(this)
```

<a id="sym-1880774"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 971 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(absl::string_view s)
```

Возвращает результат std::string с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает std::string(s)
```

<a id="sym-1880775"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 974 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(I x)
```

Возвращает результат absl::StrCat с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–976

```
975 Возвращает absl::StrCat(x)
```

<a id="sym-1880776"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 977 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(absl::Hex x)
```

Возвращает результат absl::StrCat с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–977

```
977 Возвращает absl::StrCat(x)
```

<a id="sym-1880777"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 978 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const FieldDescriptor * d)
```

Возвращает результат Payload с аргументами d, GeneratedCodeInfo::Annotation::NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–980

```
979 Возвращает Payload(d, GeneratedCodeInfo::Annotation::NONE)
```

<a id="sym-1880778"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 981 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const Descriptor * d)
```

Возвращает результат Payload с аргументами d, GeneratedCodeInfo::Annotation::NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–983

```
982 Возвращает Payload(d, GeneratedCodeInfo::Annotation::NONE)
```

<a id="sym-1880779"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 984 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const EnumDescriptor * d)
```

Возвращает результат Payload с аргументами d, GeneratedCodeInfo::Annotation::NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–986

```
985 Возвращает Payload(d, GeneratedCodeInfo::Annotation::NONE)
```

<a id="sym-1880780"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 987 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const EnumValueDescriptor * d)
```

Возвращает результат Payload с аргументами d, GeneratedCodeInfo::Annotation::NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–989

```
988 Возвращает Payload(d, GeneratedCodeInfo::Annotation::NONE)
```

<a id="sym-1880781"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 990 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(const OneofDescriptor * d)
```

Возвращает результат Payload с аргументами d, GeneratedCodeInfo::Annotation::NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–992

```
991 Возвращает Payload(d, GeneratedCodeInfo::Annotation::NONE)
```

<a id="sym-1880782"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 994 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(std::tuple<const FieldDescriptor *,GeneratedCodeInfo::Annotation::Semantic> p)
```

AST · строки 994–999

```
998 Возвращает Payload(std::get<0>(p), std::get<1>(p))
```

<a id="sym-1880783"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1000 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(std::tuple<const Descriptor *,GeneratedCodeInfo::Annotation::Semantic> p)
```

AST · строки 1000–1004

```
1003 Возвращает Payload(std::get<0>(p), std::get<1>(p))
```

<a id="sym-1880784"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1005 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(std::tuple<const EnumDescriptor *,GeneratedCodeInfo::Annotation::Semantic> p)
```

AST · строки 1005–1009

```
1008 Возвращает Payload(std::get<0>(p), std::get<1>(p))
```

<a id="sym-1880785"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1010 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(std::tuple<const EnumValueDescriptor *,GeneratedCodeInfo::Annotation::Semantic> p)
```

AST · строки 1010–1015

```
1014 Возвращает Payload(std::get<0>(p), std::get<1>(p))
```

<a id="sym-1880786"></a>

## google::protobuf::compiler::cpp::Formatter::ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1016 · function

```
std::string google::protobuf::compiler::cpp::Formatter::ToString(std::tuple<const OneofDescriptor *,GeneratedCodeInfo::Annotation::Semantic> p)
```

AST · строки 1016–1021

```
1020 Возвращает Payload(std::get<0>(p), std::get<1>(p))
```

<a id="sym-1880787"></a>

## google::protobuf::compiler::cpp::Formatter::Payload

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1024 · function

```
std::string google::protobuf::compiler::cpp::Formatter::Payload(const Descriptor * descriptor,GeneratedCodeInfo::Annotation::Semantic semantic)
```

AST · строки 1024–1035

```
1026 Объявляет — std::vector<int> path;
1027 Вызывает descriptor->GetLocationPath(&path)
1028 Объявляет — GeneratedCodeInfo::Annotation annotation;
1029 Перебор — for (int index : path)
1030   Вызывает annotation.add_path(index)
1032 Вызывает annotation.set_source_file(descriptor->file()->name())
1033 Вызывает annotation.set_semantic(semantic)
1034 Возвращает annotation.SerializeAsString()
```

<a id="sym-1880788"></a>

## google::protobuf::compiler::cpp::FieldComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1039 · function

```
std::string google::protobuf::compiler::cpp::FieldComment(const T * field,const Options & options)
```

AST · строки 1039–1056

```
1040 Если (options.strip_nonfunctional_codegen)
1041   Возвращает std::string(field->name())
1046 Объявляет — DebugStringOptions debug_options;
1047 Записывает в debug_options.elide_group_body значение true
1048 Записывает в debug_options.elide_oneof_body значение true
1050 Перебор — for (absl::string_view chunk : absl::StrSplit(field->DebugStringWithOptions(debug_options), '\n'))
1052   Возвращает std::string(chunk)
1055 Возвращает "<unknown>"
```

<a id="sym-1880789"></a>

## google::protobuf::compiler::cpp::PrintFieldComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1059 · function

```
void google::protobuf::compiler::cpp::PrintFieldComment(const Formatter & format,const T * field,const Options & options)
```

AST · строки 1059–1062

```
1061 Вызывает format("// $1$\n", FieldComment(field, options))
```

<a id="sym-1880790"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1066 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener(io::Printer * p,io::Printer::SourceLocation loc=io::Printer::SourceLocation::current ())
```

AST · строки 1066–1069

```
1069 Инициализирует — : p_(p), loc_(loc)
1069 Пустое тело функции.
```

<a id="sym-1880791"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1071 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener(const Formatter & format,io::Printer::SourceLocation loc=io::Printer::SourceLocation::current ())
```

AST · строки 1071–1074

```
1074 Инициализирует — : NamespaceOpener(format.printer(), loc)
1074 Пустое тело функции.
```

<a id="sym-1880792"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1076 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener(absl::string_view name,const Formatter & format,io::Printer::SourceLocation loc=io::Printer::SourceLocation::current ())
```

AST · строки 1076–1079

```
1079 Инициализирует — : NamespaceOpener(name, format.printer(), loc)
1079 Пустое тело функции.
```

<a id="sym-1880793"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1081 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::NamespaceOpener(absl::string_view name,io::Printer * p,io::Printer::SourceLocation loc=io::Printer::SourceLocation::current ())
```

AST · строки 1081–1086

```
1084 Инициализирует — : NamespaceOpener(p, loc)
1085 Вызывает ChangeTo(name, loc)
```

<a id="sym-1880794"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::~NamespaceOpener

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1088 · function

```
google::protobuf::compiler::cpp::NamespaceOpener::~NamespaceOpener()
```

Передаёт управление ChangeTo с аргументами "", loc_. Сам вызов записан как отдельная инструкция.

AST · строки 1088–1088

```
1088 Вызывает ChangeTo("", loc_)
```

<a id="sym-1880795"></a>

## google::protobuf::compiler::cpp::NamespaceOpener::ChangeTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1090 · prototype

```
void google::protobuf::compiler::cpp::NamespaceOpener::ChangeTo(absl::string_view name,io::Printer::SourceLocation loc=io::Printer::SourceLocation::current ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1085](symbols-1881.md#sym-1880793) · [строка 1088](symbols-1881.md#sym-1880794)

<a id="sym-1880796"></a>

## google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1100 · prototype

```
void google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForString(const FieldDescriptor * field,const Options & options,bool for_parse,absl::string_view parameters,const Formatter & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880797"></a>

## google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1105 · prototype

```
void google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForCord(const FieldDescriptor * field,const Options & options,bool for_parse,absl::string_view parameters,const Formatter & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880798"></a>

## google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1110 · prototype

```
void google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForString(io::Printer * p,const FieldDescriptor * field,const Options & options,bool for_parse,absl::string_view parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880799"></a>

## google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1115 · prototype

```
void google::protobuf::compiler::cpp::GenerateUtf8CheckCodeForCord(io::Printer * p,const FieldDescriptor * field,const Options & options,bool for_parse,absl::string_view parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880800"></a>

## google::protobuf::compiler::cpp::ShouldGenerateExternSpecializations

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1119 · function

```
bool google::protobuf::compiler::cpp::ShouldGenerateExternSpecializations(const Options & options)
```

Возвращает результат применения оператора ! к options.opensource_runtime.

AST · строки 1119–1125

```
1124 Возвращает !options.opensource_runtime
```

<a id="sym-1880801"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1133 · function

```
value_type google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator *()
```

Возвращает результат descriptor->oneof_decl с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1133

```
1133 Возвращает descriptor->oneof_decl(idx)
```

<a id="sym-1880802"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1135 · function

```
bool google::protobuf::compiler::cpp::OneOfRangeImpl::operator ==(const Iterator & a,const Iterator & b)
```

AST · строки 1135–1138

```
1136 Вызывает ABSL_DCHECK(a.descriptor == b.descriptor)
1137 Возвращает a.idx == b.idx
```

<a id="sym-1880803"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1139 · function

```
bool google::protobuf::compiler::cpp::OneOfRangeImpl::operator !=(const Iterator & a,const Iterator & b)
```

AST · строки 1139–1141

```
1140 Возвращает !(a == b)
```

<a id="sym-1880804"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1143 · function

```
Iterator & google::protobuf::compiler::cpp::OneOfRangeImpl::Iterator::operator ++()
```

Границы Ctags · строки 1143–1146

```
1144 Операция — idx++
1145 Возвращает *this
```

<a id="sym-1880805"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1152 · function

```
Iterator google::protobuf::compiler::cpp::OneOfRangeImpl::begin() const
```

AST · строки 1152–1152

```
1152 Возвращает {0, descriptor}
```

<a id="sym-1880806"></a>

## google::protobuf::compiler::cpp::OneOfRangeImpl::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1153 · function

```
Iterator google::protobuf::compiler::cpp::OneOfRangeImpl::end() const
```

AST · строки 1153–1155

```
1154 Возвращает {descriptor->real_oneof_decl_count(), descriptor}
```

<a id="sym-1880807"></a>

## google::protobuf::compiler::cpp::OneOfRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1160 · function

```
OneOfRangeImpl google::protobuf::compiler::cpp::OneOfRange(const Descriptor * desc)
```

AST · строки 1160–1160

```
1160 Возвращает {desc}
```

<a id="sym-1880808"></a>

## google::protobuf::compiler::cpp::StripProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1163 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::StripProto(absl::string_view filename)
```

Комментарий исходника

```
Strips ".proto" or ".protodevel" from the end of a filename.
```

<a id="sym-1880809"></a>

## google::protobuf::compiler::cpp::HasMessageFieldOrExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1165 · prototype

```
bool google::protobuf::compiler::cpp::HasMessageFieldOrExtension(const Descriptor * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880810"></a>

## google::protobuf::compiler::cpp::AnnotatedAccessors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1172 · prototype

```
std::vector<io::Printer::Sub> google::protobuf::compiler::cpp::AnnotatedAccessors(const FieldDescriptor * field,absl::Span<const absl::string_view> prefixes,absl::optional<google::protobuf::io::AnnotationCollector::Semantic> semantic=absl::nullopt)
```

Комментарий исходника

```
Generates a vector of substitutions for use with Printer::WithVars that
contains annotated accessor names for a particular field.

Each substitution will be named `absl::StrCat(prefix, "name")`, and will
be annotated with `field`.
```

<a id="sym-1880811"></a>

## google::protobuf::compiler::cpp::IsFileDescriptorProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1180 · prototype

```
bool google::protobuf::compiler::cpp::IsFileDescriptorProto(const FileDescriptor * file,const Options & options)
```

Комментарий исходника

```
Check whether `file` represents the .proto file FileDescriptorProto and
friends. This file needs special handling because it must be usable during
dynamic initialization.
```

<a id="sym-1880812"></a>

## google::protobuf::compiler::cpp::ShouldGenerateClass

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1185 · prototype

```
bool google::protobuf::compiler::cpp::ShouldGenerateClass(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Determine if we should generate a class for the descriptor.
Some descriptors, like some map entries, are not represented as a generated
class.
```

<a id="sym-1880813"></a>

## google::protobuf::compiler::cpp::HasOnDeserializeTracker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1191 · prototype

```
bool google::protobuf::compiler::cpp::HasOnDeserializeTracker(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Determine if we are going to generate a tracker call for OnDeserialize.
This one is handled specially because we generate the PostLoopHandler for it.
We don't want to generate a handler if it is going to end up empty.
```

<a id="sym-1880814"></a>

## google::protobuf::compiler::cpp::NeedsPostLoopHandler

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1199 · prototype

```
bool google::protobuf::compiler::cpp::NeedsPostLoopHandler(const Descriptor * descriptor,const Options & options)
```

Комментарий исходника

```
Determine if we need a PostLoopHandler function to inject into TcParseTable's
ParseLoop.
If this returns true, the parse table generation will use
`&ClassName::PostLoopHandler` which should be a static function of the right
signature.
```

<a id="sym-1880815"></a>

## google::protobuf::compiler::cpp::GetEmitRepeatedFieldGetterSub

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1204 · function

```
auto google::protobuf::compiler::cpp::GetEmitRepeatedFieldGetterSub(const Options & options,io::Printer * p)
```

AST · строки 1204–1226

```
1206 Возвращает io::Printer::Sub{ "getter", [&options, p] { switch (options.bounds_check_mode) { case BoundsCheckMode::kNoEnforcement: p->Emit(R"cc(_internal_$name_internal$().Get(index))cc"); break; case BoundsCheckMode::kReturnDefaultValue: p->Emit(R"cc(
              $pbi$::CheckedGetOrDefault(_internal_$name_internal$(), index)
            )cc"); break; case BoundsCheckMode::kAbort: p->Emit(R"cc(
              $pbi$::CheckedGetOrAbort(_internal_$name_internal$(), index)
            )cc"); break; } }} .WithSuffix("")
```

<a id="sym-1880816"></a>

## google::protobuf::compiler::cpp::GetEmitRepeatedFieldGetterSub::__anondd1ddfd30202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1208 · function

```
google::protobuf::compiler::cpp::GetEmitRepeatedFieldGetterSub::__anondd1ddfd30202
```

Лямбда AST · строки 1208–1224

```
1208 Захват лямбды — [&options, p]
1209 Выбор ветви — switch (options.bounds_check_mode)
1210   Ветка BoundsCheckMode::kNoEnforcement
1211     Вызывает p->Emit(R"cc(_internal_$name_internal$().Get(index))cc")
1212     Выходит из ближайшего цикла или switch — break;
1213   Ветка BoundsCheckMode::kReturnDefaultValue
1214     Вызывает p->Emit(R"cc(
              $pbi$::CheckedGetOrDefault(_internal_$name_internal$(), index)
            )cc")
1217     Выходит из ближайшего цикла или switch — break;
1218   Ветка BoundsCheckMode::kAbort
1219     Вызывает p->Emit(R"cc(
              $pbi$::CheckedGetOrAbort(_internal_$name_internal$(), index)
            )cc")
1222     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1880817"></a>

## google::protobuf::compiler::cpp::GetEmitRepeatedFieldMutableSub

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1233 · function

```
auto google::protobuf::compiler::cpp::GetEmitRepeatedFieldMutableSub(const Options & options,io::Printer * p,bool use_stringpiecefield=false)
```

AST · строки 1233–1262

```
1236 Возвращает io::Printer::Sub{ "mutable", [&options, p, use_stringpiecefield] { switch (options.bounds_check_mode) { case BoundsCheckMode::kNoEnforcement: case BoundsCheckMode::kReturnDefaultValue: if (use_stringpiecefield) { p->Emit("$field$.Mutable(index)"); } else { p->Emit( R"cc(_internal_mutable_$name_internal$()->Mutable(index))cc"); } break; case BoundsCheckMode::kAbort: if (use_stringpiecefield) { p->Emit("$pbi$::CheckedMutableOrAbort(&$field$, index)"); } else { p->Emit(R"cc(
                $pbi$::CheckedMutableOrAbort(
                    _internal_mutable_$name_internal$(), index)
              )cc"); } break; } }} .WithSuffix("")
```

<a id="sym-1880818"></a>

## google::protobuf::compiler::cpp::GetEmitRepeatedFieldMutableSub::__anondd1ddfd30302

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/helpers.h, строка 1238 · function

```
google::protobuf::compiler::cpp::GetEmitRepeatedFieldMutableSub::__anondd1ddfd30302
```

Лямбда AST · строки 1238–1260

```
1238 Захват лямбды — [&options, p, use_stringpiecefield]
1239 Выбор ветви — switch (options.bounds_check_mode)
1240   Ветка BoundsCheckMode::kNoEnforcement
1241   Ветка BoundsCheckMode::kReturnDefaultValue
1242     Если (use_stringpiecefield)
1243       Вызывает p->Emit("$field$.Mutable(index)")
1244     Иначе
1245       Вызывает p->Emit( R"cc(_internal_mutable_$name_internal$()->Mutable(index))cc")
1248     Выходит из ближайшего цикла или switch — break;
1249   Ветка BoundsCheckMode::kAbort
1250     Если (use_stringpiecefield)
1251       Вызывает p->Emit("$pbi$::CheckedMutableOrAbort(&$field$, index)")
1252     Иначе
1253       Вызывает p->Emit(R"cc(
                $pbi$::CheckedMutableOrAbort(
                    _internal_mutable_$name_internal$(), index)
              )cc")
1258     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1880819"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 37 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const FileDescriptor * d)
```

Комментарий исходника

```
Returns the fully qualified C++ namespace.

For example, if you had:
package foo.bar;
message Baz { message Moo {} }
Then the qualified namespace for Moo would be:
::foo::bar
```

<a id="sym-1880820"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 38 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const Descriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880821"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 39 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const FieldDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880822"></a>

## google::protobuf::compiler::cpp::Namespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 40 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::Namespace(const EnumDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880823"></a>

## google::protobuf::compiler::cpp::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 49 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::ClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Returns the unqualified C++ name.

For example, if you had:
package foo.bar;
message Baz { message Moo {} }
Then the non-qualified version would be:
Baz_Moo
```

<a id="sym-1880824"></a>

## google::protobuf::compiler::cpp::ClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 50 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::ClassName(const EnumDescriptor * enum_descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880825"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 59 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::QualifiedClassName(const Descriptor * d)
```

Комментарий исходника

```
Returns the fully qualified C++ name.

For example, if you had:
package foo.bar;
message Baz { message Moo {} }
Then the qualified ClassName for Moo would be:
::foo::bar::Baz_Moo
```

<a id="sym-1880826"></a>

## google::protobuf::compiler::cpp::QualifiedClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 60 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::QualifiedClassName(const EnumDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880827"></a>

## google::protobuf::compiler::cpp::QualifiedExtensionName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 61 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::QualifiedExtensionName(const FieldDescriptor * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880828"></a>

## google::protobuf::compiler::cpp::FieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 67 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::FieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the (unqualified) name that should be used for this field in C++ code.
The name is coerced to lower-case to emulate proto1 behavior.  People
should be using lowercase-with-underscores style for proto field names
anyway, so normally this just returns field->name().
```

<a id="sym-1880829"></a>

## google::protobuf::compiler::cpp::OneofCaseConstantName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 71 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::OneofCaseConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Requires that this field is in a oneof. Returns the (unqualified) case
constant for this field.
```

<a id="sym-1880830"></a>

## google::protobuf::compiler::cpp::QualifiedOneofCaseConstantName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 73 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::QualifiedOneofCaseConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the quafilied case constant for this field.
```

<a id="sym-1880831"></a>

## google::protobuf::compiler::cpp::EnumValueName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 78 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::EnumValueName(const EnumValueDescriptor * enum_value)
```

Комментарий исходника

```
Get the (unqualified) name that should be used for this enum value in C++
code.
```

<a id="sym-1880832"></a>

## google::protobuf::compiler::cpp::StripProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/cpp/names.h, строка 81 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::cpp::StripProto(absl::string_view filename)
```

Комментарий исходника

```
Strips ".proto" or ".protodevel" from the end of a filename.
```

<a id="sym-1880833"></a>

## google::protobuf::compiler::csharp::GetFileNamespace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 39 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetFileNamespace(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The namespace to use for given file descriptor.
```

<a id="sym-1880834"></a>

## google::protobuf::compiler::csharp::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 46 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetClassName(const Descriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified C# class name.
```

<a id="sym-1880835"></a>

## google::protobuf::compiler::csharp::GetClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 53 · prototype

```
std::string google::protobuf::compiler::csharp::GetClassName(const EnumDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The fully-qualified C# enum class name.
```

<a id="sym-1880836"></a>

## google::protobuf::compiler::csharp::GetReflectionClassUnqualifiedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 62 · prototype

```
std::string google::protobuf::compiler::csharp::GetReflectionClassUnqualifiedName(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Requires:
descriptor != NULL

Returns:
The unqualified name of the C# class that provides access to the file
descriptor. Proto compiler generates
such class for each .proto file processed.
```

<a id="sym-1880837"></a>

## google::protobuf::compiler::csharp::GetExtensionClassUnqualifiedName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 72 · prototype

```
std::string google::protobuf::compiler::csharp::GetExtensionClassUnqualifiedName(const FileDescriptor * descriptor)
```

Комментарий исходника

```
Gets unqualified name of the extension class
Requires:
descriptor != NULL

Returns:
The unqualified name of the generated C# extensions class that provide
access to extensions. Proto compiler generates such class for each
.proto file processed that contains extensions.
```

<a id="sym-1880838"></a>

## google::protobuf::compiler::csharp::GetReflectionClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 82 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetReflectionClassName(const FileDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880839"></a>

## google::protobuf::compiler::csharp::GetOutputFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 98 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::GetOutputFile(const FileDescriptor * descriptor,absl::string_view file_extension,bool generate_directories,absl::string_view base_namespace,std::string * error)
```

Комментарий исходника

```
Generates output file name for given file descriptor. If generate_directories
is true, the output file will be put under directory corresponding to file's
namespace. base_namespace can be used to strip some of the top level
directories. E.g. for file with namespace "Bar.Foo" and base_namespace="Bar",
the resulting file will be put under directory "Foo" (and not "Bar/Foo").

Requires:
descriptor != NULL
error != NULL

Returns:
The file name to use as output file for given file descriptor. In case
of failure, this function will return empty string and error parameter
will contain the error message.
```

<a id="sym-1880840"></a>

## google::protobuf::compiler::csharp::UnderscoresToPascalCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 104 · prototype

```
std::string google::protobuf::compiler::csharp::UnderscoresToPascalCase(absl::string_view input)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880841"></a>

## google::protobuf::compiler::csharp::UnderscoresToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 108 · prototype

```
std::string PROTOC_EXPORT google::protobuf::compiler::csharp::UnderscoresToCamelCase(absl::string_view input,bool cap_next_letter,bool preserve_period)
```

Комментарий исходника

```
Note that we wouldn't normally want to export this (we're not expecting
it to be used outside libprotoc itself) but this exposes it for testing.
```

<a id="sym-1880842"></a>

## google::protobuf::compiler::csharp::UnderscoresToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/csharp/names.h, строка 112 · function

```
std::string google::protobuf::compiler::csharp::UnderscoresToCamelCase(absl::string_view input,bool cap_next_letter)
```

Возвращает результат UnderscoresToCamelCase с аргументами input, cap_next_letter, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает UnderscoresToCamelCase(input, cap_next_letter, false)
```

<a id="sym-1880843"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 61 · prototype

```
google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase(SourceTree * source_tree)
```

Вхождение вызова · строки 61–61

```
61 В теле другой функции вызывается SourceTreeDescriptorDatabase(SourceTree* source_tree). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1880844"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 65 · prototype

```
google::protobuf::compiler::SourceTreeDescriptorDatabase::SourceTreeDescriptorDatabase(SourceTree * source_tree,DescriptorDatabase * fallback_database)
```

Комментарий исходника

```
If non-NULL, fallback_database will be checked if a file doesn't exist in
the specified source_tree.
```

<a id="sym-1880845"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::RecordErrorsTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 73 · function

```
void google::protobuf::compiler::SourceTreeDescriptorDatabase::RecordErrorsTo(MultiFileErrorCollector * error_collector)
```

Выполняет присваивание error_collector_ из error_collector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–75

```
74 Записывает в error_collector_ значение error_collector
```

<a id="sym-1880846"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::GetValidationErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 81 · function

```
DescriptorPool::ErrorCollector * google::protobuf::compiler::SourceTreeDescriptorDatabase::GetValidationErrorCollector()
```

AST · строки 81–84

```
82 Записывает в using_validation_error_collector_ значение true
83 Возвращает &validation_error_collector_
```

<a id="sym-1880847"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 87 · prototype

```
bool google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileByName(const std::string & filename,FileDescriptorProto * output)
```

Комментарий исходника

```
implements DescriptorDatabase -----------------------------------
```

<a id="sym-1880848"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 89 · prototype

```
bool google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingSymbol(const std::string & symbol_name,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880849"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 91 · prototype

```
bool google::protobuf::compiler::SourceTreeDescriptorDatabase::FindFileContainingExtension(const std::string & containing_type,int field_number,FileDescriptorProto * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880850"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::ValidationErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 105 · prototype

```
google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::ValidationErrorCollector(SourceTreeDescriptorDatabase * owner)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается ValidationErrorCollector(SourceTreeDescriptorDatabase* owner). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1880851"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::RecordError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 109 · prototype

```
void google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::RecordError(absl::string_view filename,absl::string_view element_name,const Message * descriptor,ErrorLocation location,absl::string_view message)
```

Комментарий исходника

```
implements ErrorCollector ---------------------------------------
```

<a id="sym-1880852"></a>

## google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::RecordWarning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 113 · prototype

```
void google::protobuf::compiler::SourceTreeDescriptorDatabase::ValidationErrorCollector::RecordWarning(absl::string_view filename,absl::string_view element_name,const Message * descriptor,ErrorLocation location,absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880853"></a>

## google::protobuf::compiler::Importer::Importer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 138 · prototype

```
google::protobuf::compiler::Importer::Importer(SourceTree * source_tree,MultiFileErrorCollector * error_collector)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Importer(SourceTree* source_tree, MultiFileErrorCollector* error_collector). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1880854"></a>

## google::protobuf::compiler::Importer::Importer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 139 · prototype

```
google::protobuf::compiler::Importer::Importer(const Importer &)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880855"></a>

## google::protobuf::compiler::Importer::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 140 · prototype

```
Importer & google::protobuf::compiler::Importer::operator =(const Importer &)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880856"></a>

## google::protobuf::compiler::Importer::~Importer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 141 · prototype

```
google::protobuf::compiler::Importer::~Importer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880857"></a>

## google::protobuf::compiler::Importer::Import

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 156 · prototype

```
const FileDescriptor * google::protobuf::compiler::Importer::Import(const std::string & filename)
```

Комментарий исходника

```
Import the given file and build a FileDescriptor representing it.  If
the file is already in the DescriptorPool, the existing FileDescriptor
will be returned.  The FileDescriptor is property of the DescriptorPool,
and will remain valid until it is destroyed.  If any errors occur, they
will be reported using the error collector and Import() will return NULL.

A particular Importer object will only report errors for a particular
file once.  All future attempts to import the same file will return NULL
without reporting any errors.  The idea is that you might want to import
a lot of files without seeing the same errors over and over again.  If
you want to see errors for the same files repeatedly, you can use a
separate Importer object to import each one (but use the same
DescriptorPool so that they can be cross-linked).
```

<a id="sym-1880858"></a>

## google::protobuf::compiler::Importer::pool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 160 · function

```
const DescriptorPool * google::protobuf::compiler::Importer::pool() const
```

Применяет унарный оператор & к pool_ и возвращает результат.

AST · строки 160–160

```
160 Возвращает &pool_
```

<a id="sym-1880859"></a>

## google::protobuf::compiler::Importer::AddDirectInputFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 162 · prototype

```
void google::protobuf::compiler::Importer::AddDirectInputFile(absl::string_view file_name,bool unused_import_is_error=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 170](symbols-1881.md#sym-1880861)

<a id="sym-1880860"></a>

## google::protobuf::compiler::Importer::ClearDirectInputFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 164 · prototype

```
void google::protobuf::compiler::Importer::ClearDirectInputFiles()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 173](symbols-1881.md#sym-1880862)

<a id="sym-1880861"></a>

## google::protobuf::compiler::Importer::AddUnusedImportTrackFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 168 · function

```
ABSL_DEPRECATED ("Use AddDirectInputFile")void google::protobuf::compiler::Importer::AddUnusedImportTrackFile(absl::string_view file_name,bool is_error=false)
```

Передаёт управление AddDirectInputFile с аргументами file_name, is_error. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает AddDirectInputFile(file_name, is_error)
```

<a id="sym-1880862"></a>

## google::protobuf::compiler::Importer::ClearUnusedImportTrackFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 173 · function

```
ABSL_DEPRECATED ("Use AddDirectInputFile")void google::protobuf::compiler::Importer::ClearUnusedImportTrackFiles()
```

Передаёт управление ClearDirectInputFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает ClearDirectInputFiles()
```

<a id="sym-1880863"></a>

## google::protobuf::compiler::MultiFileErrorCollector::MultiFileErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 186 · function

```
google::protobuf::compiler::MultiFileErrorCollector::MultiFileErrorCollector()
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1880864"></a>

## google::protobuf::compiler::MultiFileErrorCollector::MultiFileErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 187 · prototype

```
google::protobuf::compiler::MultiFileErrorCollector::MultiFileErrorCollector(const MultiFileErrorCollector &)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880865"></a>

## google::protobuf::compiler::MultiFileErrorCollector::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 188 · prototype

```
MultiFileErrorCollector & google::protobuf::compiler::MultiFileErrorCollector::operator =(const MultiFileErrorCollector &)
```

Явное объявление · строки 188–188

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880866"></a>

## google::protobuf::compiler::MultiFileErrorCollector::~MultiFileErrorCollector

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 189 · prototype

```
google::protobuf::compiler::MultiFileErrorCollector::~MultiFileErrorCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880867"></a>

## google::protobuf::compiler::MultiFileErrorCollector::RecordError

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 193 · prototype

```
void google::protobuf::compiler::MultiFileErrorCollector::RecordError(absl::string_view filename,int line,int column,absl::string_view message)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1880868"></a>

## google::protobuf::compiler::MultiFileErrorCollector::RecordWarning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 196 · function

```
void google::protobuf::compiler::MultiFileErrorCollector::RecordWarning(absl::string_view filename,int line,int column,absl::string_view message)
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-1880869"></a>

## google::protobuf::compiler::SourceTree::SourceTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 208 · function

```
google::protobuf::compiler::SourceTree::SourceTree()
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1880870"></a>

## google::protobuf::compiler::SourceTree::SourceTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 209 · prototype

```
google::protobuf::compiler::SourceTree::SourceTree(const SourceTree &)
```

Явное объявление · строки 209–209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880871"></a>

## google::protobuf::compiler::SourceTree::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 210 · prototype

```
SourceTree & google::protobuf::compiler::SourceTree::operator =(const SourceTree &)
```

Явное объявление · строки 210–210

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880872"></a>

## google::protobuf::compiler::SourceTree::~SourceTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 211 · prototype

```
google::protobuf::compiler::SourceTree::~SourceTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880873"></a>

## google::protobuf::compiler::SourceTree::Open

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 217 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::SourceTree::Open(absl::string_view filename)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1880874"></a>

## google::protobuf::compiler::SourceTree::GetLastErrorMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 224 · prototype

```
std::string google::protobuf::compiler::SourceTree::GetLastErrorMessage()
```

Комментарий исходника

```
If Open() returns NULL, calling this method immediately will return an
description of the error.
Subclasses should implement this method and return a meaningful value for
better error reporting.
TODO: change this to a pure virtual function.
```

<a id="sym-1880875"></a>

## google::protobuf::compiler::DiskSourceTree::DiskSourceTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 232 · prototype

```
google::protobuf::compiler::DiskSourceTree::DiskSourceTree()
```

Вхождение вызова · строки 232–232

```
232 В теле другой функции вызывается DiskSourceTree(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1880876"></a>

## google::protobuf::compiler::DiskSourceTree::DiskSourceTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 233 · prototype

```
google::protobuf::compiler::DiskSourceTree::DiskSourceTree(const DiskSourceTree &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880877"></a>

## google::protobuf::compiler::DiskSourceTree::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 234 · prototype

```
DiskSourceTree & google::protobuf::compiler::DiskSourceTree::operator =(const DiskSourceTree &)
```

Явное объявление · строки 234–234

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880878"></a>

## google::protobuf::compiler::DiskSourceTree::MapPath

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 253 · prototype

```
void google::protobuf::compiler::DiskSourceTree::MapPath(absl::string_view virtual_path,absl::string_view disk_path)
```

Комментарий исходника

```
Map a path on disk to a location in the SourceTree.  The path may be
either a file or a directory.  If it is a directory, the entire tree
under it will be mapped to the given virtual location.  To map a directory
to the root of the source tree, pass an empty string for virtual_path.

If multiple mapped paths apply when opening a file, they will be searched
in order.  For example, if you do:
MapPath("bar", "foo/bar");
MapPath("", "baz");
and then you do:
Open("bar/qux");
the DiskSourceTree will first try to open foo/bar/qux, then baz/bar/qux,
returning the first one that opens successfully.

disk_path may be an absolute path or relative to the current directory,
just like a path you'd pass to open().
```

<a id="sym-1880879"></a>

## google::protobuf::compiler::DiskSourceTree::DiskFileToVirtualFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 283 · prototype

```
DiskFileToVirtualFileResult google::protobuf::compiler::DiskSourceTree::DiskFileToVirtualFile(absl::string_view disk_file,std::string * virtual_file,std::string * shadowing_disk_file)
```

Комментарий исходника

```
Given a path to a file on disk, find a virtual path mapping to that
file.  The first mapping created with MapPath() whose disk_path contains
the filename is used.  However, that virtual path may not actually be
usable to open the given file.  Possible return values are:
* SUCCESS: The mapping was found.  *virtual_file is filled in so that
calling Open(*virtual_file) will open the file named by disk_file.
* SHADOWED: A mapping was found, but using Open() to open this virtual
path will end up returning some different file.  This is because some
other mapping with a higher precedence also matches this virtual path
and maps it to a different file that exists on disk.  *virtual_file
is filled in as it would be in the SUCCESS case.  *shadowing_disk_file
is filled in with the disk path of the file which would be opened if
you were to call Open(*virtual_file).
* CANNOT_OPEN: The mapping was found and was not shadowed, but the
file specified cannot be opened.  When this value is returned,
errno will indicate the reason the file cannot be opened.  *virtual_file
will be set to the virtual path as in the SUCCESS case, even though
it is not useful.
* NO_MAPPING: Indicates that no mapping was found which contains this
file.
```

<a id="sym-1880880"></a>

## google::protobuf::compiler::DiskSourceTree::VirtualFileToDiskFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 290 · prototype

```
bool google::protobuf::compiler::DiskSourceTree::VirtualFileToDiskFile(absl::string_view virtual_file,std::string * disk_file)
```

Комментарий исходника

```
Given a virtual path, find the path to the file on disk.
Return true and update disk_file with the on-disk path if the file exists.
Return false and leave disk_file untouched if the file doesn't exist.
```

<a id="sym-1880881"></a>

## google::protobuf::compiler::DiskSourceTree::Open

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 294 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::DiskSourceTree::Open(absl::string_view filename)
```

Комментарий исходника

```
implements SourceTree -------------------------------------------
```

<a id="sym-1880882"></a>

## google::protobuf::compiler::DiskSourceTree::GetLastErrorMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 296 · prototype

```
std::string google::protobuf::compiler::DiskSourceTree::GetLastErrorMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880883"></a>

## google::protobuf::compiler::DiskSourceTree::Mapping::Mapping

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 303 · function

```
google::protobuf::compiler::DiskSourceTree::Mapping::Mapping(std::string virtual_path_param,std::string disk_path_param)
```

AST · строки 303–305

```
304 Инициализирует — : virtual_path(std::move(virtual_path_param)), disk_path(std::move(disk_path_param))
305 Пустое тело функции.
```

<a id="sym-1880884"></a>

## google::protobuf::compiler::DiskSourceTree::OpenVirtualFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 312 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::DiskSourceTree::OpenVirtualFile(absl::string_view virtual_file,std::string * disk_file)
```

Комментарий исходника

```
Like Open(), but returns the on-disk path in disk_file if disk_file is
non-NULL and the file could be successfully opened.
```

<a id="sym-1880885"></a>

## google::protobuf::compiler::DiskSourceTree::OpenDiskFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/importer.h, строка 316 · prototype

```
io::ZeroCopyInputStream * google::protobuf::compiler::DiskSourceTree::OpenDiskFile(absl::string_view filename)
```

Комментарий исходника

```
Like Open() but given the actual on-disk path.
```

<a id="sym-1880886"></a>

## google::protobuf::compiler::java::Context::Context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 45 · prototype

```
google::protobuf::compiler::java::Context::Context(const FileDescriptor * file,const Options & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880887"></a>

## google::protobuf::compiler::java::Context::Context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 46 · prototype

```
google::protobuf::compiler::java::Context::Context(const Context &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880888"></a>

## google::protobuf::compiler::java::Context::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 47 · prototype

```
Context & google::protobuf::compiler::java::Context::operator =(const Context &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880889"></a>

## google::protobuf::compiler::java::Context::~Context

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 48 · prototype

```
google::protobuf::compiler::java::Context::~Context()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880890"></a>

## google::protobuf::compiler::java::Context::GetNameResolver

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 52 · prototype

```
ClassNameResolver * google::protobuf::compiler::java::Context::GetNameResolver() const
```

Комментарий исходника

```
Get the name resolver associated with this context. The resolver
can be used to map descriptors to Java class names.
```

<a id="sym-1880891"></a>

## google::protobuf::compiler::java::Context::GetFieldGeneratorInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 55 · prototype

```
const FieldGeneratorInfo * google::protobuf::compiler::java::Context::GetFieldGeneratorInfo(const FieldDescriptor * field) const
```

Комментарий исходника

```
Get the FieldGeneratorInfo for a given field.
```

<a id="sym-1880892"></a>

## google::protobuf::compiler::java::Context::GetOneofGeneratorInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 59 · prototype

```
const OneofGeneratorInfo * google::protobuf::compiler::java::Context::GetOneofGeneratorInfo(const OneofDescriptor * oneof) const
```

Комментарий исходника

```
Get the OneofGeneratorInfo for a given oneof.
```

<a id="sym-1880893"></a>

## google::protobuf::compiler::java::Context::options

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 62 · function

```
const Options & google::protobuf::compiler::java::Context::options() const
```

Границы Ctags · строки 62–62

```
62 Возвращает options_
```

<a id="sym-1880894"></a>

## google::protobuf::compiler::java::Context::EnforceLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 67 · function

```
bool google::protobuf::compiler::java::Context::EnforceLite() const
```

AST · строки 67–67

```
67 Возвращает options_.enforce_lite
```

<a id="sym-1880895"></a>

## google::protobuf::compiler::java::Context::HasGeneratedMethods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 71 · prototype

```
bool google::protobuf::compiler::java::Context::HasGeneratedMethods(const Descriptor * descriptor) const
```

Комментарий исходника

```
Does this message class have generated parsing, serialization, and other
standard methods for which reflection-based fallback implementations exist?
```

<a id="sym-1880896"></a>

## google::protobuf::compiler::java::Context::InitializeFieldGeneratorInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 74 · prototype

```
void google::protobuf::compiler::java::Context::InitializeFieldGeneratorInfo(const FileDescriptor * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880897"></a>

## google::protobuf::compiler::java::Context::InitializeFieldGeneratorInfoForMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 75 · prototype

```
void google::protobuf::compiler::java::Context::InitializeFieldGeneratorInfoForMessage(const Descriptor * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880898"></a>

## google::protobuf::compiler::java::Context::InitializeFieldGeneratorInfoForFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 76 · prototype

```
void google::protobuf::compiler::java::Context::InitializeFieldGeneratorInfoForFields(const std::vector<const FieldDescriptor * > & fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880899"></a>

## google::protobuf::compiler::java::MaybePrintGeneratedAnnotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/context.h, строка 88 · function

```
void google::protobuf::compiler::java::MaybePrintGeneratedAnnotation(Context * context,io::Printer * printer,Descriptor * descriptor,bool immutable,const std::string & suffix="")
```

AST · строки 88–98

```
91 Если (IsOwnFile(descriptor, immutable))
92   Вызывает PrintGeneratedAnnotation(printer, '$', context->options().annotate_code ? AnnotationFileName(descriptor, suffix) : "", context->options())
```

<a id="sym-1880900"></a>

## google::protobuf::compiler::java::WriteMessageDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 49 · prototype

```
void google::protobuf::compiler::java::WriteMessageDocComment(io::Printer * printer,const Descriptor * message,Options options,bool kdoc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880901"></a>

## google::protobuf::compiler::java::WriteFieldDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 51 · prototype

```
void google::protobuf::compiler::java::WriteFieldDocComment(io::Printer * printer,const FieldDescriptor * field,Options options,bool kdoc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880902"></a>

## google::protobuf::compiler::java::WriteFieldAccessorDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 53 · prototype

```
void google::protobuf::compiler::java::WriteFieldAccessorDocComment(io::Printer * printer,const FieldDescriptor * field,FieldAccessorType type,Options options,bool builder=false,bool kdoc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880903"></a>

## google::protobuf::compiler::java::WriteFieldEnumValueAccessorDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 57 · prototype

```
void google::protobuf::compiler::java::WriteFieldEnumValueAccessorDocComment(io::Printer * printer,const FieldDescriptor * field,FieldAccessorType type,Options options,bool builder=false,bool kdoc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880904"></a>

## google::protobuf::compiler::java::WriteFieldStringBytesAccessorDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 60 · prototype

```
void google::protobuf::compiler::java::WriteFieldStringBytesAccessorDocComment(io::Printer * printer,const FieldDescriptor * field,FieldAccessorType type,Options options,bool builder=false,bool kdoc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880905"></a>

## google::protobuf::compiler::java::WriteEnumDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 63 · prototype

```
void google::protobuf::compiler::java::WriteEnumDocComment(io::Printer * printer,const EnumDescriptor * enum_,Options options,bool kdoc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880906"></a>

## google::protobuf::compiler::java::WriteEnumValueDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 65 · prototype

```
void google::protobuf::compiler::java::WriteEnumValueDocComment(io::Printer * printer,const EnumValueDescriptor * value,Options options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880907"></a>

## google::protobuf::compiler::java::WriteServiceDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 68 · prototype

```
void google::protobuf::compiler::java::WriteServiceDocComment(io::Printer * printer,const ServiceDescriptor * service,Options options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880908"></a>

## google::protobuf::compiler::java::WriteMethodDocComment

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 70 · prototype

```
void google::protobuf::compiler::java::WriteMethodDocComment(io::Printer * printer,const MethodDescriptor * method,Options options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880909"></a>

## google::protobuf::compiler::java::EscapeJavadoc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/doc_comment.h, строка 75 · prototype

```
PROTOC_EXPORT std::string google::protobuf::compiler::java::EscapeJavadoc(absl::string_view input)
```

Комментарий исходника

```
Exposed for testing only.
Also called by proto1-Java code generator.
```

<a id="sym-1880910"></a>

## google::protobuf::compiler::java::JavaGenerator::JavaGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 40 · prototype

```
google::protobuf::compiler::java::JavaGenerator::JavaGenerator()
```

Вхождение вызова · строки 40–40

```
40 В теле другой функции вызывается JavaGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1880911"></a>

## google::protobuf::compiler::java::JavaGenerator::JavaGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 41 · prototype

```
google::protobuf::compiler::java::JavaGenerator::JavaGenerator(const JavaGenerator &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1880912"></a>

## google::protobuf::compiler::java::JavaGenerator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 42 · prototype

```
JavaGenerator & google::protobuf::compiler::java::JavaGenerator::operator =(const JavaGenerator &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1880913"></a>

## google::protobuf::compiler::java::JavaGenerator::Generate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 46 · prototype

```
bool google::protobuf::compiler::java::JavaGenerator::Generate(const FileDescriptor * file,const std::string & parameter,GeneratorContext * context,std::string * error) const
```

Комментарий исходника

```
implements CodeGenerator ----------------------------------------
```

<a id="sym-1880914"></a>

## google::protobuf::compiler::java::JavaGenerator::GetSupportedFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 49 · prototype

```
uint64_t google::protobuf::compiler::java::JavaGenerator::GetSupportedFeatures() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1880915"></a>

## google::protobuf::compiler::java::JavaGenerator::GetMinimumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 51 · function

```
Edition google::protobuf::compiler::java::JavaGenerator::GetMinimumEdition() const
```

AST · строки 51–51

```
51 Возвращает Edition::EDITION_PROTO2
```

<a id="sym-1880916"></a>

## google::protobuf::compiler::java::JavaGenerator::GetMaximumEdition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 52 · function

```
Edition google::protobuf::compiler::java::JavaGenerator::GetMaximumEdition() const
```

AST · строки 52–52

```
52 Возвращает Edition::EDITION_2023
```

<a id="sym-1880917"></a>

## google::protobuf::compiler::java::JavaGenerator::GetFeatureExtensions

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 54 · function

```
std::vector<const FieldDescriptor * > google::protobuf::compiler::java::JavaGenerator::GetFeatureExtensions() const
```

AST · строки 54–56

```
55 Возвращает {GetExtensionReflection(pb::java)}
```

<a id="sym-1880918"></a>

## google::protobuf::compiler::java::JavaGenerator::set_opensource_runtime

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/generator.h, строка 58 · function

```
void google::protobuf::compiler::java::JavaGenerator::set_opensource_runtime(bool opensource)
```

Выполняет присваивание opensource_runtime_ из opensource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–60

```
59 Записывает в opensource_runtime_ значение opensource
```

<a id="sym-1880919"></a>

## google::protobuf::compiler::java::IsForbiddenKotlin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 41 · prototype

```
bool google::protobuf::compiler::java::IsForbiddenKotlin(absl::string_view field_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880920"></a>

## google::protobuf::compiler::java::PrintGeneratedAnnotation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 51 · prototype

```
void google::protobuf::compiler::java::PrintGeneratedAnnotation(io::Printer * printer,char delimiter='$',absl::string_view annotation_file="",Options options={})
```

Комментарий исходника

```
If annotation_file is non-empty, prints a javax.annotation.Generated
annotation to the given Printer. annotation_file will be referenced in the
annotation's comments field. delimiter should be the Printer's delimiter
character. annotation_file will be included verbatim into a Java literal
string, so it should not contain quotes or invalid Java escape sequences;
however, these are unlikely to appear in practice, as the value of
annotation_file should be generated from the filename of the source file
being annotated (which in turn must be a Java identifier plus ".java").
```

<a id="sym-1880921"></a>

## google::protobuf::compiler::java::PrintEnumVerifierLogic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 57 · prototype

```
void google::protobuf::compiler::java::PrintEnumVerifierLogic(io::Printer * printer,const FieldDescriptor * descriptor,const absl::flat_hash_map<absl::string_view,std::string> & variables,absl::string_view var_name,absl::string_view terminating_string,bool enforce_lite)
```

Комментарий исходника

```
If a GeneratedMessageLite contains non-lite enums, then its verifier
must be instantiated inline, rather than retrieved from the enum class.
```

<a id="sym-1880922"></a>

## google::protobuf::compiler::java::PrintGencodeVersionValidator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 65 · prototype

```
void google::protobuf::compiler::java::PrintGencodeVersionValidator(io::Printer * printer,bool oss_runtime,absl::string_view java_class_name)
```

Комментарий исходника

```
Prints the Protobuf Java Version validator checking that the runtime and
gencode versions are compatible.
```

<a id="sym-1880923"></a>

## google::protobuf::compiler::java::ToCamelCase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 70 · prototype

```
std::string google::protobuf::compiler::java::ToCamelCase(absl::string_view input,bool lower_first)
```

Комментарий исходника

```
Converts a name to camel-case. If cap_first_letter is true, capitalize the
first letter.
```

<a id="sym-1880924"></a>

## google::protobuf::compiler::java::CamelCaseFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 74 · prototype

```
std::string google::protobuf::compiler::java::CamelCaseFieldName(const FieldDescriptor * field)
```

Комментарий исходника

```
Similar to UnderscoresToCamelCase, but guarantees that the result is a
complete Java identifier by adding a _ if needed.
```

<a id="sym-1880925"></a>

## google::protobuf::compiler::java::UniqueFileScopeIdentifier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 79 · prototype

```
std::string google::protobuf::compiler::java::UniqueFileScopeIdentifier(const Descriptor * descriptor)
```

Комментарий исходника

```
Get an identifier that uniquely identifies this type within the file.
This is used to declare static variables related to this type at the
outermost file scope.
```

<a id="sym-1880926"></a>

## google::protobuf::compiler::java::FileClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 84 · prototype

```
std::string google::protobuf::compiler::java::FileClassName(const FileDescriptor * file,bool immutable)
```

Комментарий исходника

```
Gets the unqualified class name for the file.  For each .proto file, there
will be one Java class containing all the immutable messages and another
Java class containing all the mutable messages.
```

<a id="sym-1880927"></a>

## google::protobuf::compiler::java::FileJavaPackage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 87 · prototype

```
std::string google::protobuf::compiler::java::FileJavaPackage(const FileDescriptor * file,bool immutable,Options options={})
```

Комментарий исходника

```
Returns the file's Java package name.
```

<a id="sym-1880928"></a>

## google::protobuf::compiler::java::JavaPackageToDir

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 91 · prototype

```
std::string google::protobuf::compiler::java::JavaPackageToDir(std::string package_name)
```

Комментарий исходника

```
Returns output directory for the given package name.
```

<a id="sym-1880929"></a>

## google::protobuf::compiler::java::EscapeKotlinKeywords

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 94 · prototype

```
std::string google::protobuf::compiler::java::EscapeKotlinKeywords(std::string name)
```

Комментарий исходника

```
Returns the name with Kotlin keywords enclosed in backticks
```

<a id="sym-1880930"></a>

## google::protobuf::compiler::java::ExtraMessageInterfaces

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 98 · prototype

```
std::string google::protobuf::compiler::java::ExtraMessageInterfaces(const Descriptor * descriptor)
```

Комментарий исходника

```
Comma-separate list of option-specified interfaces implemented by the
Message, to follow the "implements" declaration of the Message definition.
```

<a id="sym-1880931"></a>

## google::protobuf::compiler::java::ExtraMutableMessageInterfaces

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 102 · prototype

```
std::string google::protobuf::compiler::java::ExtraMutableMessageInterfaces(const Descriptor * descriptor)
```

Комментарий исходника

```
Comma-separate list of option-specified interfaces implemented by the
MutableMessage, to follow the "implements" declaration of the MutableMessage
definition.
```

<a id="sym-1880932"></a>

## google::protobuf::compiler::java::ExtraBuilderInterfaces

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 105 · prototype

```
std::string google::protobuf::compiler::java::ExtraBuilderInterfaces(const Descriptor * descriptor)
```

Комментарий исходника

```
Comma-separate list of option-specified interfaces implemented by the
Builder, to follow the "implements" declaration of the Builder definition.
```

<a id="sym-1880933"></a>

## google::protobuf::compiler::java::ExtraMessageOrBuilderInterfaces

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 109 · prototype

```
std::string google::protobuf::compiler::java::ExtraMessageOrBuilderInterfaces(const Descriptor * descriptor)
```

Комментарий исходника

```
Comma-separate list of option-specified interfaces extended by the
MessageOrBuilder, to follow the "extends" declaration of the
MessageOrBuilder definition.
```

<a id="sym-1880934"></a>

## google::protobuf::compiler::java::ShortMutableJavaClassName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 113 · function

```
std::string google::protobuf::compiler::java::ShortMutableJavaClassName(const Descriptor * descriptor)
```

AST · строки 113–115

```
114 Возвращает std::string(descriptor->name())
```

<a id="sym-1880935"></a>

## google::protobuf::compiler::java::IsDescriptorProto

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 120 · function

```
bool google::protobuf::compiler::java::IsDescriptorProto(const Descriptor * descriptor)
```

AST · строки 120–123

```
121 Возвращает descriptor->file()->name() == "net/proto2/proto/descriptor.proto" || descriptor->file()->name() == "google/protobuf/descriptor.proto"
```

<a id="sym-1880936"></a>

## google::protobuf::compiler::java::GetOneofStoredType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 127 · prototype

```
std::string google::protobuf::compiler::java::GetOneofStoredType(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the stored type string used by the experimental runtime for oneof
fields.
```

<a id="sym-1880937"></a>

## google::protobuf::compiler::java::GetProto1EnumRepresentation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 137 · function

```
Proto1EnumRepresentation google::protobuf::compiler::java::GetProto1EnumRepresentation(const EnumDescriptor * descriptor)
```

AST · строки 137–143

```
139 Если (descriptor->containing_type() != nullptr)
140   Возвращает Proto1EnumRepresentation::kEnum
142 Возвращает Proto1EnumRepresentation::kInteger
```

<a id="sym-1880938"></a>

## google::protobuf::compiler::java::MultipleJavaFiles

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 146 · function

```
bool google::protobuf::compiler::java::MultipleJavaFiles(const FileDescriptor * descriptor,bool immutable)
```

AST · строки 146–150

```
148 Операция — (void)immutable
149 Возвращает descriptor->options().java_multiple_files()
```

<a id="sym-1880939"></a>

## google::protobuf::compiler::java::IsOwnFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 156 · function

```
bool google::protobuf::compiler::java::IsOwnFile(const Descriptor * descriptor,bool immutable)
```

AST · строки 156–159

```
157 Возвращает descriptor->containing_type() == nullptr && MultipleJavaFiles(descriptor->file(), immutable)
```

<a id="sym-1880940"></a>

## google::protobuf::compiler::java::IsOwnFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 162 · function

```
bool google::protobuf::compiler::java::IsOwnFile(const ServiceDescriptor * descriptor,bool immutable)
```

AST · строки 162–164

```
163 Возвращает MultipleJavaFiles(descriptor->file(), immutable)
```

<a id="sym-1880941"></a>

## google::protobuf::compiler::java::AnnotationFileName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 171 · function

```
std::string google::protobuf::compiler::java::AnnotationFileName(const Descriptor * descriptor,absl::string_view suffix)
```

AST · строки 171–174

```
173 Возвращает absl::StrCat(descriptor->name(), suffix, ".java.pb.meta")
```

<a id="sym-1880942"></a>

## google::protobuf::compiler::java::FieldConstantName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 178 · prototype

```
std::string google::protobuf::compiler::java::FieldConstantName(const FieldDescriptor * field)
```

Комментарий исходника

```
Get the unqualified name that should be used for a field's field
number constant.
```

<a id="sym-1880943"></a>

## google::protobuf::compiler::java::GetType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 183 · prototype

```
FieldDescriptor::Type google::protobuf::compiler::java::GetType(const FieldDescriptor * field)
```

Комментарий исходника

```
Returns the type of the FieldDescriptor.
This does nothing interesting for the open source release, but is used for
hacks that improve compatibility with version 1 protocol buffers at Google.
```

<a id="sym-1880944"></a>

## google::protobuf::compiler::java::GetJavaType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 197 · prototype

```
JavaType google::protobuf::compiler::java::GetJavaType(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880945"></a>

## google::protobuf::compiler::java::PrimitiveTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 199 · prototype

```
absl::string_view google::protobuf::compiler::java::PrimitiveTypeName(JavaType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880946"></a>

## google::protobuf::compiler::java::BoxedPrimitiveTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 204 · prototype

```
absl::string_view google::protobuf::compiler::java::BoxedPrimitiveTypeName(JavaType type)
```

Комментарий исходника

```
Get the fully-qualified class name for a boxed primitive type, e.g.
"java.lang.Integer" for JAVATYPE_INT.  Returns NULL for enum and message
types.
```

<a id="sym-1880947"></a>

## google::protobuf::compiler::java::KotlinTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 208 · prototype

```
absl::string_view google::protobuf::compiler::java::KotlinTypeName(JavaType type)
```

Комментарий исходника

```
Kotlin source does not distinguish between primitives and non-primitives,
but does use Kotlin-specific qualified types for them.
```

<a id="sym-1880948"></a>

## google::protobuf::compiler::java::FieldTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 213 · prototype

```
absl::string_view google::protobuf::compiler::java::FieldTypeName(const FieldDescriptor::Type field_type)
```

Комментарий исходника

```
Get the name of the java enum constant representing this type. E.g.,
"INT32" for FieldDescriptor::TYPE_INT32. The enum constant's full
name is "com.google.protobuf.WireFormat.FieldType.INT32".
```

<a id="sym-1880949"></a>

## google::protobuf::compiler::java::DefaultValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 216 · prototype

```
std::string google::protobuf::compiler::java::DefaultValue(const FieldDescriptor * field,bool immutable,ClassNameResolver * name_resolver,Options options={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 222](symbols-1881.md#sym-1880950)

<a id="sym-1880950"></a>

## google::protobuf::compiler::java::ImmutableDefaultValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 219 · function

```
std::string google::protobuf::compiler::java::ImmutableDefaultValue(const FieldDescriptor * field,ClassNameResolver * name_resolver,Options options={})
```

Возвращает результат DefaultValue с аргументами field, true, name_resolver, options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–223

```
222 Возвращает DefaultValue(field, true, name_resolver, options)
```

<a id="sym-1880951"></a>

## google::protobuf::compiler::java::IsDefaultValueJavaDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 224 · prototype

```
bool google::protobuf::compiler::java::IsDefaultValueJavaDefault(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880952"></a>

## google::protobuf::compiler::java::IsByteStringWithCustomDefaultValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 225 · prototype

```
bool google::protobuf::compiler::java::IsByteStringWithCustomDefaultValue(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880953"></a>

## google::protobuf::compiler::java::HasDescriptorMethods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 228 · function

```
bool google::protobuf::compiler::java::HasDescriptorMethods(const Descriptor *,bool enforce_lite)
```

Возвращает результат применения оператора ! к enforce_lite.

AST · строки 228–231

```
230 Возвращает !enforce_lite
```

<a id="sym-1880954"></a>

## google::protobuf::compiler::java::HasDescriptorMethods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 232 · function

```
bool google::protobuf::compiler::java::HasDescriptorMethods(const EnumDescriptor *,bool enforce_lite)
```

Возвращает результат применения оператора ! к enforce_lite.

AST · строки 232–235

```
234 Возвращает !enforce_lite
```

<a id="sym-1880955"></a>

## google::protobuf::compiler::java::HasDescriptorMethods

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 236 · function

```
bool google::protobuf::compiler::java::HasDescriptorMethods(const FileDescriptor *,bool enforce_lite)
```

Возвращает результат применения оператора ! к enforce_lite.

AST · строки 236–239

```
238 Возвращает !enforce_lite
```

<a id="sym-1880956"></a>

## google::protobuf::compiler::java::HasGenericServices

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 242 · function

```
bool google::protobuf::compiler::java::HasGenericServices(const FileDescriptor * file,bool enforce_lite)
```

AST · строки 242–246

```
243 Возвращает file->service_count() > 0 && HasDescriptorMethods(file, enforce_lite) && file->options().java_generic_services()
```

<a id="sym-1880957"></a>

## google::protobuf::compiler::java::GetBitFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 251 · prototype

```
std::string google::protobuf::compiler::java::GetBitFieldName(int index)
```

Комментарий исходника

```
Gets the name of the shared bitfield for the given index.
```

<a id="sym-1880958"></a>

## google::protobuf::compiler::java::GetBitFieldNameForBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 255 · prototype

```
std::string google::protobuf::compiler::java::GetBitFieldNameForBit(int bitIndex)
```

Комментарий исходника

```
Gets the name of the shared bitfield for the given bit index.
Effectively, GetBitFieldName(bitIndex / 32)
```

<a id="sym-1880959"></a>

## google::protobuf::compiler::java::GenerateGetBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 260 · prototype

```
std::string google::protobuf::compiler::java::GenerateGetBit(int bitIndex)
```

Комментарий исходника

```
Generates the java code for the expression that returns the boolean value
of the bit of the shared bitfields for the given bit index.
Example: "((bitField1_ & 0x04) == 0x04)"
```

<a id="sym-1880960"></a>

## google::protobuf::compiler::java::GenerateSetBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 265 · prototype

```
std::string google::protobuf::compiler::java::GenerateSetBit(int bitIndex)
```

Комментарий исходника

```
Generates the java code for the expression that sets the bit of the shared
bitfields for the given bit index.
Example: "bitField1_ = (bitField1_ | 0x04)"
```

<a id="sym-1880961"></a>

## google::protobuf::compiler::java::GenerateClearBit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 270 · prototype

```
std::string google::protobuf::compiler::java::GenerateClearBit(int bitIndex)
```

Комментарий исходника

```
Generates the java code for the expression that clears the bit of the shared
bitfields for the given bit index.
Example: "bitField1_ = (bitField1_ & ~0x04)"
```

<a id="sym-1880962"></a>

## google::protobuf::compiler::java::GenerateGetBitFromLocal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 276 · prototype

```
std::string google::protobuf::compiler::java::GenerateGetBitFromLocal(int bitIndex)
```

Комментарий исходника

```
Does the same as GenerateGetBit but operates on the bit field on a local
variable. This is used by the builder to copy the value in the builder to
the message.
Example: "((from_bitField1_ & 0x04) == 0x04)"
```

<a id="sym-1880963"></a>

## google::protobuf::compiler::java::GenerateSetBitToLocal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 282 · prototype

```
std::string google::protobuf::compiler::java::GenerateSetBitToLocal(int bitIndex)
```

Комментарий исходника

```
Does the same as GenerateSetBit but operates on the bit field on a local
variable. This is used by the builder to copy the value in the builder to
the message.
Example: "to_bitField1_ = (to_bitField1_ | 0x04)"
```

<a id="sym-1880964"></a>

## google::protobuf::compiler::java::GenerateGetBitMutableLocal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 288 · prototype

```
std::string google::protobuf::compiler::java::GenerateGetBitMutableLocal(int bitIndex)
```

Комментарий исходника

```
Does the same as GenerateGetBit but operates on the bit field on a local
variable. This is used by the parsing constructor to record if a repeated
field is mutable.
Example: "((mutable_bitField1_ & 0x04) == 0x04)"
```

<a id="sym-1880965"></a>

## google::protobuf::compiler::java::GenerateSetBitMutableLocal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 294 · prototype

```
std::string google::protobuf::compiler::java::GenerateSetBitMutableLocal(int bitIndex)
```

Комментарий исходника

```
Does the same as GenerateSetBit but operates on the bit field on a local
variable. This is used by the parsing constructor to record if a repeated
field is mutable.
Example: "mutable_bitField1_ = (mutable_bitField1_ | 0x04)"
```

<a id="sym-1880966"></a>

## google::protobuf::compiler::java::IsReferenceType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 297 · prototype

```
bool google::protobuf::compiler::java::IsReferenceType(JavaType type)
```

Комментарий исходника

```
Returns whether the JavaType is a reference type.
```

<a id="sym-1880967"></a>

## google::protobuf::compiler::java::GetCapitalizedType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 301 · prototype

```
absl::string_view google::protobuf::compiler::java::GetCapitalizedType(const FieldDescriptor * field,bool immutable,Options options)
```

Комментарий исходника

```
Returns the capitalized name for calling relative functions in
CodedInputStream
```

<a id="sym-1880968"></a>

## google::protobuf::compiler::java::FixedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 306 · prototype

```
int google::protobuf::compiler::java::FixedSize(FieldDescriptor::Type type)
```

Комментарий исходника

```
For encodings with fixed sizes, returns that size in bytes.  Otherwise
returns -1.
```

<a id="sym-1880969"></a>

## google::protobuf::compiler::java::FieldOrderingByNumber::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 310 · function

```
bool google::protobuf::compiler::java::FieldOrderingByNumber::operator ()(const FieldDescriptor * a,const FieldDescriptor * b) const
```

AST · строки 310–313

```
312 Возвращает a->number() < b->number()
```

<a id="sym-1880970"></a>

## google::protobuf::compiler::java::ExtensionRangeOrdering::operator ()

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 317 · function

```
bool google::protobuf::compiler::java::ExtensionRangeOrdering::operator ()(const Descriptor::ExtensionRange * a,const Descriptor::ExtensionRange * b) const
```

AST · строки 317–320

```
319 Возвращает a->start_number() < b->start_number()
```

<a id="sym-1880971"></a>

## google::protobuf::compiler::java::SortFieldsByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 325 · prototype

```
const FieldDescriptor ** google::protobuf::compiler::java::SortFieldsByNumber(const Descriptor * descriptor)
```

Комментарий исходника

```
Sort the fields of the given Descriptor by number into a new[]'d array
and return it. The caller should delete the returned array.
```

<a id="sym-1880972"></a>

## google::protobuf::compiler::java::HasPackedFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 328 · function

```
bool google::protobuf::compiler::java::HasPackedFields(const Descriptor * descriptor)
```

AST · строки 328–335

```
329 Цикл — for (int i = 0; i < descriptor->field_count(); i++)
330   Если (descriptor->field(i)->is_packed())
331     Возвращает true
334 Возвращает false
```

<a id="sym-1880973"></a>

## google::protobuf::compiler::java::HasRequiredFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 339 · prototype

```
bool google::protobuf::compiler::java::HasRequiredFields(const Descriptor * descriptor)
```

Комментарий исходника

```
Check a message type and its sub-message types recursively to see if any of
them has a required field. Return true if a required field is found.
```

<a id="sym-1880974"></a>

## google::protobuf::compiler::java::IsRealOneof

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 341 · prototype

```
bool google::protobuf::compiler::java::IsRealOneof(const FieldDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880975"></a>

## google::protobuf::compiler::java::HasHasbit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 343 · function

```
bool google::protobuf::compiler::java::HasHasbit(const FieldDescriptor * descriptor)
```

AST · строки 343–345

```
344 Возвращает descriptor->has_presence() && !descriptor->real_containing_oneof()
```

<a id="sym-1880976"></a>

## google::protobuf::compiler::java::HasRepeatedFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 348 · prototype

```
bool google::protobuf::compiler::java::HasRepeatedFields(const Descriptor * descriptor)
```

Комментарий исходника

```
Check whether a message has repeated fields.
```

<a id="sym-1880977"></a>

## google::protobuf::compiler::java::IsMapEntry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 350 · function

```
bool google::protobuf::compiler::java::IsMapEntry(const Descriptor * descriptor)
```

AST · строки 350–352

```
351 Возвращает descriptor->options().map_entry()
```

<a id="sym-1880978"></a>

## google::protobuf::compiler::java::IsMapField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 354 · function

```
bool google::protobuf::compiler::java::IsMapField(const FieldDescriptor * descriptor)
```

Возвращает результат descriptor->is_map без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–356

```
355 Возвращает descriptor->is_map()
```

<a id="sym-1880979"></a>

## google::protobuf::compiler::java::IsAnyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 358 · function

```
bool google::protobuf::compiler::java::IsAnyMessage(const Descriptor * descriptor)
```

AST · строки 358–360

```
359 Возвращает descriptor->full_name() == "google.protobuf.Any"
```

<a id="sym-1880980"></a>

## google::protobuf::compiler::java::IsWrappersProtoFile

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 362 · function

```
bool google::protobuf::compiler::java::IsWrappersProtoFile(const FileDescriptor * descriptor)
```

AST · строки 362–364

```
363 Возвращает descriptor->name() == "google/protobuf/wrappers.proto"
```

<a id="sym-1880981"></a>

## google::protobuf::compiler::java::WriteUInt32ToUtf16CharSequence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 366 · prototype

```
void google::protobuf::compiler::java::WriteUInt32ToUtf16CharSequence(uint32_t number,std::vector<uint16_t> * output)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 371](symbols-1881.md#sym-1880982)

<a id="sym-1880982"></a>

## google::protobuf::compiler::java::WriteIntToUtf16CharSequence

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 369 · function

```
void google::protobuf::compiler::java::WriteIntToUtf16CharSequence(int value,std::vector<uint16_t> * output)
```

AST · строки 369–372

```
371 Вызывает WriteUInt32ToUtf16CharSequence(static_cast<uint32_t>(value), output)
```

<a id="sym-1880983"></a>

## google::protobuf::compiler::java::EscapeUtf16ToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 375 · prototype

```
void google::protobuf::compiler::java::EscapeUtf16ToString(uint16_t code,std::string * output)
```

Комментарий исходника

```
Escape a UTF-16 character so it can be embedded in a Java string literal.
```

<a id="sym-1880984"></a>

## google::protobuf::compiler::java::GetTableDrivenNumberOfEntriesAndLookUpStartFieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 379 · prototype

```
std::pair<int,int> google::protobuf::compiler::java::GetTableDrivenNumberOfEntriesAndLookUpStartFieldNumber(const FieldDescriptor ** fields,int count)
```

Комментарий исходника

```
To get the total number of entries need to be built for experimental runtime
and the first field number that are not in the table part
```

<a id="sym-1880985"></a>

## google::protobuf::compiler::java::MapKeyField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 382 · prototype

```
const FieldDescriptor * google::protobuf::compiler::java::MapKeyField(const FieldDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880986"></a>

## google::protobuf::compiler::java::MapValueField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 384 · prototype

```
const FieldDescriptor * google::protobuf::compiler::java::MapValueField(const FieldDescriptor * descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880987"></a>

## google::protobuf::compiler::java::JvmSynthetic

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 386 · function

```
std::string google::protobuf::compiler::java::JvmSynthetic(bool jvm_dsl)
```

AST · строки 386–388

```
387 Возвращает jvm_dsl ? "@kotlin.jvm.JvmSynthetic\n" : ""
```

<a id="sym-1880988"></a>

## google::protobuf::compiler::java::JvmName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/helpers.h, строка 396 · function

```
void google::protobuf::compiler::java::JvmName(absl::string_view name,const JvmNameContext & context)
```

AST · строки 396–402

```
397 Если (context.lite && !context.options.jvm_dsl)
397   Завершает вызов без значения
398 Вызывает context.printer->Emit("@kotlin.jvm.JvmName(\"")
400 Вызывает context.printer->Emit(name)
401 Вызывает context.printer->Emit("\")\n")
```

<a id="sym-1880989"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 45 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1880990"></a>

## pb::JavaFeatures_Utf8Validation_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 85 · function

```
bool pb::JavaFeatures_Utf8Validation_IsValid(int value)
```

AST · строки 85–87

```
86 Возвращает 0 <= value && value <= 2
```

<a id="sym-1880991"></a>

## pb::JavaFeatures_Utf8Validation_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 89 · prototype

```
PROTOC_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL pb::JavaFeatures_Utf8Validation_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1880992"></a>

## pb::JavaFeatures_Utf8Validation_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 91 · function

```
const std::string & pb::JavaFeatures_Utf8Validation_Name(T value)
```

Границы Ctags · строки 91–96

```
92 Операция — static_assert(std::is_same<T, JavaFeatures_Utf8Validation>::value || std::is_integral<T>::value, "Incorrect type passed to Utf8Validation_Name().");
95 Возвращает JavaFeatures_Utf8Validation_Name(static_cast<JavaFeatures_Utf8Validation>(value))
```

<a id="sym-1880993"></a>

## pb::JavaFeatures_Utf8Validation_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 98 · function

```
const std::string & pb::JavaFeatures_Utf8Validation_Name(JavaFeatures_Utf8Validation value)
```

Границы Ctags · строки 98–101

```
99 Возвращает ::google::protobuf::internal::NameOfDenseEnum<JavaFeatures_Utf8Validation_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1880994"></a>

## pb::JavaFeatures_Utf8Validation_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 102 · function

```
bool pb::JavaFeatures_Utf8Validation_Parse(absl::string_view name,JavaFeatures_Utf8Validation * PROTOBUF_NONNULL value)
```

AST · строки 102–106

```
104 Возвращает ::google::protobuf::internal::ParseNamedEnum<JavaFeatures_Utf8Validation>(JavaFeatures_Utf8Validation_descriptor(), name, value)
```

<a id="sym-1880995"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 116 · function

```
pb::JavaFeatures::JavaFeatures()
```

AST · строки 116–116

```
116 Инициализирует — : JavaFeatures(nullptr)
116 Пустое тело функции.
```

<a id="sym-1880996"></a>

## pb::JavaFeatures::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 120 · function

```
void pb::JavaFeatures::operator delete(JavaFeatures * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 120–123

```
121 Вызывает SharedDtor(*msg)
122 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(JavaFeatures))
```

<a id="sym-1880997"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 127 · prototype

```
PROTOBUF_CONSTEXPR pb::JavaFeatures::JavaFeatures(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1880998"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 129 · function

```
pb::JavaFeatures::JavaFeatures(const JavaFeatures & from)
```

AST · строки 129–129

```
129 Инициализирует — : JavaFeatures(nullptr, from)
129 Пустое тело функции.
```

<a id="sym-1880999"></a>

## pb::JavaFeatures::JavaFeatures

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 130 · function

```
pb::JavaFeatures::JavaFeatures(JavaFeatures && from)
```

AST · строки 130–131

```
131 Инициализирует — : JavaFeatures(nullptr, std::move(from))
131 Пустое тело функции.
```

<a id="sym-1881000"></a>

## pb::JavaFeatures::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/compiler/java/java_features.pb.h, строка 132 · function

```
JavaFeatures & pb::JavaFeatures::operator =(const JavaFeatures & from)
```

Границы Ctags · строки 132–135

```
133 Вызывает CopyFrom(from)
134 Возвращает *this
```

